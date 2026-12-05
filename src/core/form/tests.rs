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
        assert_eq!(read(html).identity_document, Answer::Yes, "{html}");
    }
    // Not uploads, but the crude scan sees one, so the person is told to look.
    for html in [
        "<!-- <input type=file> -->",
        "<script>'<input type=file>'</script>",
        "<textarea><input type=file></textarea>",
    ] {
        assert_eq!(read(html).identity_document, Answer::Unclear, "{html}");
    }
    let html = "<p>1 < 2 type=file</p><input type=text>";
    assert_eq!(read(html).identity_document, Answer::NoneFound);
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
    assert_eq!(page.account, Answer::Yes);
    assert_eq!(page.identity_document, Answer::Yes);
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
    assert_eq!(page.account, Answer::NoneFound);
    assert_eq!(page.identity_document, Answer::NoneFound);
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
    assert_eq!(page.account, Answer::NoneFound);
    assert_eq!(page.identity_document, Answer::Yes);
}

#[test]
fn a_file_input_in_a_template_or_noscript_still_counts() {
    for html in [
        "<template><div><input type=file name=id></div></template>",
        "<noscript><input type=file name=id></noscript>",
    ] {
        assert_eq!(read(html).identity_document, Answer::Yes, "{html}");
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
    assert_eq!(page.identity_document, Answer::Yes);
}

#[test]
fn a_password_field_without_a_name_still_needs_an_account() {
    let page = read("<label>Password <input type=password required></label>");
    assert_eq!(page.account, Answer::Yes);
    assert_eq!(page.fields[0].field.label, "Password");
}

#[test]
fn an_upload_behind_a_long_reference_still_counts() {
    let page = read("<input type=\"&#0000000102;ile\">");
    assert_eq!(page.identity_document, Answer::Yes);
}

#[test]
fn counts_frames_and_a_srcdoc_frame_is_unclear() {
    let page = read("<IFRAME src=a></iframe><frame/><frameset><iframes><iframe");
    assert_eq!(page.frames, 3);
    assert_eq!(page.account, Answer::Unclear); // the last tag is unterminated
    let page = read("<iframe src=\"https://forms.example/1\" title=srcdoc></iframe>");
    assert_eq!((page.frames, page.account), (1, Answer::Unclear));
    let page = read("<iframe src=\"https://forms.example/1\"></iframe><p>srcdoc</p>");
    assert_eq!((page.frames, page.account), (1, Answer::NoneFound));
}

#[test]
fn an_upload_after_an_abrupt_comment_still_counts() {
    for html in ["<!--><input type=file>", "<!---><input type=file>"] {
        assert_eq!(read(html).identity_document, Answer::Yes, "{html}");
    }
}

/// Pages from reviews of this command, each built to make the reader miss an upload, an
/// identity document or a password field.
const CRAFTED: [(&str, bool); 22] = [
    // (page, whether the sign is a password field rather than an identity document)
    ("<input type=\"&#102ile\">", false),
    ("<!-- x --!><input type=file><!-- -->", false),
    ("<!--<input type=file>", false),
    ("<iframe><textarea></iframe><input hidden type=file>", false),
    ("<textarea type=hidden name=passport></textarea>", false),
    (
        "<label for=x>Passport</label><label for=x>Number</label><input id=x name=q>",
        false,
    ),
    (
        "<label for=\"&#120;\">Passport number</label><input id=x name=q>",
        false,
    ),
    ("<input name=q aria-label=\"Tax file  number\">", false),
    ("<input name=tax_file_number>", false),
    (
        "<div hidden id=proof><label>Passport <input name=p></label></div>",
        false,
    ),
    (
        "<select name=kind><option>Passport<option>Driver licence</select>",
        false,
    ),
    (
        "<label>Email <span hidden>passport required</span><input name=e></label>",
        false,
    ),
    ("<p hidden>Note<input type=file name=a>", false),
    ("<input type=password required>", true),
    ("<div hidden><input type=password name=p></div>", true),
    ("<!-- --!><input type=password name=p>-->", true),
    ("<p hidden>Note</div><input type=password name=pw>", true),
    // A quote inside an unquoted value, or after an `=` that is no value's, opens no value.
    ("<input a=b=\"c d=\"e><f\" type=password>", true),
    ("<input a=b=\"c d=\"e><f\" type=file>", false),
    ("<input =\"a b=\"><c\" type=password>", true),
    ("<input a==\"b c=\"><d\" type=file>", false),
    (
        "<iframe srcdoc=\"&lt;input type=password&gt;\"></iframe>",
        true,
    ),
];

#[test]
fn a_crafted_page_never_gets_the_all_clear() {
    let missed: Vec<&str> = CRAFTED
        .into_iter()
        .filter(|&(html, password)| {
            let page = read(html);
            let answer = if password {
                page.account
            } else {
                page.identity_document
            };
            answer == Answer::NoneFound
        })
        .map(|(html, _)| html)
        .collect();
    assert!(missed.is_empty(), "{missed:#?}");
}

/// Ways to write a sign of an upload (`false`) or a password field (`true`).
const SIGNS: [(&str, bool); 21] = [
    ("<input type=file name=proof>", false),
    ("<INPUT TYPE=FILE NAME=proof>", false),
    ("<input\r\n type = \"file\"\tname=proof>", false),
    ("<input type='&#102;ile'>", false),
    ("<input type=\"&#x66;ILE\">", false),
    ("<input type=\"&#0000000102;ile\">", false),
    ("<input type=\"&#102ile\">", false),
    ("<input/type=file>", false),
    ("<input title=\">\" type=file>", false),
    ("<input title=\"<\" type=file>", false),
    ("<input title=\"<input\" type=file>", false),
    ("<input hidden disabled type=file>", false),
    ("<input type=file", false),
    ("<input a=b='c d='e><f' type=file>", false),
    ("<label>Pass&shy;port <input name=a></label>", false),
    (
        "<input name=a aria-label=\"Tax&nbsp;file &#32; number\">",
        false,
    ),
    ("<input type=password>", true),
    ("<input type=PASSWORD name=pw required>", true),
    ("<input type=\"&#112;assword\">", true),
    ("<input\r\ntype='pass&#0000000119;ord'>", true),
    ("<input name=pw type=password hidden>", true),
];

/// Places a page can put a sign, at `{}`: comments, raw text, nesting and stray end tags.
const WRAPPERS: [&str; 25] = [
    "{}",
    "<!-- {} -->",
    "<!-->{}",
    "<!--->{}",
    "<!-- x --!>{}<!-- -->",
    "<!--{}",
    "<template>{}</template>",
    "<noscript>{}</noscript>",
    "<svg>{}</svg>",
    "<select>{}</select>",
    "<textarea>{}</textarea>",
    "<textarea></textarea>{}",
    "<script>a</script>{}",
    "<style>{}</style>",
    "<label>Proof {}</label>",
    "<div hidden>{}</div>",
    "<p hidden>{}",
    "</textarea>{}",
    "</select>{}",
    "</template>{}",
    "</label>{}",
    "<iframe><textarea></iframe>{}",
    "<math>{}</math>",
    "<div title='{}'>",
    "\r\n{}\r\n",
];

#[test]
fn no_wrapping_or_spelling_of_a_sign_gets_the_all_clear() {
    for (sign, password) in SIGNS {
        for outer in WRAPPERS {
            for inner in WRAPPERS {
                let html = outer.replace("{}", &inner.replace("{}", sign));
                let page = read(&html);
                let answer = if password {
                    page.account
                } else {
                    page.identity_document
                };
                assert_ne!(answer, Answer::NoneFound, "{html:?}");
            }
        }
    }
}

/// Saved opt-out and contact forms as common site builders write them, with no upload,
/// password field or identity document.
const ORDINARY: [&str; 6] = [
    r#"<!DOCTYPE html>
<html lang="en-AU"><head><meta charset="utf-8"><title>Opt out | Example Data</title>
<link rel="stylesheet" href="/css/site.css">
<style>input[type="text"], select { width: 100%; } .error > p { color: #b00; }</style>
<script>/*! @license MIT */ window.dataLayer = window.dataLayer || []; if (a < b && c > d) {}</script>
</head><body>
<!-- Google Tag Manager (noscript) -->
<noscript><iframe src="https://www.googletagmanager.com/ns.html?id=GTM-ABC" height="0" width="0" style="display:none"></iframe></noscript>
<nav><a href="/">Home</a> | <a href="/privacy">Privacy policy</a></nav>
<main><h1>Remove my details</h1><p>Fill in this form and we&#8217;ll remove you within 30 days.
<form method="post" action="/opt-out">
<input type="hidden" name="_token" value="a1b2c3">
<label for="name">Full name</label><input type="text" id="name" name="name" required>
<label for="email">Email address</label><input type="email" id="email" name="email" required>
<label for="state">State</label><select id="state" name="state"><option value="">Choose&hellip;</option><option>NSW</option><option>VIC</option><option>QLD</option></select>
<label><input type="checkbox" name="confirm" required> I confirm these details are mine</label>
<button type="submit">Send request</button>
</form></main>
<footer>&copy; 2026 Example Data Pty Ltd &middot; Australian Credit Licence 123456</footer>
</body></html>"#,
    r#"<!DOCTYPE html><html><head><title>Contact &#8211; Example</title></head><body>
<div class="wpcf7" id="wpcf7-f12-p34-o1" lang="en-US" dir="ltr">
<form action="/contact/#wpcf7-f12-p34-o1" method="post" class="wpcf7-form init" novalidate="novalidate">
<div style="display: none;"><input type="hidden" name="_wpcf7" value="12" /><input type="hidden" name="_wpcf7_version" value="5.9" /></div>
<p><label> Your name (required)<br />
<span class="wpcf7-form-control-wrap" data-name="your-name"><input type="text" name="your-name" value="" size="40" aria-required="true" /></span> </label></p>
<p><label> Your email (required)<br />
<span class="wpcf7-form-control-wrap" data-name="your-email"><input type="email" name="your-email" value="" size="40" /></span> </label></p>
<p><label> Your message<br />
<span class="wpcf7-form-control-wrap" data-name="your-message"><textarea name="your-message" cols="40" rows="10"></textarea></span> </label></p>
<p><span class="wpcf7-list-item"><label><input type="checkbox" name="acceptance" value="1" /><span class="wpcf7-list-item-label">I agree to the privacy policy</span></label></span></p>
<p><input type="submit" value="Send" class="wpcf7-submit" /></p>
<div class="wpcf7-response-output" aria-hidden="true"></div>
</form></div>
<script type="text/javascript">//<![CDATA[
var wpcf7 = {"api":{"root":"https:\/\/example.com.au\/wp-json\/"}};
//]]></script>
</body></html>"#,
    r#"<!doctype html><html><body>
<form method="post" id="gform_3" action="/opt-out/">
<div class="gform_body"><ul id="gform_fields_3" class="gform_fields">
<li id="field_3_1" class="gfield"><label class="gfield_label" for="input_3_1">First name<span class="gfield_required">*</span></label>
<div class="ginput_container"><input name="input_1" id="input_3_1" type="text" value="" aria-required="true"></div></li>
<li id="field_3_2" class="gfield"><label class="gfield_label" for="input_3_2">Last name</label>
<div class="ginput_container"><input name="input_2" id="input_3_2" type="text" value=""></div></li>
<li id="field_3_3" class="gfield"><fieldset><legend>What would you like us to do?</legend>
<input name="input_3" type="radio" value="Stop marketing" id="choice_3_3_0"><label for="choice_3_3_0">Stop sending me marketing</label>
<input name="input_3" type="radio" value="Delete" id="choice_3_3_1"><label for="choice_3_3_1">Delete my details</label>
</fieldset></li>
<li id="field_3_4" class="gfield gfield_visibility_hidden"><label for="input_3_4">Leave this empty</label><input name="input_4" id="input_3_4" type="text" autocomplete="off"></li>
</ul></div>
<div class="gform_footer"><input type="submit" id="gform_submit_button_3" value="Submit"></div>
</form>
<p>Questions? Call 1300 000 000.
</body></html>"#,
    r#"<!DOCTYPE html><html><head>
<script type="application/ld+json">{"@context":"https://schema.org","@type":"Organization","name":"Example"}</script>
</head><body><div id="__next"><header><svg aria-hidden="true" viewBox="0 0 24 24"><title>Menu</title><path d="M3 6h18M3 12h18"/></svg></header>
<main><form class="optout" data-testid="optout-form">
<div class="field"><label for=":r1:">Email</label><input id=":r1:" name="email" type="email" autocomplete="email" placeholder="you@example.com"></div>
<div class="field"><label for=":r2:">Mobile</label><input id=":r2:" name="phone" type="tel" autocomplete="tel"></div>
<div class="field"><label for=":r3:">Postcode</label><input id=":r3:" name="postcode" inputmode="numeric" maxlength="4"></div>
<button type="submit" disabled>Opt out</button></form></main></div>
<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"title":"Opt out"}},"page":"/opt-out"}</script>
<script src="/_next/static/chunks/main.js" async></script>
</body></html>"#,
    r#"<html><head><title>Unsubscribe</title><!--[if lt IE 9]><script src="html5shiv.js"></script><![endif]--></head>
