use super::*;

const SAVED: &str = include_str!("../../../tests/fixtures/forms/opt-out.html.txt");

fn asks(page: &FormPage) -> Vec<(&str, Option<Personal>, bool)> {
    page.fields
        .iter()
        .map(|a| (a.field.name.as_str(), a.personal, a.field.required))
        .collect()
}

#[test]
fn any_file_input_means_an_identity_document() {
    for html in [
        "<input type=file hidden>",
        "<div hidden><input type=file name=proof></div>",
        "<input type=\"&#102;ile\">",
        "<fieldset disabled><input type=FILE name=doc></fieldset>",
        "<input name=doc><input type=file name=doc disabled>",
    ] {
        assert!(read(html).identity_document, "{html}");
    }
    for html in [
        "<!-- <input type=file> -->",
        "<script>'<input type=file>'</script>",
        "<textarea><input type=file></textarea>",
        "<p>1 < 2 type=file</p><input type=text>",
    ] {
        assert!(!read(html).identity_document, "{html}");
    }
}

#[test]
fn names_identity_documents_by_their_many_words() {
    for words in [
        "Driver licence",
        "Passport number",
        "Medicare card",
        "Proof of identity",
        "Tax file number",
        "Photo ID",
        "Proof of ID",
        "id_card",
        "Identification",
        "Proof of your identity",
        "Verify your identity",
        "Birth certificate",
        "Proof of age card",
        "ImmiCard number",
        "TFN",
        "Utility bill",
    ] {
        let page = read(&format!("<input name=x aria-label=\"{words}\">"));
        assert_eq!(
            asks(&page),
            [("x", Some(Personal::IdentityDocument), false)],
            "{words}"
        );
    }
    for words in ["Customer ID", "paid card", "user_id"] {
        let page = read(&format!("<input name=x aria-label=\"{words}\">"));
        assert_eq!(asks(&page), [("x", None, false)], "{words}");
    }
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

#[test]
fn a_file_input_in_a_template_or_noscript_still_counts() {
    for html in [
        "<template><div><input type=file name=id></div></template>",
        "<noscript><input type=file name=id></noscript>",
    ] {
        assert!(read(html).identity_document, "{html}");
    }
}

#[test]
fn a_repeated_name_hides_no_field_from_the_check() {
    let page = read(
        "<input name=\"f[]\" aria-label=\"Full name\">\
         <input name=\"f[]\" aria-label=\"Passport number\">",
    );
    assert_eq!(
        asks(&page),
        [
            ("f[]", Some(Personal::Name), false),
            ("f[]", Some(Personal::IdentityDocument), false),
        ]
    );
    assert!(page.identity_document);
}

#[test]
fn a_password_field_without_a_name_still_needs_an_account() {
    assert!(read("<label>Password <input type=password required></label>").account);
}

#[test]
fn an_upload_behind_a_long_reference_still_counts() {
    assert!(read("<input type=\"&#0000000102;ile\">").identity_document);
}

#[test]
fn an_upload_after_an_abrupt_comment_still_counts() {
    for html in ["<!--><input type=file>", "<!---><input type=file>"] {
        assert!(read(html).identity_document, "{html}");
    }
}
