// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! What a saved form page would ask of the user: its fields, which ask for personal
//! details, and whether it needs an account or an identity document. The rules are word
//! patterns over each field's name, `id`, `autocomplete` and label, so they can miss a field
//! or misname one; a form drawn by a script shows no fields at all. Neither answer is 'none
//! found' unless a crude second scan of the raw page agrees and the reader met nothing it
//! does not fully handle.

use serde::Serialize;

use crate::core::html::{self, Field};

/// A personal detail a form field asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Personal {
    Name,
    Address,
    DateOfBirth,
    IdentityDocument,
    Phone,
    Email,
}

/// One field and the personal detail it asks for, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub field: Field,
    pub personal: Option<Personal>,
}

/// Whether a saved page shows that its form asks for something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    /// The reader found none, but the crude scan found a sign of one or the reader met
    /// markup it does not fully handle: the person should read the page.
    Unclear,
    /// Neither scan found one: not that the form asks for none.
    NoneFound,
}

/// What a form page asks of the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormPage {
    pub fields: Vec<Asked>,
    /// A password field: the form needs an account.
    pub account: Answer,
    /// A file upload anywhere in the page, shown or not, or a field naming an identity
    /// document.
    pub identity_document: Answer,
    /// How many `iframe` and `frame` tags the page holds: a form inside one is not read.
    pub frames: usize,
}

impl FormPage {
    /// The personal details the fields ask for, each once.
    pub fn personal(&self) -> Vec<Personal> {
        let mut found: Vec<Personal> = self.fields.iter().filter_map(|a| a.personal).collect();
        found.sort_unstable();
        found.dedup();
        found
    }
}

/// Read the fields of a saved form page.
pub fn read(page: &str) -> FormPage {
    let (fields, unsure) = html::read_fields(page);
    let fields: Vec<Asked> = fields
        .into_iter()
        .map(|field| Asked {
            personal: personal(&field),
            field,
        })
        .collect();
    let (upload, unsure_upload) = html::has_file_input(page);
    // A frame's `srcdoc` holds a page of its own, which neither scan reads.
    let (frames, srcdoc) = html::frames(page);
    // The crude scan: signs in the tags and labels as written, hidden, commented or not.
    let (mut crude_upload, mut crude_password, mut crude_document) = (false, false, false);
    for run in html::crude_runs(page) {
        let squashed: String = run
            .chars()
            .filter(|&c| c.is_alphanumeric() || c == '=')
            .collect();
        crude_upload |= squashed.contains("type=file");
        crude_password |= squashed.contains("password");
        crude_document |= names_document(&run);
    }
    let answer = |found: bool, sign: bool| {
        if found {
            Answer::Yes
        } else if sign || unsure || unsure_upload || srcdoc {
            Answer::Unclear
        } else {
            Answer::NoneFound
        }
    };
    FormPage {
        account: answer(
            fields.iter().any(|a| a.field.kind == "password"),
            crude_password,
        ),
        identity_document: answer(
            upload
                || fields
                    .iter()
                    .any(|a| a.personal == Some(Personal::IdentityDocument)),
            crude_upload || crude_document,
        ),
        fields,
        frames,
    }
}

/// Words that name an identity document wherever they appear in a field's words, whatever
/// spaces or punctuation fall between their letters.
const DOCUMENTS: [&str; 14] = [
    "licence",
    "license",
    "passport",
    "medicare",
    "identity document",
    "proof of identity",
    "proof of your identity",
    "verify your identity",
    "identification",
    "birth certificate",
    "proof of age",
    "immicard",
    "utility bill",
    "tax file number",
];
/// Short words that name one only as whole words: 'paid card' holds no 'id card', and a
/// 'customer ID' is no identity document.
const DOCUMENT_WORDS: [&str; 5] = ["photo id", "proof of id", "id card", "id document", "tfn"];

/// Whether `text` names an identity document: a phrase in [`DOCUMENTS`] with spaces and
/// punctuation ignored, or a whole word in [`DOCUMENT_WORDS`].
fn names_document(text: &str) -> bool {
    let lower = text.to_lowercase();
    let squashed: String = lower.chars().filter(|c| c.is_alphanumeric()).collect();
    let whole: String = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .fold(" ".to_owned(), |all, w| all + w + " ");
    DOCUMENTS
        .iter()
        .any(|d| squashed.contains(&d.replace(' ', "")))
        || DOCUMENT_WORDS
            .iter()
            .any(|w| whole.contains(&format!(" {w} ")))
}

/// The personal detail `field` asks for, by its type and words. The order matters: an
/// 'email address' is an email, not an address, and a 'business name' is no one's name.
fn personal(field: &Field) -> Option<Personal> {
    let words = format!(
        "{} {} {} {}",
        field.name, field.id, field.autocomplete, field.label
    )
    .to_lowercase();
    let has = |list: &[&str]| list.iter().any(|w| words.contains(w));
    if field.kind == "file" || names_document(&words) {
        Some(Personal::IdentityDocument)
    } else if field.kind == "password" {
        None
    } else if has(&["birth", "dob", "bday"]) {
        Some(Personal::DateOfBirth)
    } else if field.kind == "email" || has(&["email", "e-mail"]) {
        Some(Personal::Email)
    } else if field.kind == "tel"
        || field.autocomplete.starts_with("tel")
        || has(&["phone", "mobile"])
    {
        Some(Personal::Phone)
    } else if has(&["address", "street", "suburb", "postcode", "postal", "zip"]) {
        Some(Personal::Address)
    } else if has(&["name", "given", "surname"])
        && !has(&[
            "business",
            "company",
            "organisation",
            "organization",
            "username",
        ])
    {
        Some(Personal::Name)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
