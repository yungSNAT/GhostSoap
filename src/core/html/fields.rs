// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! The fields a form page serves, and the scans `registry check-form` makes for an upload,
//! a password field or an identity document.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::{
    SKIPPED, Tag, attribute, comment_end, decode_entities, entity, main_text, or_end, raw_text_end,
    skip_element, tag_at,
};

/// `input` types a user does not type into or choose.
const NOT_FILLED: [&str; 5] = ["hidden", "submit", "reset", "button", "image"];
/// Elements without contents or an end tag.
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];
/// `input` types that ignore `readonly`.
const NOT_READONLY: [&str; 5] = ["checkbox", "radio", "file", "range", "color"];
/// Elements whose contents are a value the page gives, such as a filled-in `textarea` or a
/// `select`'s options, never a label.
const VALUED: [&str; 4] = ["textarea", "select", "datalist", "output"];

/// A field a user can fill in, as a page serves it. It never holds a value the page gives
/// the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    /// `input`, `textarea` or `select`.
    pub element: String,
    /// The `input` type in lowercase; empty for other elements or when absent.
    pub kind: String,
    /// The element has `required` or `aria-required="true"`.
    pub required: bool,
    pub id: String,
    pub autocomplete: String,
    /// The text of its `label`, else its `aria-label`, else its `placeholder`.
    pub label: String,
}

/// The `name` of each named field [`fields`] finds, each once, in page order.
pub fn field_names(html: &str) -> Vec<String> {
    let mut names = HashSet::new();
    fields(html)
        .into_iter()
        .map(|field| field.name)
        .filter(|name| !name.is_empty() && names.insert(name.clone()))
        .collect()
}

/// The fields [`read_fields`] finds.
pub fn fields(html: &str) -> Vec<Field> {
    read_fields(html).0
}

/// Each `input`, `textarea` and `select` element in an HTML page that a user can fill in,
/// named or not, in page order, ignoring comments and skipped elements: the fields a page
/// serves without running a script. Labels are slices of the page, each given to one field,
/// so memory is linear in the page's size and time near-linear. Also whether the reader met markup it
/// does not fully handle, where a browser may read the page otherwise: a tag that HTML's
/// attribute rules end elsewhere, a comment with no `-->` or holding `--!>`, a numeric
/// character reference in a field or label that it does not decode, a stray end tag of a
/// skipped element, `textarea`, `label`, `fieldset`, `select`, `datalist` or `output`, or a
/// tag, `label`, `fieldset` or element it skips or reads as a value left open at the end of
/// the page.
pub fn read_fields(html: &str) -> (Vec<Field>, bool) {
    let lower = html.to_ascii_lowercase();
    let mut fields: Vec<Field> = Vec::new();
    let mut labels = Labels::default();
    let mut fieldsets = Fieldsets::default();
    let mut unsure = false;
    let mut i = 0;
    while let Some(j) = lower[i..].find('<').map(|j| i + j) {
        if lower[j..].starts_with("<!--") {
            i = comment_end(&lower, j, &mut unsure);
            continue;
        }
        let Some(tag) = tag_at(&lower, j) else {
            i = j + 1;
            continue;
        };
        let element = tag.name.as_str();
        let skipped = SKIPPED.contains(&element);
        // A skipped element or `textarea` is read past whole, so its end tag here is stray.
        unsure |= misread(&lower, j, &tag) || tag.closing && (skipped || element == "textarea");
        let source = &html[j..tag.end];
        let hidden = !tag.closing
            && element.starts_with(|c: char| c.is_ascii_alphabetic())
            && attribute(source, "hidden").is_some();
        if !tag.closing && (skipped || hidden && !VOID.contains(&element)) {
            // Nothing inside an element with the `hidden` attribute is shown; a browser
            // ignores `/>` on an element that is not void.
            // shortcut: an unclosed hidden element (`p`, `li`, `td` may omit their end tags)
            // skips to the end of the document, so later fields read as missing: a false
            // alarm that fails the run, never a field counted as served, and a doubt for
            // check-form. Track implied end tags if a listed form ever trips it.
            i = or_end(skip_element(&lower, &tag), &lower, &mut unsure);
            if hidden {
                labels.cut(j..i);
            }
            continue;
        }
        i = tag.end;
        if element == "fieldset" {
            // shortcut: a control in a disabled fieldset's first legend counts as disabled,
            // though browsers let users fill it in; the check would then report it missing,
            // loudly. Track the first legend if a listed form ever puts a field there.
            unsure |= fieldsets.tag(&tag, source);
        }
        if element == "label" {
            unsure |= labels.tag(html, &tag, j, fields.len());
        }
        if element == "textarea" && !tag.closing {
            // Its contents are text, even where they look like tags, up to its first end tag.
            i = or_end(raw_text_end(&lower, tag.end, element), &lower, &mut unsure);
            labels.cut(tag.end..i);
        } else if VALUED.contains(&element) {
            unsure |= labels.value(&tag);
        }
        if !tag.closing && ["input", "textarea", "select"].contains(&element) {
            unsure |= !references_ok(source);
            fields.extend(control(source, element, !hidden && fieldsets.disabled == 0));
        }
    }
    unsure |= labels.value.is_some() || labels.open.is_some() || !fieldsets.open.is_empty();
    labels.name(&mut fields);
    (fields, unsure)
}