<body><table width="100%"><tr><td>
<form action="https://forms.example.net/u" method="post" class="hs-form">
<div class="hs_firstname field"><label for="firstname-1"><span>First name</span><span class="hs-form-required">*</span></label>
<div class="input"><input id="firstname-1" name="firstname" required type="text" class="hs-input" inputmode="text" autocomplete="given-name"></div></div>
<div class="hs_email field"><label for="email-1"><span>Email</span></label><div class="input"><input id="email-1" name="email" required type="email" class="hs-input" autocomplete="email"></div></div>
<div class="legal-consent-container"><p>You can unsubscribe at any time.&nbsp;See our privacy notice.</p>
<label><input type="checkbox" name="LEGAL_CONSENT.subscription_type_1" value="true"><span>I no longer want marketing emails</span></label></div>
<input type="submit" class="hs-button primary" value="Unsubscribe">
</form>
</td></tr></table></body></html>"#,
    r#"<!DOCTYPE html>
<html><body>
<form id="request" method="post">
<fieldset><legend>About you</legend>
<label>Given name <input name="given" autocomplete="given-name" required></label>
<label>Family name <input name="family" autocomplete="family-name" required></label>
<label>Suburb <input name="suburb" list="suburbs"></label>
<datalist id="suburbs"><option value="Parramatta"><option value="Penrith"></datalist>
</fieldset>
<details><summary>Why we ask</summary><p>We match your request to our records.</p></details>
<label for="msg">Anything else?</label>
<textarea id="msg" name="msg" maxlength="500" placeholder="Optional"></textarea>
<output name="left" for="msg">500</output> characters left
<div class="g-recaptcha" data-sitekey="6Lc-example"></div>
<textarea id="g-recaptcha-response" name="g-recaptcha-response" style="display: none;"></textarea>
<input type="submit" value="Send">
</form>
<script>document.getElementById("msg").addEventListener("input", e => { if (e.target.value.length > 450) {} });</script>
</body></html>"#,
];

#[test]
fn an_ordinary_form_page_gets_the_all_clear() {
    for html in ORDINARY {
        let page = read(html);
        assert!(!page.fields.is_empty(), "{html}");
        assert_eq!(
            (page.account, page.identity_document),
            (Answer::NoneFound, Answer::NoneFound),
            "{html}"
        );
    }
}
