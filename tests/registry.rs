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
    // It reads no profile and writes nothing, not even a data folder.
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
        "HadesHelm sent nothing and read no profile.",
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
    assert_eq!(json["entry"]["id"], "experian-marketing-au");
    assert_eq!(json["forms"].as_array().unwrap().len(), 1);
    assert_eq!(json["forms"][0]["url"], EXPERIAN_FORM);
    assert_eq!(json["forms"][0]["levers"][0]["lever"], "app7-no-marketing");
    assert_eq!(
        json["forms"][0]["levers"][0]["provision"],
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
    assert_eq!(json["forms"], serde_json::json!([]));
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
        stdout.contains("Fields in the saved page: 0\n  none found: a script may draw the form.")
    );
    assert!(stdout.contains("Personal details asked for: none found\nNeeds an account: no\nNeeds an identity document: no\n"));
    let json = check_form(&["http://forms.example.com/remove", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(json["entry"], serde_json::Value::Null);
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
