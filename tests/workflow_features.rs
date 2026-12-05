// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! End-to-end tests for `--format eml`, `demo`, `audit`, SHA-256 export manifests and
//! OAIC escalation bundles.

mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::{PASSPHRASE, emls, hadeshelm, init, text};

#[path = "workflow_features/audit.rs"]
mod audit;

fn extract_tag(stdout: &str) -> String {
    let start = stdout.find("HH-").expect("tag in output");
    stdout[start..start + 8].to_owned()
}

fn setup_escalated_vault(home: &Path) -> (String, String) {
    init(home);
    let pass = format!("{PASSPHRASE}\n");
    let drafted = hadeshelm(
        home,
        &["draft", "--entry", "cotality-au", "--passphrase-stdin"],
        &pass,
    );
    assert_eq!(drafted.status.code(), Some(0), "{}", text(&drafted.stderr));
    let tag = extract_tag(&text(&drafted.stdout));
    for args in [
        &["sent", tag.as_str(), "--passphrase-stdin"][..],
        &["sent", tag.as_str(), "--passphrase-stdin"][..],
        &[
            "reply",
            tag.as_str(),
            "refused-with-reasons",
            "--reason",
            "other",
            "--note",
            "Refused without lawful basis",
            "--passphrase-stdin",
        ][..],
        &["reply", tag.as_str(), "escalated", "--passphrase-stdin"][..],
    ] {
        let out = hadeshelm(home, args, &pass);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    }
    (tag, pass)
}

#[test]
fn draft_omits_the_excluded_recipient() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let drafts = tmp.path().join("drafts");
    init(&home);
    let pass = format!("{PASSPHRASE}\n");
    let args = [
        "draft",
        "--entry",
        "cotality-au",
        "--entry",
        "acceleon-au",
        "--exclude-entry",
        "acceleon-au",
        "--format",
        "eml",
        "--out",
        drafts.to_str().unwrap(),
        "--passphrase-stdin",
    ];
    let out = hadeshelm(&home, &args, &pass);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let files = emls(&drafts);
    assert_eq!(files.len(), 1);
    let letter = fs::read_to_string(&files[0]).unwrap().to_lowercase();
    assert!(
        letter
            .lines()
            .any(|line| line == "to: au-privacy@cotality.com")
    );
    assert!(!letter.contains("acceleon"));
    let listed = hadeshelm(&home, &["status", "--json", "--passphrase-stdin"], &pass);
    assert!(listed.status.success(), "{}", text(&listed.stderr));
    let status: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let requests = status["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 3);
    assert!(
        requests
            .iter()
            .all(|r| r["entry"] == "cotality-au" && r["status"] == "drafted")
    );
}

