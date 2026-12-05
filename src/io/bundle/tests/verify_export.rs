// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! Exported-state and manifest verification.

use super::*;

#[test]
fn verify_export_validates_schema_and_redacts_pii() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("missing.toml");
    assert!(
        verify_export_file(&missing)
            .unwrap_err()
            .contains("cannot read export")
    );
    assert!(
        verify_manifest_file(&missing)
            .unwrap_err()
            .contains("cannot read manifest")
    );

    let bad_utf8 = tmp.path().join("bad-utf8.toml");
    fs::write(&bad_utf8, [0xff, 0xfe]).unwrap();
    assert!(
        verify_export_file(&bad_utf8)
            .unwrap_err()
            .contains("not valid UTF-8")
    );

    let unrelated = tmp.path().join("unrelated.toml");
    fs::write(&unrelated, "unrelated = \"SENTINEL-PII-99887766\"\n").unwrap();
    let err = verify_export_file(&unrelated).unwrap_err();
    assert!(err.contains("not a valid HadesHelm state export"), "{err}");
    assert!(!err.contains("SENTINEL-PII-99887766"), "PII leaked: {err}");

    let bad_fmt = tmp.path().join("bad-format.toml");
    fs::write(&bad_fmt, "format = 99\n[profile]\nfull_name = \"Alex\"\n").unwrap();
    assert!(
        verify_export_file(&bad_fmt)
            .unwrap_err()
            .contains("unsupported state format 99")
    );
}

#[test]
fn verify_export_binds_companion_manifest_and_detects_tampering() {
    let tmp = tempfile::tempdir().unwrap();
    let state = sample_state();
    let export_path = tmp.path().join("export.toml");
    let text = toml::to_string(&state).unwrap();
    fs::write(&export_path, &text).unwrap();
    assert!(verify_export_file(&export_path).unwrap().manifest.is_none());

    let summary = audit::verify_chain(&state.audit).unwrap();
    let digest = sha256(text.as_bytes());
    let companion = manifest_path(&export_path);
    fs::write(
        &companion,
        audit::format_manifest("2026-11-24", &summary, &[("export.toml", &digest)]),
    )
    .unwrap();
    assert!(verify_export_file(&export_path).unwrap().manifest.is_some());

    fs::write(&export_path, text.replace("mode=initial", "mode=forged")).unwrap();
    assert!(
        verify_export_file(&export_path)
            .unwrap_err()
            .contains("content modified")
    );
}

#[test]
fn manifest_checks_reject_non_regular_manifests_and_unbound_companions() {
    let tmp = tempfile::tempdir().unwrap();
    let dir_manifest = tmp.path().join("dir.sha256");
    fs::create_dir(&dir_manifest).unwrap();
    assert!(
        verify_manifest_file(&dir_manifest)
            .unwrap_err()
            .contains("not a regular file")
    );

    let state = sample_state();
    let export_path = tmp.path().join("export.toml");
    let other_path = tmp.path().join("other.toml");
    fs::write(&export_path, toml::to_string(&state).unwrap()).unwrap();
    fs::write(&other_path, "unrelated").unwrap();

    let summary = audit::verify_chain(&state.audit).unwrap();
    let other_sha = sha256(b"unrelated");
    let companion = manifest_path(&export_path);
    fs::write(
        &companion,
        audit::format_manifest("2026-11-24", &summary, &[("other.toml", &other_sha)]),
    )
    .unwrap();
    assert!(
        verify_export_file(&export_path)
            .unwrap_err()
            .contains("does not cover export.toml")
    );
}

#[test]
fn verify_export_accepts_early_format_2_days_and_rejects_malformed_toml() {
    let tmp = tempfile::tempdir().unwrap();
    let mut state = sample_state();
    state.messages[0].requests = vec![
        Request::new(Lever::S20rAccess),
        Request::new(Lever::S20tCorrection),
    ];
    let text = toml::to_string(&state).unwrap();
    let early = text.replacen("days-after = 10", "days = 10", 1).replacen(
        "days-starting = 30",
        "days = 30",
        1,
    );
    assert_eq!(early.matches("\ndays = ").count(), 2, "{early}");

    let export_path = tmp.path().join("early-format-2.toml");
    fs::write(&export_path, &early).unwrap();
    let summary = audit::verify_chain(&state.audit).unwrap();
    let digest = sha256(early.as_bytes());
    fs::write(
        manifest_path(&export_path),
        audit::format_manifest("2026-11-25", &summary, &[("early-format-2.toml", &digest)]),
    )
    .unwrap();
    let checked = verify_export_file(&export_path).expect("early format-2 days export verifies");
    assert_eq!(checked.summary, summary);
    assert!(checked.manifest.is_some());

    // Early format-2 export with an unknown field still fails cleanly without leaking PII.
    let early_bad = tmp.path().join("early-bad.toml");
    fs::write(
        &early_bad,
        format!("{early}\nextra = \"SENTINEL-PII-EARLY\"\n"),
    )
    .unwrap();
    let err = verify_export_file(&early_bad).unwrap_err();
    assert!(err.contains("not a valid HadesHelm state export"), "{err}");
    assert!(!err.contains("SENTINEL-PII-EARLY"), "PII leaked: {err}");

    // Syntactically malformed TOML is also rejected and redacted.
    let malformed = tmp.path().join("malformed.toml");
    fs::write(&malformed, "format = [\"SENTINEL-SYNTAX-PII\"\n").unwrap();
    let err = verify_export_file(&malformed).unwrap_err();
    assert!(err.contains("not a valid HadesHelm state export"), "{err}");
    assert!(!err.contains("SENTINEL-SYNTAX-PII"), "PII leaked: {err}");
}