/// The open `fieldset` elements of a page.
#[derive(Default)]
struct Fieldsets {
    /// Whether each is disabled.
    open: Vec<bool>,
    /// How many are disabled.
    disabled: usize,
}

impl Fieldsets {
    /// Note a `fieldset` start or end `tag` whose source is `source`. Returns whether it is
    /// an end tag with no `fieldset` open.
    fn tag(&mut self, tag: &Tag, source: &str) -> bool {
        if tag.closing {
            let Some(off) = self.open.pop() else {
                return true;
            };
            self.disabled -= usize::from(off);
        } else {
            let off = attribute(source, "disabled").is_some();
            self.disabled += usize::from(off);
            self.open.push(off);
        }
        false
    }
}

/// Whether the page has an `input` of type `file` anywhere outside comments and `script`,
/// `style` and `textarea` contents, shown or hidden, named or not, disabled or not: one in
/// a `template` or `noscript` counts, as a script may draw the form from it. Also whether,
/// finding none, it met markup it does not fully handle, as [`read_fields`] says.
pub fn has_file_input(html: &str) -> (bool, bool) {
    let lower = html.to_ascii_lowercase();
    let mut unsure = false;
    let mut i = 0;
    while let Some(j) = lower[i..].find('<').map(|j| i + j) {
        if lower[j..].starts_with("<!--") {
            i = comment_end(&lower, j, &mut unsure);
            continue;
        }
        let Some(tag) = tag_at(&lower, j) else {
            i = j + 1;
            continue;
        };
        unsure |= misread(&lower, j, &tag);
        let raw = ["textarea", "script", "style"].contains(&tag.name.as_str());
        i = match tag.name.as_str() {
            _ if tag.closing => {
                unsure |= raw;
                tag.end
            }
            name if raw => or_end(raw_text_end(&lower, tag.end, name), &lower, &mut unsure),
            "input" => {
                let source = &html[j..tag.end];
                let kind = attribute(source, "type").unwrap_or_default();
                if decode_any(&kind).eq_ignore_ascii_case("file") {
                    return (true, unsure);
                }
                unsure |= !references_ok(source);
                tag.end
            }
            _ => tag.end,
        };
    }
    (false, unsure)
}

/// The `label` elements of a page, which name the fields they label.
#[derive(Default)]
struct Labels {
    /// The open `label`: its `for`, where its contents start and the fields found before it.
    open: Option<(Option<String>, usize, usize)>,
    /// Each closed `label`: its `for`, its text and the fields found inside it.
    closed: Vec<(Option<String>, String, Range<usize>)>,
    /// The contents of each value-bearing or hidden element, in page order, sorted and
    /// disjoint: a value the page gives or text it hides, never label text.
    values: Vec<Range<usize>>,
    /// The open `select`, `datalist` or `output`: its name and where its contents start.
    value: Option<(String, usize)>,
}

