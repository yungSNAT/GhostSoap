// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! Page text normalisation for evidence hashes, as specified in `registry/README.md`, and
//! the fields a form page serves. It reads markup as text: it runs no script and fetches
//! nothing.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

/// Elements whose content is never page text.
const SKIPPED: [&str; 6] = ["script", "style", "noscript", "template", "svg", "iframe"];
/// Skipped elements whose content is raw text, which ends at the first matching end tag.
const RAW_TEXT: [&str; 4] = ["script", "style", "noscript", "iframe"];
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

/// Whether a response is HTML: its media type names HTML in any letter case or, with no
/// `Content-Type`, its body starts like an HTML document.
pub fn is_html(content_type: Option<&str>, body: &[u8]) -> bool {
    match content_type {
        Some(media) => media.to_ascii_lowercase().contains("html"),
        None => {
            let body = body.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(body);
            let start = body.trim_ascii_start();
            let head = start.get(..14).unwrap_or(start).to_ascii_lowercase();
            head.starts_with(b"<!doctype html") || head.starts_with(b"<html")
        }
    }
}

/// A start or end tag (or `<!` and `<?` markup) in the lowercased document.
struct Tag {
    name: String,
    closing: bool,
    self_closing: bool,
    /// Index just past the tag's `>`, or the end of the document if it has none.
    end: usize,
    /// It has no `>`: it runs to the end of the document.
    unterminated: bool,
}

