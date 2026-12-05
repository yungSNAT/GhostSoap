// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

use std::path::Path;
use std::process::{Command, Output};

use hadeshelm::core::register::{self, Quality};
use hadeshelm::io;

fn registry_check(path: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
        .args(["registry", "check", "--path", path])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run hadeshelm")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn shipped_register_passes() {
    let out = registry_check("registry/au");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("errors: 0,"));
}

#[test]
fn built_in_register_passes() {
    let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
        .args(["registry", "check"])
        .current_dir(env!("CARGO_TARGET_TMPDIR"))
        .output()
        .expect("run hadeshelm");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Checked 89 entries and 12 packs; errors: 0,"));
}

#[test]
fn built_in_register_matches_the_files() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("registry/au");
    let files = io::register::load(&dir).expect("read register");
    let built_in = hadeshelm::core::embedded::register();
    let pairs = |f: &[register::SourceFile]| -> Vec<(String, String)> {
        f.iter().map(|s| (s.name.clone(), s.text.clone())).collect()
    };
    assert_eq!(pairs(&built_in.entries), pairs(&files.entries));
    assert_eq!(pairs(&built_in.packs), pairs(&files.packs));
}

#[test]
fn shipped_register_meets_its_targets() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("registry/au");
    let files = io::register::load(&dir).expect("read register");
    let today = jiff::ZonedDateTime::now().date();
    let report = register::check(&files.entries, &files.packs, today);
    assert_eq!(report.errors(), 0, "{:?}", report.findings);
    assert!(report.entries >= 25, "{} entries", report.entries);
    let mut packs: Vec<_> = files.packs.iter().map(|p| p.name.as_str()).collect();
    packs.sort_unstable();
    assert_eq!(
        packs,
        [
            "banks-and-lenders.toml",
            "credit.toml",
            "data-breaches.toml",
            "insurers.toml",
            "loyalty.toml",
            "marketing.toml",
            "people-search.toml",
            "property.toml",
            "recruitment.toml",
            "retail.toml",
            "start-here.toml",
            "telecommunications.toml"
        ]
    );
    // Ryan's decision (plan decision 8): SEEK is sent only when named with --entry.
    for pack in &files.packs {
        let pack: register::Pack = toml::from_str(&pack.text).expect("parse pack");
        assert!(
            !pack.entries.iter().any(|e| e == "seek-au"),
            "seek-au is in pack {}",
            pack.id
        );
    }
    for file in &files.entries {
        let entry: register::Entry = toml::from_str(&file.text).expect("parse entry");
        assert!(
            matches!(entry.quality, Quality::Tested | Quality::Verified),
            "{} is below verified",
            file.name
        );
    }
}

#[test]
fn entry_with_no_source_is_rejected() {
    let out = registry_check("tests/fixtures/registry/no-source");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("no-source-au.toml: no source"));
    assert!(text(&out.stdout).contains("errors: 1,"));
}

#[test]
fn malformed_entry_and_pack_fields_are_reported_together() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let fixture = include_str!("fixtures/registry/no-source/no-source-au.toml");
    let (entry, _) = fixture.split_once("[[channels]]").unwrap();
    let entry = entry.replace("kinds = [\"marketing-list\"]", "kinds = []");
    std::fs::write(
        root.join("no-source-au.toml"),
        format!("{entry}\n[manual_check]\nurl = \"http://example.invalid/manual\"\n"),
    )
    .unwrap();
    let retired = fixture.replace("no-source-au", "retired-au");
    std::fs::write(
        root.join("retired-au.toml"),
        format!("{retired}\n[obsolete]\nreason = \"out-of-scope\"\n"),
    )
    .unwrap();
    std::fs::create_dir(root.join("packs")).unwrap();
    for (id, entries) in [
        ("empty", "[]"),
        ("retired", "[\"retired-au\", \"retired-au\"]"),
    ] {
        std::fs::write(
            root.join("packs").join(format!("{id}.toml")),
            format!("id = \"{id}\"\nname = \"Fixture\"\ndescription = \"Fixture\"\nentries = {entries}\n"),
        )
        .unwrap();
    }
    let out = registry_check(root.to_str().unwrap());
    assert_eq!(out.status.code(), Some(1));
    let stderr = text(&out.stderr);
    for finding in [
        "kinds must not be empty",
        "channels must list at least one way to send a request",
        "manual_check.url `http://example.invalid/manual` is not an https URL",
        "pack lists no entries",
        "pack lists obsolete entry `retired-au`",
        "pack lists `retired-au` twice",
    ] {
        assert!(stderr.contains(finding), "missing {finding:?}: {stderr}");
    }
}

