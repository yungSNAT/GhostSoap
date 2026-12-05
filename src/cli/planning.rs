// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! `registry list`, `registry check-form` and `plan`: the register's entries, what their
//! forms ask and what a selection would send.

use super::*;

pub(super) fn list_register(kind: Option<Kind>, query: &str, json: bool) -> Result<(), String> {
    let register = built_in_register()?;
    let query = query.trim().to_lowercase();
    let show_packs = kind.is_none() && query.is_empty();
    let mut entries = register
        .entries
        .values()
        .filter(|entry| {
            kind.is_none_or(|k| entry.kinds.contains(&k))
                && (query.is_empty()
                    || [&entry.id, &entry.name, &entry.legal_entity]
                        .iter()
                        .any(|field| field.to_lowercase().contains(&query)))
        })
        .peekable();
    if json {
        let packs: Vec<Value> = register
            .packs
            .values()
            .filter(|_| show_packs)
            .map(|p| json!({ "id": p.id, "name": p.name, "description": p.description, "entries": p.entries }))
            .collect();
        let entries: Vec<Value> = entries
            .map(|e| {
                json!({
                    "id": e.id,
                    "name": e.name,
                    "kinds": e.kinds,
                    "overseas": e.is_overseas(),
                    "obsolete": e.obsolete.is_some(),
                })
            })
            .collect();
        println!("{}", json!({ "packs": packs, "entries": entries }));
        return Ok(());
    }
    for pack in register.packs.values().filter(|_| show_packs) {
        println!(
            "pack    {}: {} ({} entries)",
            pack.id,
            pack.description,
            pack.entries.len()
        );
    }
    if !query.is_empty() && entries.peek().is_none() {
        eprintln!("No matching entries.");
    }
    for entry in entries {
        println!("entry   {}: {}", entry.id, entry.name);
    }
    Ok(())
}

/// The most of a saved form page `registry check-form` reads.
const MAX_PAGE: u64 = 5 * 1024 * 1024;
/// Characters of a field's name or label `registry check-form` shows.
const MAX_LABEL: usize = 60;

/// A form's address and the levers the register says it carries.
type FormLevers = (String, Vec<Lever>);
/// A register entry and the forms of it to show.
type EntryForms<'a> = (&'a Entry, Vec<FormLevers>);

pub(super) fn check_form(target: &str, page: Option<&Path>, json: bool) -> Result<(), String> {
    let register = built_in_register()?;
    let entries = form_target(&register, target)?;
    let page = page.map(read_page).transpose()?;
    if json {
        println!("{}", form_json(&entries, page.as_ref()));
        return Ok(());
    }
    if entries.is_empty() {
        println!("Not in the register, so no request is recorded for this form.");
        println!("Form: {target}");
    }
    for (entry, forms) in &entries {
        println!("{}: {}", entry.id, entry.name);
        if forms.is_empty() {
            println!("The register has no web form for this business.");
        }
        for (url, levers) in forms {
            println!("Form: {url}");
            if levers.is_empty() {
                println!("  carries no request in the register");
            }
            for lever in levers {
                let law = law::law(*lever);
                println!("  {}: {} ({})", lever.name(), law.title, law.provision);
            }
        }
    }
    match &page {
        None => println!(
            "Save the form page from your browser and add --page <file> to list what it asks of you."
        ),
        Some(page) => print_form_page(page),
    }
    println!(
        "HadesHelm sent nothing and read no profile. It reads the saved page's fields by their \
         words, not hidden sections, forms a script draws, a form inside a frame, later steps or \
         the page's text, so check the form itself before you fill it in."
    );
    Ok(())
}

/// The entries `target` names (an entry ID, or the address of a form they share) and the
/// forms of each to show: none for an address outside the register. Refuses an address
/// that is not http or https.
fn form_target<'a>(register: &'a Register, target: &str) -> Result<Vec<EntryForms<'a>>, String> {
    if !target.contains(':') {
        let entry = register.entries.get(target).ok_or_else(|| {
            format!(
                "no register entry `{target}`; `hadeshelm registry list --query <name>` finds one"
            )
        })?;
        return Ok(vec![(entry, forms_of(entry))]);
    }
    let scheme = target
        .split_once("://")
        .map(|(s, _)| s.to_ascii_lowercase());
    if !matches!(scheme.as_deref(), Some("http" | "https")) {
        return Err(format!("`{target}` is not an http or https address"));
    }
    let wanted = address_key(target);
    Ok(register
        .entries
        .values()
        .filter_map(|entry| {
            let mut forms = forms_of(entry);
            forms.retain(|(url, _)| address_key(url) == wanted);
            (!forms.is_empty()).then_some((entry, forms))
        })
        .collect())
}