impl Labels {
    /// Note a `select`, `datalist` or `output` start or end `tag`: the contents of the
    /// outermost, up to the end tag the page's own tags give it (not one inside a comment),
    /// are a value. Returns whether it is an end tag that does not close the open one.
    fn value(&mut self, tag: &Tag) -> bool {
        match &self.value {
            None if tag.closing => return true,
            None => self.value = Some((tag.name.clone(), tag.end)),
            Some((name, start)) if tag.closing && *name == tag.name => {
                let start = *start;
                self.value = None;
                self.cut(start..tag.end);
            }
            Some(_) => return tag.closing,
        }
        false
    }

    /// Keep `range` of the page out of label text, joining each cut it overlaps.
    fn cut(&mut self, mut range: Range<usize>) {
        while let Some(last) = self.values.pop_if(|last| last.end > range.start) {
            range = last.start.min(range.start)..last.end.max(range.end);
        }
        self.values.push(range);
    }

    /// Note a `label` start or end `tag` found at `at` in `html`, after `fields` fields.
    /// The label's text leaves out the contents of value-bearing elements. Returns whether
    /// it is an end tag with no label open, or the label's text holds a numeric character
    /// reference that is not decoded.
    fn tag(&mut self, html: &str, tag: &Tag, at: usize, fields: usize) -> bool {
        if !tag.closing {
            self.open = Some((attribute(&html[at..tag.end], "for"), tag.end, fields));
            return false;
        }
        let Some((target, start, first)) = self.open.take() else {
            return true;
        };
        if let Some(value) = self.value.as_ref().map(|(_, value)| *value) {
            // A value still open at the label's end runs past it.
            self.cut(value..at);
        }
        let mut text = String::new();
        let mut from = start;
        let first_cut = self.values.partition_point(|value| value.end <= start);
        let cuts = &self.values[first_cut..];
        for cut in cuts.iter().take_while(|value| value.start < at) {
            text.push_str(&html[from..cut.start.max(from)]);
            text.push(' ');
            from = cut.end.min(at).max(from);
        }
        text.push_str(&html[from..at]);
        self.closed.push((target, main_text(&text), first..fields));
        !references_ok(&text)
    }

    /// Give each field the text of the label whose `for` is its `id`, or that holds it
    /// first, as HTML does. A `for` names the first field with that `id`; an empty one names
    /// none. Labels are disjoint slices of the page and each moves to at most one field, so
    /// all label text together is no longer than the page, however many fields a label holds.
    fn name(self, fields: &mut [Field]) {
        let mut ids: HashMap<String, usize> = HashMap::new();
        for (n, field) in fields.iter().enumerate().filter(|(_, f)| !f.id.is_empty()) {
            ids.entry(field.id.clone()).or_insert(n);
        }
        for (target, text, inside) in self.closed.into_iter().filter(|(_, t, _)| !t.is_empty()) {
            let labelled = match target {
                Some(id) => ids.get(&id).copied(),
                None => (!inside.is_empty()).then_some(inside.start),
            };
            if let Some(n) = labelled {
                fields[n].label = text;
            }
        }
    }
}