#[test]
fn stale_verification_is_printed_as_a_warning_without_failing() {
    let tmp = tempfile::tempdir().unwrap();
    let fixture = include_str!("fixtures/registry/no-source/no-source-au.toml");
    let fixture = fixture.replace(
        "verified_at = 2026-10-24",
        "verified_at = 2000-01-01\nsources = [\"https://example.invalid/privacy\"]",
    );
    std::fs::write(tmp.path().join("no-source-au.toml"), fixture).unwrap();
    let out = registry_check(tmp.path().to_str().unwrap());
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stderr).starts_with("warning: "));
    assert!(text(&out.stderr).contains("verified_at"));
    assert!(text(&out.stdout).contains("errors: 0, warnings: 1"));
}

#[test]
fn missing_register_directory_is_an_error() {
    let out = registry_check("tests/fixtures/registry/does-not-exist");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("error: cannot read"));
}

#[test]
fn empty_register_directory_is_rejected() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("empty-register");
    std::fs::create_dir_all(&dir).expect("create empty register");
    let out = registry_check(dir.to_str().expect("utf-8 path"));
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("the register has no entry files"));
    assert!(text(&out.stdout).contains("errors: 1,"));
}

const SAVED_FORM: &str = "tests/fixtures/forms/opt-out.html.txt";
const EXPERIAN_FORM: &str = "https://www.experian.com.au/data-and-marketing/consumer-opt-out";

/// `hadeshelm registry check-form` with `args`, in a data folder that holds nothing.
fn check_form(args: &[&str]) -> Output {
    let home = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
        .args(["registry", "check-form"])
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("HADESHELM_HOME", home.path())
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run hadeshelm");
    // It writes nothing, not even a data folder.
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
    out
}