/// An entry's web forms, then its page to check unless that is one of them.
fn forms_of(entry: &Entry) -> Vec<FormLevers> {
    let mut forms: Vec<FormLevers> = entry
        .channels
        .iter()
        .filter(|c| c.kind == ChannelKind::WebForm)
        .map(|c| (c.address.clone(), c.levers.clone()))
        .collect();
    if let Some(check) = &entry.manual_check {
        let key = address_key(&check.url);
        if forms.iter().all(|(url, _)| address_key(url) != key) {
            forms.push((check.url.clone(), Vec::new()));
        }
    }
    forms
}

/// An address with its scheme and host in lowercase and no trailing `/`, so that
/// addresses differing only there compare equal.
fn address_key(url: &str) -> String {
    let (scheme, rest) = url.split_once("://").unwrap_or(("", url));
    let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    format!(
        "{}://{}{}",
        scheme.to_ascii_lowercase(),
        host.to_ascii_lowercase(),
        path.strip_suffix('/').unwrap_or(path)
    )
}

/// Read a saved form page, refusing one over [`MAX_PAGE`], in UTF-16, holding an escape
/// byte or saved as a single file (MHTML).
fn read_page(path: &Path) -> Result<form::FormPage, String> {
    use std::io::Read;
    let cannot = |e: std::io::Error| format!("cannot read {}: {e}", path.display());
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(cannot)?
        .take(MAX_PAGE + 1)
        .read_to_end(&mut bytes)
        .map_err(cannot)?;
    if bytes.len() as u64 > MAX_PAGE {
        return Err(format!(
            "{} is over 5 MiB; save the form page as HTML only",
            path.display()
        ));
    }
    // HTML holds no NUL byte; UTF-16 text holds one in every other byte of its markup. An
    // ISO-2022 page's escape sequences vanish as a browser decodes it, even inside a tag.
    if bytes.starts_with(&[0xFE, 0xFF])
        || bytes.starts_with(&[0xFF, 0xFE])
        || bytes.iter().take(512).any(|&b| b == 0)
        || bytes.contains(&0x1B)
    {
        return Err(format!(
            "{} is not UTF-8 text (it looks like UTF-16 or ISO-2022); save the form page again as HTML in UTF-8",
            path.display()
        ));
    }
    // A page saved as a single file is MHTML: mail headers, then quoted-printable HTML.
    let start = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    if start.trim_ascii_start().first().is_some_and(|&b| b != b'<') {
        return Err(format!(
            "{} is not an HTML page (a page saved as a single file is MHTML); save the form page again as 'HTML only' or 'complete'",
            path.display()
        ));
    }
    Ok(form::read(&String::from_utf8_lossy(&bytes)))
}

/// Text from a saved page as it may be shown: each control, bidirectional and line
/// separator character, and the invisible or blank-looking ones listed below, written as
/// its `\u{..}` escape and each run of other whitespace as one space, so the page can
/// neither forge nor hide nor reorder a line, cut at [`MAX_LABEL`] characters.
fn visible(text: &str) -> String {
    let mut shown = String::new();
    let mut space = false;
    for c in text.chars() {
        let hidden = c.is_control()
            || matches!(
                c,
                '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}'
            )
            || matches!(c, '\u{2028}' | '\u{2029}' | '\u{2066}'..='\u{2069}')
            || matches!(
                c,
                '\u{ad}'
                    | '\u{115f}'
                    | '\u{1160}'
                    | '\u{200b}'..='\u{200d}'
                    | '\u{2060}'
                    | '\u{2800}'
                    | '\u{3164}'
                    | '\u{feff}'
                    | '\u{ffa0}'
                    | '\u{e0000}'..='\u{e007f}'
            );
        if hidden {
            shown.extend(c.escape_unicode());
        } else if c.is_whitespace() {
            if !space {
                shown.push(' ');
            }
        } else {
            shown.push(c);
        }
        space = !hidden && c.is_whitespace();
    }
    shown.chars().take(MAX_LABEL).collect()
}

