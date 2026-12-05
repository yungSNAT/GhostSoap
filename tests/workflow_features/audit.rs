// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! `audit` end to end: the vault, plaintext exports and their manifests.

use super::*;

#[test]
fn audit_verifies_encrypted_vault_empty_and_populated_states() {
    let tmp = tempfile::tempdir().unwrap();
    let empty_home = tmp.path().join("empty");
    init(&empty_home);
    let pass = format!("{PASSPHRASE}\n");
    let empty_audit = hadeshelm(&empty_home, &["audit", "--passphrase-stdin"], &pass);
    assert_eq!(
        empty_audit.status.code(),
        Some(0),
        "{}",
        text(&empty_audit.stderr)
    );
    assert!(text(&empty_audit.stdout).contains("Audit chain: empty (0 recorded events"));

    let home = tmp.path().join("home");
    let (_tag, pass) = setup_escalated_vault(&home);
    let audit_list = hadeshelm(&home, &["audit", "--list", "--passphrase-stdin"], &pass);
    assert_eq!(
        audit_list.status.code(),
        Some(0),
        "{}",
        text(&audit_list.stderr)
    );
    let list_out = text(&audit_list.stdout);
    assert!(list_out.contains("Audit chain OK: 3 events (1 escalations)"));
    assert!(list_out.contains("escalation"));

    let audit_json = hadeshelm(
        &home,
        &["audit", "--list", "--json", "--passphrase-stdin"],
        &pass,
    );
    assert_eq!(audit_json.status.code(), Some(0));
    let parsed: serde_json::Value = serde_json::from_slice(&audit_json.stdout).unwrap();
    assert_eq!(parsed["chain_verified"], true);
    assert_eq!(parsed["audit_entries_present"], true);
    assert_eq!(parsed["count"], 3);
    assert_eq!(parsed["escalations"], 1);
}

#[test]
fn audit_verifies_plaintext_export_manifest_presence_and_flag_conflict() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let (_tag, pass) = setup_escalated_vault(&home);

    let export_path = tmp.path().join("backup.toml");
    let manifest_path = tmp.path().join("backup.toml.sha256");
    let exp = hadeshelm(
        &home,
        &[
            "export",
            "--out",
            export_path.to_str().unwrap(),
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(exp.status.code(), Some(0), "{}", text(&exp.stderr));
    assert!(manifest_path.is_file());

    let verify_exp = hadeshelm(
        &home,
        &["audit", "--export", export_path.to_str().unwrap(), "--json"],
        "",
    );
    assert_eq!(
        verify_exp.status.code(),
        Some(0),
        "{}",
        text(&verify_exp.stderr)
    );
    let exp_json: serde_json::Value = serde_json::from_slice(&verify_exp.stdout).unwrap();
    assert_eq!(
        (
            &exp_json["manifest_present"],
            &exp_json["manifest_verified"]
        ),
        (&true.into(), &true.into())
    );

    let text_with = hadeshelm(
        &home,
        &["audit", "--export", export_path.to_str().unwrap()],
        "",
    );
    assert!(text(&text_with.stdout).contains("Companion manifest OK:"));
    fs::remove_file(&manifest_path).unwrap();
    let text_without = hadeshelm(
        &home,
        &["audit", "--export", export_path.to_str().unwrap()],
        "",
    );
    assert!(text(&text_without.stdout).contains("Companion manifest: absent"));
}

#[test]
fn audit_rejects_export_and_manifest_flags_together() {
    let tmp = tempfile::tempdir().unwrap();
    let conflict = hadeshelm(
        tmp.path(),
        &[
            "audit",
            "--export",
            "backup.toml",
            "--manifest",
            "other.sha256",
        ],
        "",
    );
    assert_eq!(conflict.status.code(), Some(2));
}

#[test]
fn audit_export_cli_accepts_early_format_2_days() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    init(&home);
    let pass = format!("{PASSPHRASE}\n");
    let drafted = hadeshelm(
        &home,
        &[
            "draft",
            "--entry",
            "equifax-au",
            "--lever",
            "s20r-access",
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(drafted.status.code(), Some(0), "{}", text(&drafted.stderr));
    let tag = extract_tag(&text(&drafted.stdout));
    let sent = hadeshelm(&home, &["sent", &tag, "--passphrase-stdin"], &pass);
    assert_eq!(sent.status.code(), Some(0), "{}", text(&sent.stderr));

    let export_path = tmp.path().join("legacy-days.toml");
    let exp = hadeshelm(
        &home,
        &[
            "export",
            "--out",
            export_path.to_str().unwrap(),
            "--passphrase-stdin",
        ],
        &pass,
    );
    assert_eq!(exp.status.code(), Some(0), "{}", text(&exp.stderr));
    fs::remove_file(tmp.path().join("legacy-days.toml.sha256")).unwrap();
    let raw = fs::read_to_string(&export_path).unwrap();
    let legacy = raw.replacen("days-after = 10", "days = 10", 1);
    assert!(legacy.contains("\ndays = 10\n"), "{legacy}");
    fs::write(&export_path, legacy).unwrap();

    let verify = hadeshelm(
        &home,
        &["audit", "--export", export_path.to_str().unwrap(), "--json"],
        "",
    );
    assert_eq!(verify.status.code(), Some(0), "{}", text(&verify.stderr));
    let parsed: serde_json::Value = serde_json::from_slice(&verify.stdout).unwrap();
    assert_eq!(parsed["chain_verified"], true);
    assert_eq!(parsed["count"], 1);
}
