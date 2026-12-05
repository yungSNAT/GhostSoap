use super::*;

const SAVED: &str = include_str!("../../../tests/fixtures/forms/opt-out.html.txt");

fn asks(page: &FormPage) -> Vec<(&str, Option<Personal>, bool)> {
    page.fields
        .iter()
        .map(|a| (a.field.name.as_str(), a.personal, a.field.required))
        .collect()
}

#[test]
fn reads_what_a_saved_form_asks_for() {
    let page = read(SAVED);
    assert_eq!(
        asks(&page),
        [
            ("input_1.3", Some(Personal::Name), true),
            ("input_1.6", Some(Personal::Name), true),
            ("contact", Some(Personal::Email), false),
            ("input_4", Some(Personal::Phone), false),
            ("dob", Some(Personal::DateOfBirth), true),
            ("street_address", Some(Personal::Address), false),
            ("company_name", None, false),
            ("upload", Some(Personal::IdentityDocument), false),
            ("account_password", None, true),
            ("message", None, false),
        ]
    );
    assert!(page.account);
    assert!(page.identity_document);
    assert_eq!(
        page.personal(),
        [
            Personal::Name,
            Personal::Address,
            Personal::DateOfBirth,
            Personal::IdentityDocument,
            Personal::Phone,
            Personal::Email,
        ]
    );
}

#[test]
fn a_page_without_fields_asks_nothing() {
    let page = read("<div id=\"app\"></div><script>render()</script>");
    assert!(page.fields.is_empty());
    assert!(page.personal().is_empty());
    assert!(!page.account);
    assert!(!page.identity_document);
}

#[test]
fn names_details_by_type_autocomplete_and_words() {
    let page = read(
        "<input name=a autocomplete=tel-national><input name=passport_no>\
         <input name=b aria-label=\"Postcode\"><input name=c placeholder=\"Surname\">\
         <input name=organisation_name><input name=username><input name=birthday>",
    );
    assert_eq!(
        asks(&page),
        [
            ("a", Some(Personal::Phone), false),
            ("passport_no", Some(Personal::IdentityDocument), false),
            ("b", Some(Personal::Address), false),
            ("c", Some(Personal::Name), false),
            ("organisation_name", None, false),
            ("username", None, false),
            ("birthday", Some(Personal::DateOfBirth), false),
        ]
    );
    assert!(!page.account);
    assert!(page.identity_document);
}