/// The tag starting at `from`, which holds `<`, or `None` if that `<` is text: markup
/// starts with a letter, `/` and a letter, `!` or `?`.
fn tag_at(lower: &str, from: usize) -> Option<Tag> {
    let bytes = lower.as_bytes();
    let closing = bytes.get(from + 1) == Some(&b'/');
    let start = from + 1 + usize::from(closing);
    let first = *bytes.get(start)?;
    if !(first.is_ascii_alphabetic() || !closing && (first == b'!' || first == b'?')) {
        return None;
    }
    let (end, unterminated) = tag_end(lower, from).map_or((lower.len(), true), |end| (end, false));
    let name = lower[start..end]
        .chars()
        .take_while(|&c| !c.is_ascii_whitespace() && c != '/' && c != '>')
        .collect();
    Some(Tag {
        name,
        closing,
        self_closing: lower[..end].ends_with("/>"),
        end,
        unterminated,
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Seen {
    No,
    Inside,
    Done,
}

/// The text of the first element called `name`, including any nested ones.
struct Region {
    name: &'static str,
    seen: Seen,
    depth: usize,
    text: String,
}

impl Region {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            seen: Seen::No,
            depth: 0,
            text: String::new(),
        }
    }

    fn tag(&mut self, tag: &Tag) {
        if tag.name != self.name {
            return;
        }
        match (self.seen, tag.closing) {
            (Seen::No, false) => (self.seen, self.depth) = (Seen::Inside, 1),
            (Seen::Inside, false) => self.depth += 1,
            (Seen::Inside, true) => {
                self.depth -= 1;
                if self.depth == 0 {
                    self.seen = Seen::Done;
                }
            }
            _ => {}
        }
    }

    fn push(&mut self, piece: &str) {
        if self.seen == Seen::Inside {
            self.text.push_str(piece);
        }
    }
}

/// The main text of an HTML page: the first `<main>` element, else `<body>`, else the
/// whole document, ignoring comments and skipped elements; tags removed; entities
/// decoded; whitespace collapsed to single spaces.
pub fn main_text(html: &str) -> String {
    // ASCII lowercasing keeps every byte offset, so indexes into `lower` fit `html`.
    let lower = html.to_ascii_lowercase();
    let (mut main, mut body, mut all) = (Region::new("main"), Region::new("body"), String::new());
    let mut i = 0;
    while i < html.len() {
        let piece = if lower[i..].starts_with("<!--") {
            i = after(&lower, i, "-->").unwrap_or(lower.len());
            continue;
        } else if let Some(tag) = (lower.as_bytes()[i] == b'<')
            .then(|| tag_at(&lower, i))
            .flatten()
        {
            i = if tag.closing || !SKIPPED.contains(&tag.name.as_str()) {
                main.tag(&tag);
                body.tag(&tag);
                tag.end
            } else {
                skip_element(&lower, &tag).unwrap_or(lower.len())
            };
            " "
        } else {
            // A `<` that starts no markup is text.
            let from = i + usize::from(lower.as_bytes()[i] == b'<');
            let next = lower[from..].find('<').map_or(html.len(), |j| from + j);
            let text = &html[i..next];
            i = next;
            text
        };
        main.push(piece);
        body.push(piece);
        all.push_str(piece);
    }
    let text = if main.seen != Seen::No {
        main.text
    } else if body.seen != Seen::No {
        body.text
    } else {
        all
    };
    decode_entities(&text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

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
/// does not fully handle, where a browser may read the page otherwise: a comment with no
/// `-->` or holding `--!>`, a numeric character reference in a field or label that it does
/// not decode, an end tag that closes nothing it tracks, or a tag or element left open at
/// the end of the page.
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
        unsure |= tag.unterminated || tag.closing && (skipped || element == "textarea");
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
    unsure |= labels.value.is_some();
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
        unsure |= tag.unterminated;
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
    /// are a value. Returns whether it is an end tag with none open.
    fn value(&mut self, tag: &Tag) -> bool {
        match &self.value {
            None if tag.closing => return true,
            None => self.value = Some((tag.name.clone(), tag.end)),
            Some((name, start)) if tag.closing && *name == tag.name => {
                let start = *start;
                self.value = None;
                self.cut(start..tag.end);
            }
            Some(_) => {}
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

/// The value of attribute `wanted` (lowercase) in `tag`, the source of one start tag.
#[allow(clippy::too_many_lines)] // one scan over the tag, moved unchanged from xtask
fn attribute(tag: &str, wanted: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    // Past `<` and the element name.
    let mut i = 1 + bytes[1..]
        .iter()
        .position(|&b| b.is_ascii_whitespace() || b == b'/' || b == b'>')
        .unwrap_or(bytes.len() - 1);
    loop {
        while bytes
            .get(i)
            .is_some_and(|&b| b.is_ascii_whitespace() || b == b'/')
        {
            i += 1;
        }
        let start = i;
        while bytes
            .get(i)
            .is_some_and(|&b| !b.is_ascii_whitespace() && !b"=/>".contains(&b))
        {
            i += 1;
        }
        if i == start {
            return None;
        }
        let key = tag[start..i].to_ascii_lowercase();
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        let value = if bytes.get(i) == Some(&b'=') {
            i += 1;
            while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
                i += 1;
            }
            let (from, to) = match bytes.get(i) {
                Some(&quote @ (b'"' | b'\'')) => {
                    let end = bytes[i + 1..]
                        .iter()
                        .position(|&b| b == quote)
                        .map_or(bytes.len(), |k| i + 1 + k);
                    (i + 1, end)
                }
                _ => {
                    let end = bytes[i..]
                        .iter()
                        .position(|&b| b.is_ascii_whitespace() || b == b'>')
                        .map_or(bytes.len(), |k| i + k);
                    (i, end)
                }
            };
            i = (to + 1).min(bytes.len());
            &tag[from..to]
        } else {
            ""
        };
        if key == wanted {
            return Some(value.to_owned());
        }
    }
}

/// The index just past the end of the skipped element that `start` opens, or `None` if the
/// document ends first. Raw-text elements end at their first end tag; `template` and `svg`
/// nest, skipping comments and CDATA sections, and `<svg/>` closes itself.
fn skip_element(lower: &str, start: &Tag) -> Option<usize> {
    let name = start.name.as_str();
    if RAW_TEXT.contains(&name) {
        return raw_text_end(lower, start.end, name);
    }
    if name == "svg" && start.self_closing {
        return Some(start.end);
    }
    let mut depth = 1;
    let mut i = start.end;
    while let Some(j) = lower[i..].find('<').map(|j| i + j) {
        if lower[j..].starts_with("<!--") {
            i = after(lower, j, "-->")?;
            continue;
        }
        if lower[j..].starts_with("<![cdata[") {
            i = after(lower, j, "]]>")?;
            continue;
        }
        let Some(tag) = tag_at(lower, j) else {
            i = j + 1;
            continue;
        };
        i = tag.end;
        if name == "option"
            && (["option", "optgroup"].contains(&tag.name.as_str())
                || tag.closing && ["select", "datalist"].contains(&tag.name.as_str()))
        {
            // An `option` may omit its end tag: the next option or the list's end closes it.
            return Some(if tag.closing && tag.name == "option" {
                i
            } else {
                j
            });
        }
        if !tag.closing && RAW_TEXT.contains(&tag.name.as_str()) {
            i = raw_text_end(lower, i, &tag.name)?;
        } else if tag.name == name {
            if tag.closing {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            } else if !(name == "svg" && tag.self_closing) {
                depth += 1;
            }
        }
    }
    None
}

/// The index just past the first `</name>` end tag at or after `from`, or `None` if the
/// document ends first. `</scripture>` does not end a `script`.
fn raw_text_end(lower: &str, from: usize, name: &str) -> Option<usize> {
    let close = format!("</{name}");
    let mut i = from;
    while let Some(j) = lower[i..].find(&close).map(|j| i + j + close.len()) {
        let boundary = lower.as_bytes().get(j);
        if boundary.is_none_or(|&b| b.is_ascii_whitespace() || b == b'/' || b == b'>') {
            return tag_end(lower, j - close.len());
        }
        i = j;
    }
    None
}

/// The index just past the `>` that ends the tag starting at `from`, skipping quoted
/// attribute values, or `None` if the document ends first.
fn tag_end(lower: &str, from: usize) -> Option<usize> {
    let bytes = lower.as_bytes();
    let mut i = from + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'>' => return Some(i + 1),
            b'=' => {
                i += 1;
                while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
                    i += 1;
                }
                if let Some(&quote @ (b'"' | b'\'')) = bytes.get(i) {
                    i = bytes[i + 1..]
                        .iter()
                        .position(|&b| b == quote)
                        .map_or(bytes.len(), |j| i + 1 + j + 1);
                }
            }
            _ => i += 1,
        }
    }
    None
}

/// The index just past the next `needle` at or after `from`, or `None` if there is none.
fn after(lower: &str, from: usize, needle: &str) -> Option<usize> {
    lower[from..].find(needle).map(|j| from + j + needle.len())
}

/// `end`, or the end of the document if nothing ended the element there, which `unsure`
/// then notes.
fn or_end(end: Option<usize>, lower: &str, unsure: &mut bool) -> usize {
    *unsure |= end.is_none();
    end.unwrap_or(lower.len())
}

/// The index just past the comment starting at `from`, noting in `unsure` one a browser may
/// end elsewhere: with no `-->`, or holding `--!>`, which a browser also ends a comment with.
fn comment_end(lower: &str, from: usize, unsure: &mut bool) -> usize {
    let end = or_end(after(lower, from, "-->"), lower, unsure);
    *unsure |= lower[from..end].contains("--!>");
    end
}

/// The start tags of `input`, `select`, `textarea` and `option` elements and the `label`
/// elements of a page, found by plain text search with nothing skipped as hidden, commented
/// or raw text, each lowercased with its character references decoded by [`decode_any`]. A
/// start tag runs to the later of its `>` and the next `<`, a label to its `</label`, each
/// no further than the next of its kind, so the runs together are at most twice the page.
pub fn crude_runs(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut runs = Vec::new();
    for names in [&["label"][..], &["input", "select", "textarea", "option"]] {
        let starts: Vec<usize> = lower
            .match_indices('<')
            .map(|(j, _)| j)
            .filter(|&j| names.iter().any(|name| lower[j + 1..].starts_with(name)))
            .collect();
        for (n, &j) in starts.iter().enumerate() {
            let run = &lower[j..starts.get(n + 1).copied().unwrap_or(lower.len())];
            let end = if names == ["label"] {
                run.find("</label").unwrap_or(run.len())
            } else {
                let text = run[1..].find('<').map_or(run.len(), |k| k + 1);
                tag_end(run, 0).unwrap_or(run.len()).max(text)
            };
            runs.push(decode_any(&html[j..j + end]).to_lowercase());
        }
    }
    runs
}

/// Email addresses hidden by Cloudflare's email obfuscation, which replaces each address in
/// a page with `data-cfemail="<hex>"` or a `/cdn-cgi/l/email-protection#<hex>` link. The
/// first byte of the hex is a key XORed with each following byte. Cloudflare writes both
/// forms in double-quoted attributes, so the hex must end at a double quote; any other
/// character there makes the payload malformed.
pub fn cloudflare_emails(html: &str) -> Vec<String> {
    let mut emails = Vec::new();
    for marker in ["data-cfemail=\"", "/cdn-cgi/l/email-protection#"] {
        for (i, _) in html.match_indices(marker) {
            let rest = &html[i + marker.len()..];
            let end = rest
                .find(|c: char| !c.is_ascii_hexdigit())
                .unwrap_or(rest.len());
            if rest[end..].starts_with('"') {
                emails.extend(decode_cloudflare(&rest[..end]));
            }
        }
    }
    emails
}

fn decode_cloudflare(hex: &str) -> Option<String> {
    if hex.len() < 4 || !hex.len().is_multiple_of(2) {
        return None;
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
        .collect::<Result<Vec<u8>, _>>()
        .ok()?;
    let (key, rest) = bytes.split_first()?;
    String::from_utf8(rest.iter().map(|b| b ^ key).collect()).ok()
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

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        // An entity is at most 10 bytes before its `;`, so look no further.
        let decoded = rest
            .bytes()
            .take(11)
            .position(|b| b == b';')
            .and_then(|semi| entity(&rest[1..semi]).map(|c| (c, semi + 1)));
        match decoded {
            Some((c, len)) => {
                out.push(c);
                rest = &rest[len..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

fn entity(name: &str) -> Option<char> {
    let numeric = |digits: &str, radix| {
        u32::from_str_radix(digits, radix)
            .ok()
            .and_then(char::from_u32)
    };
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        _ => match name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
            Some(hex) => numeric(hex, 16),
            None => name.strip_prefix('#').and_then(|dec| numeric(dec, 10)),
        },
    }
}

#[cfg(test)]
mod tests;