/// The field a start tag `source` of `element` serves, or `None` if a user cannot fill it
/// in. `shown` is false inside a hidden element or disabled fieldset.
fn control(source: &str, element: &str, shown: bool) -> Option<Field> {
    let text = |key: &str| attribute(source, key).map_or_else(String::new, |v| decode_entities(&v));
    // The weekly form check reads `type` as written, on every control, as it always has.
    let written = attribute(source, "type").map_or_else(String::new, |t| t.to_ascii_lowercase());
    let readonly = attribute(source, "readonly").is_some()
        && (element == "textarea"
            || element == "input" && !NOT_READONLY.contains(&written.as_str()));
    let fillable = shown
        && attribute(source, "disabled").is_none()
        && !readonly
        && !NOT_FILLED.contains(&written.as_str());
    fillable.then(|| Field {
        name: text("name"),
        element: element.to_owned(),
        kind: if element == "input" {
            text("type").to_ascii_lowercase()
        } else {
            String::new()
        },
        required: attribute(source, "required").is_some()
            || text("aria-required").eq_ignore_ascii_case("true"),
        id: text("id"),
        autocomplete: text("autocomplete").to_ascii_lowercase(),
        label: [text("aria-label"), text("placeholder")]
            .into_iter()
            .find(|t| !t.is_empty())
            .unwrap_or_default(),
    })
}

/// The start tags of `input`, `select`, `textarea` and `option` elements and the `label`
/// elements of a page, found by plain text search with nothing skipped as hidden, commented
/// or raw text, each lowercased with its character references decoded by [`decode_any`]. A
/// start tag runs to the later of the `>` that HTML's attribute rules end it at
/// ([`html_tag_end`]) and the next `<`, a label to its `</label`, each no further than the
/// next of its kind, so the runs together are at most twice the page.
pub fn crude_runs(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut runs = Vec::new();
    for names in [&["label"][..], &["input", "select", "textarea", "option"]] {
        for (j, run) in tags_named(&lower, names, |_| true) {
            let end = if names == ["label"] {
                run.find("</label").unwrap_or(run.len())
            } else {
                let text = run[1..].find('<').map_or(run.len(), |k| k + 1);
                html_tag_end(run, 0).unwrap_or(run.len()).max(text)
            };
            runs.push(decode_any(&html[j..j + end]).to_lowercase());
        }
    }
    runs
}

/// Each `<` in `lower` that starts one of `names` with `next` true of the byte after the
/// name (or none), and the text from it to the next such `<`.
fn tags_named<'a>(
    lower: &'a str,
    names: &[&str],
    next: impl Fn(Option<u8>) -> bool,
) -> Vec<(usize, &'a str)> {
    let starts: Vec<usize> = lower
        .match_indices('<')
        .map(|(j, _)| j)
        .filter(|&j| {
            names.iter().any(|name| {
                lower[j + 1..]
                    .strip_prefix(name)
                    .is_some_and(|rest| next(rest.bytes().next()))
            })
        })
        .collect();
    let ends = starts.iter().skip(1).copied().chain([lower.len()]);
    starts
        .iter()
        .zip(ends)
        .map(|(&j, end)| (j, &lower[j..end]))
        .collect()
}

/// How many `iframe` and `frame` start tags the page holds, by plain text search, and
/// whether one has `srcdoc`, which writes a whole page into the attribute: a form framed in
/// either is not read.
pub fn frames(html: &str) -> (usize, bool) {
    let lower = html.to_ascii_lowercase();
    let boundary = |b: Option<u8>| b.is_none_or(|b| b.is_ascii_whitespace() || b"/>".contains(&b));
    let frames = tags_named(&lower, &["iframe", "frame"], boundary);
    let srcdoc = frames
        .iter()
        .any(|(_, run)| run[..html_tag_end(run, 0).unwrap_or(run.len())].contains("srcdoc"));
    (frames.len(), srcdoc)
}

/// Whether `tag`, found at `at`, has no `>`, or is an element's tag that HTML's attribute
/// rules end other than where the reader's own tag end does, as a quote inside an unquoted
/// value can make them.
fn misread(lower: &str, at: usize, tag: &Tag) -> bool {
    tag.unterminated
        || tag.name.starts_with(|c: char| c.is_ascii_alphabetic())
            && html_tag_end(&lower[..tag.end], at) != Some(tag.end)
}