fn print_form_page(page: &form::FormPage) {
    println!("Fields in the saved page: {}", page.fields.len());
    for asked in &page.fields {
        let field = &asked.field;
        let label = visible(&field.label);
        let label = if label.is_empty() {
            String::new()
        } else {
            format!(" '{label}'")
        };
        let required = if field.required { ", required" } else { "" };
        let personal = asked
            .personal
            .map_or(String::new(), |p| format!(", asks for {}", named(p)));
        let name = if field.name.is_empty() {
            "(no name)".to_owned()
        } else {
            visible(&field.name)
        };
        println!("  {name}{label}{required}{personal}");
    }
    if page.fields.is_empty() {
        println!(
            "  none found: a script may draw the form or a frame may hold it. Save the page again once the form shows."
        );
    }
    if let n @ 1.. = page.frames {
        println!("Frames in the saved page: {n}; their forms are not read");
    }
    let personal: Vec<String> = page.personal().into_iter().map(named).collect();
    let listed = if personal.is_empty() {
        "none found".to_owned()
    } else {
        personal.join(", ")
    };
    // A form can ask for more than its saved page shows, so a miss is never a 'no'.
    let found = |answer: form::Answer| match answer {
        form::Answer::Yes => "yes",
        form::Answer::Unclear => "unclear: open the page and look for it yourself",
        form::Answer::NoneFound => "none found in the saved page",
    };
    println!("Personal details asked for: {listed}");
    println!("Needs an account: {}", found(page.account));
    println!(
        "Needs an identity document: {}",
        found(page.identity_document)
    );
}

fn form_json(entries: &[EntryForms<'_>], page: Option<&form::FormPage>) -> Value {
    let entries: Vec<Value> = entries
        .iter()
        .map(|(entry, forms)| {
            let forms: Vec<Value> = forms
                .iter()
                .map(|(url, levers)| {
                    let levers: Vec<Value> = levers
                        .iter()
                        .map(|l| json!({ "lever": l, "title": law::law(*l).title, "provision": law::law(*l).provision }))
                        .collect();
                    json!({ "url": url, "levers": levers })
                })
                .collect();
            json!({ "id": entry.id, "name": entry.name, "forms": forms })
        })
        .collect();
    let page = page.map(|page| {
        let fields: Vec<Value> = page
            .fields
            .iter()
            .map(|a| {
                json!({
                    "name": visible(&a.field.name),
                    "label": visible(&a.field.label),
                    "element": a.field.element,
                    "type": visible(&a.field.kind),
                    "required": a.field.required,
                    "personal": a.personal,
                })
            })
            .collect();
        // `true` when found, `"unclear"` when the person should read the page, else `null`:
        // the saved page cannot show that the form needs none.
        let found = |answer: form::Answer| match answer {
            form::Answer::Yes => json!(true),
            form::Answer::Unclear => json!("unclear"),
            form::Answer::NoneFound => Value::Null,
        };
        json!({
            "fields": fields,
            "personal": page.personal(),
            "account": found(page.account),
            "identity_document": found(page.identity_document),
            "frames": page.frames,
        })
    });
    json!({ "entries": entries, "page": page })
}

pub(super) fn show_plan(selection: &Selection, exclude: &[String]) -> Result<(), String> {
    let register = built_in_register()?;
    let steps = plan::plan_excluding(&register, selection, exclude)?;
    for step in &steps {
        match step {
            Step::Letter {
                entry,
                channel,
                levers,
            } => {
                println!(
                    "letter  {}  by {} to {}",
                    entry.id,
                    channel.kind.label(),
                    channel.address
                );
                for &lever in levers {
                    let row = law::law(lever);
                    println!(
                        "    {} ({}; {})",
                        lever.name(),
                        row.provision,
                        deadline_summary(row.deadline)
                    );
                }
                println!("    details used: {}", field_names(entry));
            }
            Step::Overseas { entry } => print_overseas(entry),
            Step::Skip { entry, reason } => println!("skip    {}: {reason}", entry.id),
        }
    }
    access_warning(selection);
    Ok(())
}

pub(super) fn show_plan_json(selection: &Selection, exclude: &[String]) -> Result<(), String> {
    let register = built_in_register()?;
    let steps: Vec<Value> = plan::plan_excluding(&register, selection, exclude)?
        .iter()
        .map(step_json)
        .collect();
    let warnings: Vec<&str> = access_warning_text(selection).into_iter().collect();
    println!("{}", json!({ "steps": steps, "warnings": warnings }));
    Ok(())
}

pub(super) fn step_json(step: &Step) -> Value {
    match step {
        Step::Letter {
            entry,
            channel,
            levers,
        } => {
            let levers: Vec<Value> = levers
                .iter()
                .map(|&lever| {
                    let row = law::law(lever);
                    json!({
                        "lever": lever.name(),
                        "provision": row.provision,
                        "deadline": deadline_summary(row.deadline),
                    })
                })
                .collect();
            let details: Vec<&str> = entry
                .identity_fields
                .iter()
                .map(|&f| field_name(f))
                .collect();
            json!({
                "action": "letter",
                "entry": entry.id,
                "channel": channel.kind.label(),
                "address": channel.address,
                "levers": levers,
                "details_used": details,
            })
        }
        Step::Overseas { entry } => json!({
            "action": "manual",
            "entry": entry.id,
            "note": OVERSEAS_NOTE,
            "page_step": overseas_look(entry),
            "page": overseas_check(entry),
            "forms": overseas_forms(entry),
            "emails": overseas_channels(entry, ChannelKind::Email),
            "effort": effort_name(entry),
        }),
        Step::Skip { entry, reason } => json!({
            "action": "skip",
            "entry": entry.id,
            "reason": reason,
        }),
    }
}

pub(super) fn overseas_check(entry: &Entry) -> &str {
    entry.manual_check.as_ref().map_or("", |m| m.url.as_str())
}

pub(super) fn overseas_channels(entry: &Entry, kind: ChannelKind) -> Vec<&str> {
    entry
        .channels
        .iter()
        .filter(|c| c.kind == kind)
        .map(|c| c.address.as_str())
        .collect()
}

pub(super) fn overseas_forms(entry: &Entry) -> Vec<&str> {
    overseas_channels(entry, ChannelKind::WebForm)
}

pub(super) fn effort_name(entry: &Entry) -> String {
    format!("{:?}", entry.effort).to_lowercase()
}

pub(super) fn overseas_look(entry: &Entry) -> &'static str {
    if entry.kinds.contains(&Kind::PeopleSearch) {
        "Search for yourself at"
    } else {
        "See"
    }
}