#[test]
fn check_form_lists_what_a_saved_form_asks_for() {
    let out = check_form(&["experian-marketing-au", "--page", SAVED_FORM]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    for line in [
        &format!("Form: {EXPERIAN_FORM}"),
        "  app7-no-marketing: Stop sending me direct marketing (APP 7.6(c), 7.7(a))",
        "Fields in the saved page: 10",
        "  input_1.3 'Given name', required, asks for name",
        "  upload 'Upload a copy of your driver licence', asks for identity-document",
        "  company_name 'Business name (if any)'",
        "Personal details asked for: name, address, date-of-birth, identity-document, phone, email",
        "Needs an account: yes",
        "Needs an identity document: yes",
        "HadesHelm sent nothing and read no profile. It reads the saved page's fields by their \
         words, not hidden sections, forms a script draws, a form inside a frame, later steps or \
         the page's text, so check the form itself before you fill it in.",
    ] {
        assert!(stdout.contains(line), "missing {line:?} in:\n{stdout}");
    }
    // What a script would add, hidden fields and text that looks like a field are not fields.
    for absent in [
        "injected_by_script",
        "csrf_token",
        "not_a_field",
        "templated",
    ] {
        assert!(!stdout.contains(absent), "{absent} listed");
    }
}

#[test]
fn check_form_finds_the_entry_by_its_form_address_and_prints_json() {
    let out = check_form(&[EXPERIAN_FORM, "--page", SAVED_FORM, "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["entries"].as_array().unwrap().len(), 1);
    let entry = &json["entries"][0];
    assert_eq!(entry["id"], "experian-marketing-au");
    assert_eq!(entry["forms"].as_array().unwrap().len(), 1);
    assert_eq!(entry["forms"][0]["url"], EXPERIAN_FORM);
    assert_eq!(entry["forms"][0]["levers"][0]["lever"], "app7-no-marketing");
    assert_eq!(
        entry["forms"][0]["levers"][0]["provision"],
        "APP 7.6(c), 7.7(a)"
    );
    let page = &json["page"];
    assert_eq!(page["account"], true);
    assert_eq!(page["identity_document"], true);
    assert_eq!(page["personal"][0], "name");
    assert_eq!(page["fields"][4]["name"], "dob");
    assert_eq!(page["fields"][4]["type"], "date");
    assert_eq!(page["fields"][4]["personal"], "date-of-birth");
    assert_eq!(page["fields"][6]["personal"], serde_json::Value::Null);
}

#[test]
fn check_form_without_a_page_names_the_forms_and_their_levers() {
    let out = check_form(&["apollo-au"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(stdout.starts_with("apollo-au: Apollo.io\nForm: https://www.apollo.io/privacy-policy/remove\n  carries no request in the register\n"));
    assert!(stdout.contains("add --page <file> to list what it asks of you"));
    let none = check_form(&["acceleon-au", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&none.stdout).unwrap();
    assert_eq!(json["entries"][0]["id"], "acceleon-au");
    assert_eq!(json["entries"][0]["forms"], serde_json::json!([]));
    assert_eq!(json["page"], serde_json::Value::Null);
    let stdout = text(&check_form(&["acceleon-au"]).stdout);
    assert!(stdout.contains("The register has no web form for this business."));
}

#[test]
fn check_form_reads_a_page_for_a_form_outside_the_register() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("app.html");
    std::fs::write(&page, "<div id=app></div><script>draw()</script>").unwrap();
    let page = page.to_str().unwrap();
    let out = check_form(&["HTTPS://forms.example.com/remove", "--page", page]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(stdout.starts_with("Not in the register, so no request is recorded for this form.\nForm: HTTPS://forms.example.com/remove\n"));
    assert!(
        stdout.contains("Fields in the saved page: 0\n  none found: a script may draw the form or a frame may hold it.")
    );
    // It cannot know that the form needs no account or identity document, so it never says so.
    assert!(stdout.contains(
        "Personal details asked for: none found\n\
         Needs an account: none found in the saved page\n\
         Needs an identity document: none found in the saved page\n"
    ));
    let json = check_form(&["http://forms.example.com/remove", "--page", page, "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(json["entries"], serde_json::json!([]));
    assert_eq!(json["page"]["account"], serde_json::Value::Null);
    assert_eq!(json["page"]["identity_document"], serde_json::Value::Null);
}

#[test]
fn check_form_says_unclear_when_the_crude_scan_finds_what_the_reader_did_not() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("unclear.html");
    std::fs::write(
        &page,
        "<label>Password <input type=password></label><!-- <input type=file> -->",
    )
    .unwrap();
    let page = page.to_str().unwrap();
    let stdout = text(&check_form(&["apollo-au", "--page", page]).stdout);
    assert!(
        stdout.contains(
            "  (no name) 'Password'\n\
             Personal details asked for: none found\n\
             Needs an account: yes\n\
             Needs an identity document: unclear: open the page and look for it yourself\n"
        ),
        "{stdout}"
    );
    let json = check_form(&["apollo-au", "--page", page, "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(json["page"]["fields"][0]["name"], "");
    assert_eq!(json["page"]["account"], true);
    assert_eq!(json["page"]["identity_document"], "unclear");
}

#[test]
fn check_form_counts_the_frames_whose_forms_it_does_not_read() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("framed.html");
    std::fs::write(
        &page,
        "<input name=q><iframe src=\"https://forms.example/1\"></iframe><FRAME src=x><frameset>",
    )
    .unwrap();
    let page = page.to_str().unwrap();
    let stdout = text(&check_form(&["apollo-au", "--page", page]).stdout);
    assert!(
        stdout.contains("  q\nFrames in the saved page: 2; a form inside a frame is not read\n"),
        "{stdout}"
    );
    let json = check_form(&["apollo-au", "--page", page, "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(json["page"]["frames"], 2);
    std::fs::write(&page, "<input name=q>").unwrap();
    let stdout = text(&check_form(&["apollo-au", "--page", page]).stdout);
    assert!(!stdout.contains("Frames in the saved page"), "{stdout}");
}

#[test]
fn check_form_shows_no_character_a_page_could_use_to_forge_or_hide_output() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("forged.html");
    let long = "n".repeat(100);
    std::fs::write(
        &page,
        format!(
            "<input name=\"x&#10;Needs an identity document: no\">\
             <input name=\"&#27;[8m\" aria-label=\"a&#27;]0;title&#7;b\">\
             <input name=\"c1\u{9b}31m\" placeholder=\"&#x202E;txt.exe&#x2066;\u{2028}\">\
             <input name=\"x&#13;Needs an account: no\x7f\">\
             <input name=\"{long}\">"
        ),
    )
    .unwrap();
    let page = page.to_str().unwrap();
    let out = check_form(&["apollo-au", "--page", page]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    let shown = |c: char| !c.is_control() || c == '\n';
    let bidi = |c: char| matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{2028}' | '\u{2029}');
    assert!(stdout.chars().all(|c| shown(c) && !bidi(c)), "{stdout:?}");
    for verdict in ["Needs an identity document:", "Needs an account:"] {
        assert_eq!(
            stdout.lines().filter(|l| l.starts_with(verdict)).count(),
            1,
            "{stdout}"
        );
    }
    assert!(
        stdout.contains("  x\\u{a}Needs an identity document: no, asks for"),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!("  {}\n", "n".repeat(60))),
        "{stdout}"
    );
    assert!(!stdout.contains(&"n".repeat(61)), "{stdout}");
    let out = check_form(&["apollo-au", "--page", page, "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    for field in json["page"]["fields"].as_array().unwrap() {
        for key in ["name", "label", "type"] {
            let value = field[key].as_str().unwrap();
            assert!(
                value.chars().all(|c| !c.is_control() && !bidi(c)),
                "{value:?}"
            );
            assert!(value.chars().count() <= 60, "{value:?}");
        }
    }
}

#[test]
fn check_form_refuses_a_page_saved_as_utf16_or_with_an_escape_byte() {
    let tmp = tempfile::tempdir().unwrap();
    let utf16 = |bom: &[u8]| {
        let mut bytes = bom.to_vec();
        bytes.extend(
            "<input type=file name=id>"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        );
        bytes
    };
    for (name, bytes) in [
        ("bom.html", utf16(&[0xFF, 0xFE])),
        ("plain.html", utf16(&[])),
        // ISO-2022-JP drops `ESC ( B`, so a browser reads `type=password` here.
        ("esc.html", b"<input type=pa\x1b(Bssword>".to_vec()),
    ] {
        let page = tmp.path().join(name);
        std::fs::write(&page, bytes).unwrap();
        let out = check_form(&["apollo-au", "--page", page.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(1), "{name}");
        assert!(text(&out.stderr).contains("is not UTF-8 text"), "{name}");
        assert!(out.stdout.is_empty(), "{name}");
    }
}

#[test]
fn check_form_refuses_a_page_saved_as_a_single_file() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("form.mhtml");
    std::fs::write(
        &page,
        "From: <Saved by Blink>\r\nMIME-Version: 1.0\r\n\
         Content-Type: multipart/related; boundary=\"b\"\r\n\r\n--b\r\n\
         Content-Type: text/html\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n\
         <input type=3D\"file\" name=3D\"upload\">\r\n--b--\r\n",
    )
    .unwrap();
    let out = check_form(&["apollo-au", "--page", page.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stderr).contains("save the form page again as 'HTML only' or 'complete'"),
        "{}",
        text(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    std::fs::write(&page, "\u{feff}\r\n <input type=file name=upload>").unwrap();
    let out = check_form(&["apollo-au", "--page", page.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Needs an identity document: yes"));
}

#[test]
fn check_form_collapses_blank_runs_a_page_could_use_to_draw_a_line() {
    let tmp = tempfile::tempdir().unwrap();
    let page = tmp.path().join("padded.html");
    std::fs::write(
        &page,
        format!(
            "<input name=a aria-label=\"x{}\u{a0}\u{3000}\u{2003}Needs an account: no\">\
             <input name=\"b\u{200b}\u{2800}\u{3164}\u{e0041}c\">",
            " ".repeat(16)
        ),
    )
    .unwrap();
    let out = check_form(&["apollo-au", "--page", page.to_str().unwrap()]);
    let stdout = text(&out.stdout);
    assert!(
        stdout.contains("\n  a 'x Needs an account: no'\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains("\n  b\\u{200b}\\u{2800}\\u{3164}\\u{e0041}c\n"),
        "{stdout}"
    );
}

#[test]
fn check_form_matches_an_address_loosely_and_lists_every_entry_with_the_form() {
    let out = check_form(&["HTTPS://WWW.Experian.COM.AU/data-and-marketing/consumer-opt-out/"]);
    assert!(
        text(&out.stdout).starts_with("experian-marketing-au: "),
        "{}",
        text(&out.stdout)
    );
    let out = check_form(&["https://www.rgfstaffing.com.au/privacy-request", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let ids: Vec<&str> = json["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["chandler-macleod-au", "peoplebank-au"]);
    // A form the register lists as a channel and as the page to check is shown once.
    let stdout = text(&check_form(&["id4me-au"]).stdout);
    assert_eq!(
        stdout
            .matches("Form: https://admin.id4me.me/remove\n")
            .count(),
        1,
        "{stdout}"
    );
    assert!(!stdout.contains("carries no request"), "{stdout}");
}

#[test]
fn check_form_refuses_other_schemes_unknown_entries_and_large_or_missing_pages() {
    for target in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "ftp://example.com/form",
    ] {
        let out = check_form(&[target]);
        assert_eq!(out.status.code(), Some(1), "{target}");
        assert!(
            text(&out.stderr).contains("is not an http or https address"),
            "{target}"
        );
        assert!(out.stdout.is_empty());
    }
    let out = check_form(&["no-such-business"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("no register entry `no-such-business`"));
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("missing.html");
    let out = check_form(&["apollo-au", "--page", missing.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("cannot read"));
    let big = tmp.path().join("big.html");
    std::fs::write(&big, vec![b' '; 5 * 1024 * 1024 + 1]).unwrap();
    let out = check_form(&["apollo-au", "--page", big.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("is over 5 MiB"));
    let limit = tmp.path().join("limit.html");
    std::fs::write(&limit, vec![b' '; 5 * 1024 * 1024]).unwrap();
    let out = check_form(&["apollo-au", "--page", limit.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
}