/// Where HTML's tokeniser is within a tag.
#[derive(Clone, Copy)]
enum In {
    TagName,
    /// Before an attribute name, after a quoted value or after a `/`.
    Gap,
    Name,
    AfterName,
    BeforeValue,
    Quoted(u8),
    Unquoted,
}

/// The index just past the `>` that ends the start or end tag at `from`, which holds `<`,
/// as HTML's attribute states end it, or `None` if `lower` ends first. A quote opens a
/// value only straight after the `=` that follows an attribute name (white space between
/// allowed), an unquoted value runs to white space or `>`, and an `=` that starts a name is
/// part of it. The reader's own tag end instead opens a value at any `=` and quote.
pub(super) fn html_tag_end(lower: &str, from: usize) -> Option<usize> {
    let bytes = lower.as_bytes();
    let mut state = In::TagName;
    let mut i = from + 1 + usize::from(bytes.get(from + 1) == Some(&b'/'));
    while let Some(&b) = bytes.get(i) {
        i += 1;
        let space = b.is_ascii_whitespace();
        state = match (state, b) {
            (In::Quoted(quote), _) if b == quote => In::Gap,
            (In::Quoted(_), _) => state,
            (_, b'>') => return Some(i),
            (In::BeforeValue, b'"' | b'\'') => In::Quoted(b),
            (In::TagName | In::Unquoted, _) if space => In::Gap,
            (In::TagName | In::Gap | In::Name | In::AfterName, b'/') => In::Gap,
            (In::TagName | In::Unquoted, _) => state,
            (In::Name | In::AfterName, b'=') => In::BeforeValue,
            (In::Name, _) if space => In::AfterName,
            (In::Name, _) => state,
            (In::Gap | In::AfterName | In::BeforeValue, _) if space => state,
            (In::BeforeValue, _) => In::Unquoted,
            (In::Gap | In::AfterName, _) => In::Name,
        };
    }
    None
}

/// Whether [`decode_entities`] decodes every numeric character reference in `text`; a
/// browser also decodes ones of more digits or with no `;`, such as `&#0000000102;`.
fn references_ok(text: &str) -> bool {
    text.match_indices("&#").all(|(at, _)| {
        let rest = &text[at..];
        rest.bytes()
            .take(11)
            .position(|b| b == b';')
            .and_then(|semi| entity(&rest[1..semi]))
            .is_some()
    })
}

/// `text` with its character references decoded at least as generously as a browser:
/// numeric ones of any length, with or without `;`, and the named ones that write
/// punctuation or space, with `&shy;` dropped and any other named one ending in `;` read as
/// a space. It can decode what a browser leaves as written, never the reverse for these.
pub fn decode_any(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp + 1..];
        if let Some(number) = rest.strip_prefix('#') {
            let (radix, digits) = number
                .strip_prefix(['x', 'X'])
                .map_or((10, number), |hex| (16, hex));
            let len = digits
                .find(|c: char| !c.is_digit(radix))
                .unwrap_or(digits.len());
            if len > 0 {
                let value = digits[..len]
                    .chars()
                    .filter_map(|c| c.to_digit(radix))
                    .fold(0_u32, |v, d| v.saturating_mul(radix).saturating_add(d));
                out.push(char::from_u32(value).unwrap_or('\u{fffd}'));
                rest = digits[len..].strip_prefix(';').unwrap_or(&digits[len..]);
                continue;
            }
        } else {
            let len = rest
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(rest.len());
            let semi = rest[len..].starts_with(';');
            let named = match rest[..len].to_ascii_lowercase().as_str() {
                "amp" => Some("&"),
                "lt" => Some("<"),
                "gt" => Some(">"),
                "quot" => Some("\""),
                "apos" => Some("'"),
                "nbsp" => Some(" "),
                "shy" => Some(""),
                _ if semi && len > 0 => Some(" "),
                _ => None,
            };
            if let Some(named) = named {
                out.push_str(named);
                rest = &rest[len + usize::from(semi)..];
                continue;
            }
        }
        out.push('&');
    }
    out + rest
}