#[test]
fn draft_format_eml_file_and_raw_copy_match_byte_for_byte() {
    let tmp = tempfile::tempdir().unwrap();
    let (home, eml_dir) = (tmp.path().join("home"), tmp.path().join("eml"));
    init(&home);
    let pass = format!("{PASSPHRASE}\n");

    let out = hadeshelm(
        &home,
        &[
            "draft",
            "--entry",
            "cotality-au",
            "--format",
            "eml",
            "--out",
            eml_dir.to_str().unwrap(),
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let files = emls(&eml_dir);
    assert_eq!(files.len(), 1);
    let file_eml = fs::read_to_string(&files[0]).unwrap();
    assert!(file_eml.contains("X-Unsent: 1\r\n") && file_eml.contains("MIME-Version: 1.0\r\n"));

    let copy_eml = hadeshelm(
        &home,
        &[
            "draft",
            "--entry",
            "cotality-au",
            "--format",
            "eml",
            "--copy",
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(
        copy_eml.status.code(),
        Some(0),
        "{}",
        text(&copy_eml.stderr)
    );
    assert_eq!(text(&copy_eml.stdout), file_eml);
    assert!(text(&copy_eml.stderr).contains("After you send a letter"));
}

#[test]
fn draft_raw_eml_copy_refuses_multi_message_and_routes_overseas_to_stderr() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    init(&home);
    let pass = format!("{PASSPHRASE}\n");
    let before = fs::read(home.join("state.age")).unwrap();

    let multi = hadeshelm(
        &home,
        &[
            "draft",
            "--entry",
            "experian-marketing-au",
            "--format",
            "eml",
            "--copy",
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(multi.status.code(), Some(1));
    assert!(text(&multi.stderr).contains("one raw .eml message at a time"));
    assert_eq!(fs::read(home.join("state.age")).unwrap(), before);

    let overseas = hadeshelm(
        &home,
        &[
            "draft",
            "--entry",
            "infotracer-au",
            "--format",
            "eml",
            "--copy",
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(overseas.status.code(), Some(0));
    assert!(overseas.stdout.is_empty());
    assert!(text(&overseas.stderr).contains("manual  infotracer-au"));
}

#[test]
fn draft_raw_eml_copy_routes_access_warning_to_stderr() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    init(&home);
    let pass = format!("{PASSPHRASE}\n");
    let access = hadeshelm(
        &home,
        &[
            "draft",
            "--entry",
            "cotality-au",
            "--lever",
            "app12",
            "--format",
            "eml",
            "--copy",
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(access.status.code(), Some(0), "{}", text(&access.stderr));
    assert!(text(&access.stdout).starts_with("To: "));
    assert!(text(&access.stderr).contains("warning: access requests return personal information"));
}

#[test]
fn draft_format_text_writes_plain_text_for_email_entries() {
    let tmp = tempfile::tempdir().unwrap();
    let (home, text_dir) = (tmp.path().join("home"), tmp.path().join("txt"));
    init(&home);
    let pass = format!("{PASSPHRASE}\n");

    let txt_out = hadeshelm(
        &home,
        &[
            "draft",
            "--entry",
            "hays-au",
            "--format",
            "text",
            "--out",
            text_dir.to_str().unwrap(),
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(txt_out.status.code(), Some(0), "{}", text(&txt_out.stderr));
    let txt_files: Vec<_> = fs::read_dir(&text_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("txt"))
        .collect();
    assert_eq!(txt_files.len(), 1);
    assert!(emls(&text_dir).is_empty());
}

#[test]
fn demo_renders_text_and_html_without_touching_the_vault() {
    let tmp = tempfile::tempdir().unwrap();
    let unused_home = tmp.path().join("untouched-home");

    let text_run = hadeshelm(&unused_home, &["demo"], "");
    assert_eq!(
        text_run.status.code(),
        Some(0),
        "{}",
        text(&text_run.stderr)
    );
    let stdout = text(&text_run.stdout);
    assert!(stdout.contains("example.com fixtures only") && stdout.contains("HH-DM001"));
    assert!(stdout.contains("X-Unsent: 1") && stdout.contains("OAIC Audit Chain"));
    assert!(
        !unused_home.exists(),
        "demo must never create HADESHELM_HOME"
    );

    let html_stdout = hadeshelm(&unused_home, &["demo", "--format", "html"], "");
    assert_eq!(html_stdout.status.code(), Some(0));
    assert!(text(&html_stdout.stdout).starts_with("<!DOCTYPE html>"));

    let html_file = tmp.path().join("preview.html");
    let write_run = hadeshelm(
        &unused_home,
        &["demo", "--html", html_file.to_str().unwrap()],
        "",
    );
    assert_eq!(
        write_run.status.code(),
        Some(0),
        "{}",
        text(&write_run.stderr)
    );
    assert!(
        fs::read_to_string(&html_file)
            .unwrap()
            .contains("HadesHelm Dry-Run Demo")
    );
    assert!(!unused_home.exists());

    let second = hadeshelm(
        &unused_home,
        &["demo", "--html", html_file.to_str().unwrap()],
        "",
    );
    assert_eq!(second.status.code(), Some(1));
    assert!(text(&second.stderr).contains("already exists"));
}

#[test]
fn escalation_bundle_verifies_and_detects_tampering() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let (tag, pass) = setup_escalated_vault(&home);
    let bundle_dir = tmp.path().join("oaic-pack");
    let out = hadeshelm(
        &home,
        &[
            "export",
            "--escalation",
            &tag,
            "--out",
            bundle_dir.to_str().unwrap(),
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("is plaintext"),
        "expected plaintext warning on stderr: {}",
        text(&out.stderr)
    );
    let manifest = bundle_dir.join("manifest.sha256");

    let ok = hadeshelm(
        &home,
        &["audit", "--manifest", manifest.to_str().unwrap()],
        "",
    );
    assert_eq!(ok.status.code(), Some(0), "{}", text(&ok.stderr));
    assert!(text(&ok.stdout).contains("2 file(s) verified"));

    let ok_json = hadeshelm(
        &home,
        &["audit", "--manifest", manifest.to_str().unwrap(), "--json"],
        "",
    );
    assert_eq!(ok_json.status.code(), Some(0));

    fs::write(bundle_dir.join("summary.txt"), "altered summary").unwrap();
    let tampered = hadeshelm(
        &home,
        &["audit", "--manifest", manifest.to_str().unwrap()],
        "",
    );
    assert_eq!(tampered.status.code(), Some(1));
    assert!(text(&tampered.stderr).contains("SHA-256 mismatch"));
}

#[test]
fn forget_cleans_default_escalation_bundle_and_keeps_unrelated_files() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let (tag, pass) = setup_escalated_vault(&home);
    let out = hadeshelm(
        &home,
        &["export", "--escalation", &tag, "--passphrase-stdin"],
        &pass,
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));

    let bundle_dir = fs::read_dir(&home)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("hadeshelm-escalation-")
        })
        .expect("default escalation bundle");
    fs::write(bundle_dir.join("extra-note.txt"), "user note").unwrap();

    let forgot = hadeshelm(&home, &["forget", "--passphrase-stdin", "--yes"], &pass);
    assert_eq!(forgot.status.code(), Some(0), "{}", text(&forgot.stderr));
    let forgot_out = text(&forgot.stdout);
    assert!(forgot_out.contains("the escalation bundle in"));
    assert!(forgot_out.contains("Deleted 3 escalation bundle files"));
    assert!(forgot_out.contains("kept    extra-note.txt"));
    assert!(bundle_dir.join("extra-note.txt").is_file());
    assert!(!bundle_dir.join("record.toml").exists());

    // A default escalation bundle dated on the 20th with a HH-20... tag is also forgotten cleanly.
    let day20 = home.join("hadeshelm-escalation-HH-20ABC-2026-11-20");
    fs::create_dir(&day20).unwrap();
    fs::write(
        day20.join("manifest.sha256"),
        "# HadesHelm SHA-256 manifest of 2026-11-20\n",
    )
    .unwrap();
    fs::write(day20.join("summary.txt"), "s").unwrap();
    fs::write(day20.join("record.toml"), "r").unwrap();
    let forgot20 = hadeshelm(&home, &["forget", "--no-passphrase", "--yes"], "");
    assert_eq!(
        forgot20.status.code(),
        Some(0),
        "{}",
        text(&forgot20.stderr)
    );
    assert!(!day20.exists());
}

#[test]
fn shell_completions_include_new_subcommands_and_flags() {
    for shell in ["bash", "elvish", "fish", "powershell", "zsh"] {
        let out = Command::new(env!("CARGO_BIN_EXE_hadeshelm"))
            .args(["completions", shell])
            .output()
            .expect("run hadeshelm completions");
        assert_eq!(out.status.code(), Some(0), "{shell}: {}", text(&out.stderr));
        let script = text(&out.stdout);
        for sub in ["demo", "audit"] {
            assert!(script.contains(sub), "{shell} completion missing {sub:?}");
        }
        let prefix = if shell == "fish" { "-l " } else { "--" };
        for flag in ["format", "escalation", "html", "manifest"] {
            let needle = format!("{prefix}{flag}");
            assert!(
                script.contains(&needle),
                "{shell} completion missing {needle:?}"
            );
        }
    }
}

#[test]
fn escalation_export_warns_plaintext_and_notices_for_unsent_or_unescalated_tags() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    init(&home);
    let pass = format!("{PASSPHRASE}\n");
    let drafted = hadeshelm(
        &home,
        &["draft", "--entry", "cotality-au", "--passphrase-stdin"],
        &pass,
    );
    assert_eq!(drafted.status.code(), Some(0), "{}", text(&drafted.stderr));
    let tag = extract_tag(&text(&drafted.stdout));
    let export_to = |dir: &Path| {
        let args = [
            "export",
            "--escalation",
            &tag,
            "--out",
            dir.to_str().unwrap(),
            "--passphrase-stdin",
        ];
        let out = hadeshelm(&home, &args, &pass);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        text(&out.stderr)
    };

    let unsent_dir = tmp.path().join("unsent-pack");
    let stderr = export_to(&unsent_dir);
    for needle in [
        "is plaintext",
        "not recorded as sent",
        "Privacy Act s 40(1A)",
    ] {
        assert!(stderr.contains(needle), "missing {needle:?} in:\n{stderr}");
    }
    let summary = fs::read_to_string(unsent_dir.join("summary.txt")).unwrap();
    assert!(summary.contains("Notices:") && summary.contains("Privacy Act s 40(1A)"));
    assert!(
        fs::read_to_string(unsent_dir.join("record.toml"))
            .unwrap()
            .contains("notices = [")
    );

    let sent = hadeshelm(&home, &["sent", &tag, "--passphrase-stdin"], &pass);
    assert_eq!(sent.status.code(), Some(0), "{}", text(&sent.stderr));
    let stderr2 = export_to(&tmp.path().join("sent-pack"));
    assert!(stderr2.contains("is plaintext") && stderr2.contains("Privacy Act s 40(1A)"));
    assert!(!stderr2.contains("not recorded as sent"));
}

#[test]
fn reply_audit_logs_only_applied_levers_on_partial_dedup() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    init(&home);
    let pass = format!("{PASSPHRASE}\n");
    let drafted = hadeshelm(
        &home,
        &["draft", "--entry", "cotality-au", "--passphrase-stdin"],
        &pass,
    );
    assert_eq!(drafted.status.code(), Some(0), "{}", text(&drafted.stderr));
    let tag = extract_tag(&text(&drafted.stdout));
    for args in [
        &["sent", tag.as_str(), "--passphrase-stdin"][..],
        &[
            "reply",
            tag.as_str(),
            "acknowledged",
            "--lever",
            "app7-source",
            "--passphrase-stdin",
        ][..],
        &["reply", tag.as_str(), "acknowledged", "--passphrase-stdin"][..],
    ] {
        let out = hadeshelm(&home, args, &pass);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    }

    let audit = hadeshelm(
        &home,
        &["audit", "--list", "--json", "--passphrase-stdin"],
        &pass,
    );
    assert_eq!(audit.status.code(), Some(0), "{}", text(&audit.stderr));
    let parsed: serde_json::Value = serde_json::from_slice(&audit.stdout).unwrap();
    let entries = parsed["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 3);
    assert!(
        entries[1]["detail"]
            .as_str()
            .unwrap()
            .contains("levers=app7-source")
    );
    let second_reply = entries[2]["detail"].as_str().unwrap();
    assert!(
        second_reply.contains("levers=app7-no-marketing,app7-no-facilitation"),
        "expected only newly modified levers, got {second_reply}"
    );
    assert!(
        !second_reply.contains("app7-source"),
        "deduplicated lever should not appear in audit detail: {second_reply}"
    );
}
