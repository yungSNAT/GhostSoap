// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

use std::process::{Command, Output};

fn hadeshelm(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
        .args(args)
        .output()
        .expect("run hadeshelm")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn help_prints_usage() {
    let out = hadeshelm(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Usage: hadeshelm"));
    assert!(stdout.contains("Copyright 2026 Ryan Duguid. No warranty."));
    assert!(stdout.contains("AGPL-3.0-or-later with additional terms (see NOTICE)."));
    assert!(stdout.contains("https://github.com/yungSNAT/HadesHelm/blob/main/LICENSE"));
    assert!(out.stderr.is_empty());
}

#[test]
fn version_prints_name_and_version() {
    let out = hadeshelm(&["--version"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        text(&out.stdout).trim(),
        format!("hadeshelm {}", env!("CARGO_PKG_VERSION"))
    );
}

// The release workflow names the release from VERSION and refuses one that
// Cargo.toml does not match.
#[test]
fn version_file_matches_the_package_version() {
    let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/VERSION"))
        .expect("read VERSION");
    assert_eq!(file.trim_end(), env!("CARGO_PKG_VERSION"));
}

// The release gates refuse a tag unless RELEASE_NOTES.md opens with its version.
#[test]
fn release_notes_open_with_the_package_version() {
    let notes = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/RELEASE_NOTES.md"))
        .expect("read RELEASE_NOTES.md");
    assert_eq!(
        notes.lines().next(),
        Some(format!("# v{}", env!("CARGO_PKG_VERSION")).as_str())
    );
}

#[test]
fn no_arguments_prints_help() {
    let out = hadeshelm(&[]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).contains("Usage: hadeshelm"));
}

#[test]
fn unknown_flag_is_a_usage_error() {
    let out = hadeshelm(&["--no-such-flag"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(text(&out.stderr).contains("unexpected argument '--no-such-flag'"));
}

fn json_of(args: &[&str]) -> serde_json::Value {
    let out = hadeshelm(args);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("stdout is one JSON document")
}

/// `hadeshelm check` on a file holding `bytes`.
fn check_bytes(bytes: &[u8]) -> Output {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("draft.txt");
    std::fs::write(&path, bytes).unwrap();
    hadeshelm(&["check", path.to_str().unwrap()])
}

/// Every run, flagged, refused or failed, says what the check cannot show.
fn assert_check_limits(output: &str) {
    assert!(output.contains("no flag does not mean the"), "{output}");
    assert!(output.contains("legally sound"), "{output}");
    assert!(output.contains("not legal advice"), "{output}");
}

#[test]
fn check_warns_of_a_claimed_right_to_erasure_without_blocking() {
    let out = check_bytes(b"Dear Privacy Officer\n\nI exercise my right to erasure.\n");
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("line 3: 'right ... erasure': "), "{stdout}");
    assert!(stdout.contains("is a draft, not law"), "{stdout}");
    assert!(stdout.contains("Claims to recheck: 1."), "{stdout}");
    assert_check_limits(&stdout);
}

#[test]
fn check_of_a_plain_request_flags_nothing_and_calls_it_nothing() {
    let out = check_bytes(b"Please stop sending me direct marketing.\n");
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Claims to recheck: 0."), "{stdout}");
    assert_check_limits(&stdout);
}

#[test]
fn check_accepts_plain_text_with_an_unclosed_angle_bracket() {
    let out = check_bytes(b"Please stop sending me direct marketing. Use amount < 10");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Claims to recheck: 0."));
}

#[test]
fn init_reports_end_of_input_without_creating_a_profile() {
    let tmp = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
        .args(["init", "--passphrase-stdin"])
        .env("HADESHELM_HOME", tmp.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stderr));
    assert!(text(&out.stderr).contains("input ended"));
    assert!(!tmp.path().join("state.age").exists());
}

#[test]
fn clean_resolves_the_platform_data_folder_and_reports_missing_settings() {
    let tmp = tempfile::tempdir().unwrap();
    let expected = if cfg!(windows) {
        tmp.path().join("HadesHelm")
    } else if cfg!(target_os = "macos") {
        tmp.path().join("Library/Application Support/HadesHelm")
    } else {
        tmp.path().join("hadeshelm")
    }
    .join("drafts");
    let mut command = Command::new(env!("CARGO_BIN_EXE_hadeshelm"));
    command
        .args(["clean"])
        .env_remove("HADESHELM_HOME")
        .env_remove("GHOSTSOAP_HOME");
    let out = command
        .env("LOCALAPPDATA", tmp.path())
        .env("HOME", tmp.path())
        .env("XDG_DATA_HOME", tmp.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains(&format!("Deleted 0 drafts from {}.", expected.display())));
    let out = command
        .env_remove("LOCALAPPDATA")
        .env_remove("HOME")
        .env_remove("XDG_DATA_HOME")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("cannot find a data directory; set HADESHELM_HOME"));
    assert!(std::fs::read_dir(tmp.path()).unwrap().next().is_none());
}

#[test]
fn check_repeats_nothing_personal_from_the_file() {
    let out = check_bytes(b"Example Test Person demands this under the GDPR\n");
    let stdout = text(&out.stdout);
    assert!(stdout.contains("'gdpr'"), "{stdout}");
    assert!(!stdout.contains("Example Test Person"), "{stdout}");
}

#[test]
fn check_says_it_passes_the_tables_wording_whoever_the_letter_goes_to() {
    let out = check_bytes(
        b"Telco: reply within the period of 30 days that starts on the day the request is made.\n",
    );
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("Claims to recheck: 0."), "{stdout}");
    assert!(stdout.contains("the law table's own wording"), "{stdout}");
    assert!(
        stdout.contains("does not apply to the business"),
        "{stdout}"
    );
    assert!(!stdout.contains("fixed time periods"), "{stdout}");
}