pub(super) fn print_overseas(entry: &Entry) {
    let forms = overseas_forms(entry);
    let how = if forms.is_empty() {
        format!(
            "email its own opt-out address {}",
            overseas_channels(entry, ChannelKind::Email).join(" or ")
        )
    } else {
        format!(
            "use its own opt-out or privacy request form at {}",
            forms.join(" or ")
        )
    };
    println!(
        "manual  {}: {OVERSEAS_NOTE} {} {}, then {how} (effort: {}).",
        entry.id,
        overseas_look(entry),
        overseas_check(entry),
        effort_name(entry)
    );
}

pub(super) fn access_warning_text(selection: &Selection) -> Option<&'static str> {
    let access = [Lever::App12, Lever::S20rAccess, Lever::S21tAccess];
    selection
        .levers
        .iter()
        .any(|l| access.contains(l))
        .then_some(
            "access requests return personal information. Make them only about yourself; \
             requesting someone else's information may be an offence.",
        )
}

pub(super) fn access_warning(selection: &Selection) {
    if let Some(text) = access_warning_text(selection) {
        println!("warning: {text}");
    }
}

pub(super) fn field_names(entry: &Entry) -> String {
    let names: Vec<&str> = entry
        .identity_fields
        .iter()
        .map(|&f| field_name(f))
        .collect();
    names.join(", ")
}

pub(super) fn field_name(field: IdentityField) -> &'static str {
    match field {
        IdentityField::FullName => "full name",
        IdentityField::AliasNames => "other names",
        IdentityField::Email => "email",
        IdentityField::Phone => "phone",
        IdentityField::DateOfBirth => "date of birth",
        IdentityField::Address => "address",
        IdentityField::PreviousAddresses => "previous addresses",
        IdentityField::Postcode => "postcode",
    }
}

pub(super) fn deadline_summary(deadline: Deadline) -> String {
    match deadline {
        Deadline::DaysAfter(n) | Deadline::DaysStarting(n) => format!("{n} days"),
        Deadline::BusinessDays(n) => format!("{n} business days"),
        Deadline::Reasonable {
            guide_days: Some(n),
        } => format!("a reasonable period, OAIC guide {n} days"),
        Deadline::Reasonable { guide_days: None } => "a reasonable period".to_owned(),
        Deadline::NotStated => "no time set".to_owned(),
    }
}