#[test]
fn check_refuses_text_it_cannot_match_and_reports_no_count() {
    let refused: [(&[u8], &str); 7] = [
        (b"", "no words"),
        (b"\n \n", "no words"),
        (
            b"Content-Transfer-Encoding: base64\n\nSSBleGVyY2lzZQ==\n",
            "encoded",
        ),
        (b"<html><body><p>Dear Sir</p></body></html>\n", "HTML"),
        (b"<p>I claim my right to erasure</p>\n", "HTML"),
        (b"My right to &#101rasure\n", "HTML"),
        (b"My right to &#x65rasure\n", "HTML"),
    ];
    for (bytes, why) in refused {
        let out = check_bytes(bytes);
        assert_eq!(out.status.code(), Some(1), "{bytes:?}");
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with("error: cannot check"), "{stderr}");
        assert!(stderr.contains(why), "{stderr}");
        assert_check_limits(&stderr);
        assert!(!stderr.contains("Claims to recheck"), "{stderr}");
        assert!(
            !text(&out.stdout).contains("Claims to recheck"),
            "{bytes:?}"
        );
    }
}

#[test]
fn check_help_states_the_exit_status() {
    let out = hadeshelm(&["check", "--help"]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    assert!(
        stdout.contains("Exits 0 whether or not it flags"),
        "{stdout}"
    );
    assert!(stdout.contains("Exits 1"), "{stdout}");
    assert!(stdout.contains("Exits 2"), "{stdout}");
}

#[test]
fn check_reports_a_file_it_cannot_read() {
    for out in [
        hadeshelm(&["check", "no-such-file.txt"]),
        check_bytes(&[0xff, 0xfe, 0x00]),
    ] {
        assert_eq!(out.status.code(), Some(1));
        let stderr = text(&out.stderr);
        assert!(stderr.starts_with("error: cannot read"), "{stderr}");
        assert_check_limits(&stderr);
        assert!(!stderr.contains("Claims to recheck"), "{stderr}");
        assert!(!text(&out.stdout).contains("Claims to recheck"));
    }
}

#[test]
fn plan_json_lists_steps_with_their_levers() {
    let plan = json_of(&["plan", "--pack", "start-here", "--json"]);
    let steps = plan["steps"].as_array().expect("steps");
    assert!(!steps.is_empty());
    let letter = steps
        .iter()
        .find(|s| s["action"] == "letter")
        .expect("a letter step");
    assert!(letter["entry"].is_string());
    assert!(letter["address"].is_string());
    assert!(!letter["levers"].as_array().expect("levers").is_empty());
    assert!(
        !letter["details_used"]
            .as_array()
            .expect("details")
            .is_empty()
    );
}

#[test]
fn excluding_pack_members_keeps_the_remaining_steps_in_order() {
    let full = json_of(&["plan", "--pack", "start-here", "--json"]);
    let omitted = ["cotality-au", "thryv-au"];
    let expected: Vec<_> = full["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|step| !omitted.contains(&step["entry"].as_str().unwrap()))
        .collect();
    assert!(expected.len() < full["steps"].as_array().unwrap().len());
    let filtered = json_of(&[
        "plan",
        "--pack",
        "start-here",
        "--entry",
        "cotality-au",
        "--exclude-entry",
        omitted[0],
        "--exclude-entry",
        omitted[1],
        "--json",
    ]);
    assert_eq!(filtered["steps"], serde_json::json!(expected));
    let text_out = hadeshelm(&[
        "plan",
        "--pack",
        "start-here",
        "--exclude-entry",
        "cotality-au",
    ]);
    assert!(text_out.status.success());
    assert!(!text(&text_out.stdout).contains("cotality-au"));
}

#[test]
fn invalid_exclusions_stop_plans_and_drafts_before_writing() {
    let tmp = tempfile::tempdir().unwrap();
    for (excluded, error) in [
        ("misspelt-au", "not in the selection"),
        ("cotality-au", "no entries remain"),
    ] {
        for command in ["plan", "draft"] {
            let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
                .env("HADESHELM_HOME", tmp.path().join("unused"))
                .args([
                    command,
                    "--entry",
                    "cotality-au",
                    "--exclude-entry",
                    excluded,
                ])
                .output()
                .unwrap();
            assert!(!out.status.success());
            assert!(text(&out.stderr).contains(error), "{}", text(&out.stderr));
            assert!(out.stdout.is_empty());
        }
    }
    assert!(!tmp.path().join("unused").exists());
    let guarded = hadeshelm(&[
        "plan",
        "--pack",
        "credit",
        "--exclude-entry",
        "equifax-au",
        "--lever",
        "s20r-access",
    ]);
    assert!(!guarded.status.success());
    assert!(text(&guarded.stderr).contains("one entity at a time"));
}

#[test]
fn plan_json_never_echoes_detail_text() {
    let out = hadeshelm(&[
        "plan",
        "--entry",
        "equifax-au",
        "--lever",
        "s20t-correction",
        "--detail",
        "PRIVATE-WORDS",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(!text(&out.stdout).contains("PRIVATE-WORDS"));
}

#[test]
fn plan_json_carries_the_access_warning() {
    let plan = json_of(&[
        "plan",
        "--entry",
        "equifax-au",
        "--lever",
        "s20r-access",
        "--json",
    ]);
    assert!(
        plan["warnings"][0]
            .as_str()
            .expect("warning")
            .contains("yourself")
    );
}

#[test]
fn plan_json_error_stays_off_stdout() {
    let out = hadeshelm(&["plan", "--entry", "no-such-entry", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(text(&out.stderr).starts_with("error: "));
}

#[test]
fn plan_text_names_the_channel_and_prints_the_access_warning() {
    let args = ["plan", "--entry", "equifax-au", "--lever", "s20r-access"];
    let mut json_args = args.to_vec();
    json_args.push("--json");
    let plan = json_of(&json_args);
    let step = &plan["steps"][0];
    let out = hadeshelm(&args);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(stdout.contains(&format!(
        "letter  equifax-au  by {} to {}",
        step["channel"].as_str().unwrap(),
        step["address"].as_str().unwrap()
    )));
    assert!(stdout.contains("s20r-access"));
    assert!(stdout.contains("details used:"));
    assert!(stdout.contains(plan["warnings"][0].as_str().unwrap()));
}

#[test]
fn plan_and_draft_both_explain_when_no_lever_applies() {
    let args = ["--entry", "quantium-au"];
    let plan = json_of(&["plan", args[0], args[1], "--json"]);
    let step = &plan["steps"][0];
    assert_eq!(step["action"], "skip");
    let reason = step["reason"].as_str().unwrap();
    assert!(reason.contains("none of the chosen levers applies"));
    let tmp = tempfile::tempdir().unwrap();
    for subcommand in ["plan", "draft"] {
        let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
            .arg(subcommand)
            .args(args)
            .env("HADESHELM_HOME", tmp.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        assert!(text(&out.stdout).contains(&format!("skip    quantium-au: {reason}")));
    }
    assert!(std::fs::read_dir(tmp.path()).unwrap().next().is_none());
}

#[test]
fn draft_shows_an_overseas_manual_step_without_a_profile() {
    let tmp = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
        .args(["draft", "--entry", "infotracer-au", "--copy"])
        .env("HADESHELM_HOME", tmp.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("infotracer-au"));
    assert!(stdout.contains("has not established"));
    assert!(stdout.contains("it drafts no letter"));
    assert!(std::fs::read_dir(tmp.path()).unwrap().next().is_none());
}

#[test]
fn law_json_covers_every_lever_with_the_notice() {
    let law = json_of(&["law", "--json"]);
    let levers = law["levers"].as_array().expect("levers");
    assert!(!levers.is_empty());
    assert!(
        levers
            .iter()
            .all(|l| l["basis"].is_string() && l["deadline"].is_string())
    );
    assert!(
        law["notice"]
            .as_str()
            .expect("notice")
            .contains("not legal advice")
    );
    assert_eq!(law["status"]["read"], "5 November 2026");
    let lines = law["status"]["lines"].as_array().expect("status lines");
    for needle in [
        "not law",
        "From 1 January 2027: the Interactive Gambling Amendment",
    ] {
        assert!(
            lines
                .iter()
                .any(|l| l.as_str().is_some_and(|l| l.contains(needle))),
            "missing {needle:?}"
        );
    }
}

#[test]
fn law_replies_json_covers_every_reply_and_reason_with_the_notice() {
    let guide = json_of(&["law", "--replies", "--json"]);
    let replies = guide["replies"].as_array().expect("replies");
    assert_eq!(replies.len(), 22);
    for (name, kind, basis_needle) in [
        (
            "id-requested",
            "status",
            Some("an APP entity must be satisfied"),
        ),
        ("charge-quoted", "status", Some("s 20R(6)")),
        ("suppressed", "status", Some("Suppression is not erasure")),
        ("refused-with-reasons", "status", Some("APP 12.2 or 12.3")),
        ("escalated", "status", Some("may decline")),
        ("small-business", "reason", Some("s 6D(4)(a)")),
        ("not-direct-marketing", "reason", Some("Part 7B Division 5")),
        ("outside-jurisdiction", "reason", Some("s 5B(1A)")),
        (
            "other",
            "reason",
            Some("OAIC APP guidelines, paragraphs 12.18"),
        ),
        ("bounced", "status", None),
    ] {
        let row = replies
            .iter()
            .find(|r| r["name"] == name && r["kind"] == kind)
            .expect("reply row");
        assert!(row["meaning"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(row["next"].as_str().is_some_and(|s| !s.is_empty()));
        match basis_needle {
            Some(needle) => assert!(
                row["basis"].as_str().is_some_and(|b| b.contains(needle)),
                "{name}: {row}"
            ),
            None => assert!(row["basis"].is_null(), "{name}: {row}"),
        }
    }
    assert!(
        guide["notice"]
            .as_str()
            .expect("notice")
            .contains("not legal advice")
    );
}

#[test]
fn law_replies_json_lists_current_statutory_sources() {
    let guide = json_of(&["law", "--replies", "--json"]);
    let sources = guide["sources"].as_array().expect("sources");
    assert_eq!(sources.len(), 7);
    for needle in ["C2021C00356", "C2024C00646"] {
        assert!(
            sources
                .iter()
                .any(|s| s.as_str().is_some_and(|s| s.contains(needle))),
            "missing source {needle:?}"
        );
    }
}

#[test]
fn plan_json_keeps_the_overseas_caveat_of_the_text_output() {
    let plan = json_of(&["plan", "--entry", "infotracer-au", "--json"]);
    let note = plan["steps"][0]["note"].as_str().expect("note");
    assert!(note.contains("has not established"));
    assert!(note.contains("(Privacy Act section 5B(1A) and (3))"));
    let out = hadeshelm(&["plan", "--entry", "infotracer-au"]);
    assert!(text(&out.stdout).contains(note));
}

#[test]
fn an_overseas_entry_with_only_an_email_is_told_to_email_it() {
    let out = hadeshelm(&["plan", "--entry", "infotracer-au"]);
    assert!(
        text(&out.stdout).contains("then email its own opt-out address privacy@infotracer.com"),
        "{}",
        text(&out.stdout)
    );
    let plan = json_of(&["plan", "--entry", "infotracer-au", "--json"]);
    assert_eq!(plan["steps"][0]["forms"], serde_json::json!([]));
    assert_eq!(
        plan["steps"][0]["emails"],
        serde_json::json!(["privacy@infotracer.com"])
    );
}

#[test]
fn registry_list_json_names_every_pack_entry() {
    let list = json_of(&["registry", "list", "--json"]);
    let ids: Vec<&str> = list["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|e| e["id"].as_str().expect("id"))
        .collect();
    let packs = list["packs"].as_array().expect("packs");
    assert!(packs.iter().any(|p| p["id"] == "start-here"));
    for pack in packs {
        for entry in pack["entries"].as_array().expect("pack entries") {
            assert!(ids.contains(&entry.as_str().expect("entry id")));
        }
    }
    assert!(list["entries"][0]["kinds"][0].is_string());
}

#[test]
fn registry_list_kind_keeps_only_entries_of_that_kind() {
    let all = json_of(&["registry", "list", "--json"]);
    let want: Vec<&str> = all["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| {
            e["kinds"]
                .as_array()
                .unwrap()
                .contains(&"people-search".into())
        })
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert!(!want.is_empty() && want.len() < all["entries"].as_array().unwrap().len());
    let some = json_of(&["registry", "list", "--kind", "people-search", "--json"]);
    let got: Vec<&str> = some["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(got, want);
    assert!(some["packs"].as_array().unwrap().is_empty());
    let out = hadeshelm(&["registry", "list", "--kind", "people-search"]);
    let stdout = text(&out.stdout);
    assert!(!stdout.contains("pack    "));
    assert_eq!(stdout.lines().count(), want.len());
}

#[test]
fn registry_query_finds_names_and_ids_in_text_and_json() {
    for (query, want) in [
        ("  cXiOm  ", "acxiom-au"),
        ("xiom-au", "acxiom-au"),
        ("Cordell", "cotality-au"),
        ("Information Services and Solutions", "equifax-au"),
    ] {
        let rows = json_of(&["registry", "list", "--query", query, "--json"]);
        let entries = rows["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["id"], want);
        assert_eq!(rows["packs"], serde_json::json!([]));
        let text_out = hadeshelm(&["registry", "list", "--query", query]);
        assert!(text_out.status.success());
        let stdout = text(&text_out.stdout);
        assert_eq!(stdout.lines().count(), 1);
        assert!(stdout.contains(want));
    }
}

#[test]
fn registry_query_composes_with_kind_and_handles_empty_results() {
    let args = [
        "registry",
        "list",
        "--query",
        "acxiom",
        "--kind",
        "people-search",
    ];
    let out = hadeshelm(&args);
    assert!(out.status.success());
    assert!(out.stdout.is_empty());
    assert!(text(&out.stderr).contains("No matching entries."));
    assert_eq!(
        json_of(&[&args[..], &["--json"]].concat()),
        serde_json::json!({"entries": [], "packs": []})
    );
    assert_eq!(
        json_of(&["registry", "list", "--query", "  ", "--json"]),
        json_of(&["registry", "list", "--json"])
    );
}

#[test]
fn registry_list_kind_rejects_an_unknown_kind_and_names_the_valid_ones() {
    let out = hadeshelm(&["registry", "list", "--kind", "bank"]);
    assert_ne!(out.status.code(), Some(0));
    let err = text(&out.stderr);
    assert!(
        err.contains("people-search") && err.contains("online-service"),
        "{err}"
    );
}

#[test]
fn registry_list_text_prints_pack_counts_and_entry_names() {
    let list = json_of(&["registry", "list", "--json"]);
    let out = hadeshelm(&["registry", "list"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let stdout = text(&out.stdout);
    for pack in list["packs"].as_array().unwrap() {
        assert!(stdout.contains(&format!(
            "pack    {}: {} ({} entries)",
            pack["id"].as_str().unwrap(),
            pack["description"].as_str().unwrap(),
            pack["entries"].as_array().unwrap().len(),
        )));
    }
    for entry in list["entries"].as_array().unwrap() {
        assert!(stdout.contains(&format!(
            "entry   {}: {}",
            entry["id"].as_str().unwrap(),
            entry["name"].as_str().unwrap(),
        )));
    }
}

#[test]
fn plan_json_tells_people_search_and_other_overseas_entries_apart() {
    let list = json_of(&["registry", "list", "--json"]);
    let overseas = list["entries"].as_array().expect("entries").iter();
    let other = overseas
        .filter(|e| e["overseas"] == true)
        .find(|e| {
            !e["kinds"]
                .as_array()
                .expect("kinds")
                .contains(&"people-search".into())
        })
        .expect("an overseas entry that is not a people-search site");
    let id = other["id"].as_str().expect("id");
    let plan = json_of(&["plan", "--entry", id, "--json"]);
    assert_eq!(plan["steps"][0]["page_step"], "See");
    let plan = json_of(&["plan", "--entry", "infotracer-au", "--json"]);
    assert_eq!(plan["steps"][0]["page_step"], "Search for yourself at");
}

#[test]
fn a_reader_that_stops_early_is_not_an_error() {
    // As `hadeshelm law | head -1` leaves it: the reading end is closed before the output.
    let (reader, writer) = std::io::pipe().expect("make a pipe");
    drop(reader);
    for args in [
        &["law"][..],
        &["law", "--replies"][..],
        &["plan", "--pack", "start-here"],
        &["completions", "bash"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
            .args(args)
            .stdout(writer.try_clone().expect("share the pipe"))
            .output()
            .expect("run hadeshelm");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?}: {}",
            text(&out.stderr)
        );
        assert!(out.stderr.is_empty(), "{args:?}: {}", text(&out.stderr));
    }
}

#[test]
fn completions_print_a_script_for_each_supported_shell() {
    for shell in ["bash", "elvish", "fish", "powershell", "zsh"] {
        let out = hadeshelm(&["completions", shell]);
        assert_eq!(out.status.code(), Some(0), "{shell}: {}", text(&out.stderr));
        assert!(out.stderr.is_empty(), "{shell}: {}", text(&out.stderr));
        let stdout = text(&out.stdout);
        assert!(stdout.contains("hadeshelm"), "{shell}: {stdout}");
        assert!(stdout.contains("completions"), "{shell}: {stdout}");
    }
}

#[test]
fn completions_rejects_an_unknown_shell() {
    let out = hadeshelm(&["completions", "tcsh"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let stderr = text(&out.stderr);
    assert!(stderr.contains("tcsh"), "{stderr}");
    assert!(stderr.contains("possible values"), "{stderr}");
}
