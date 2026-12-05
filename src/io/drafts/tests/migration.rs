// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! Draft receipts from before and after the rename.

use super::*;

#[test]
fn a_manifest_from_before_the_rename_is_read_and_then_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let drafts = private_folder(dir.path());
    // A folder GhostSoap wrote: its manifest name and a GS- draft.
    let old = "example-au-GS-ABCDE.eml";
    fs::write(drafts.join(old), "old letter").unwrap();
    let legacy = drafts.join(LEGACY_MANIFEST);
    fs::write(&legacy, format!("{} {old}\n", sha256(b"old letter"))).unwrap();
    assert_eq!(
        read_manifest(&drafts).unwrap(),
        [(sha256(b"old letter"), old.to_owned())]
    );

    // A new draft carries the GhostSoap records into HadesHelm's manifest.
    let new = "example-au-HH-FGHJK.eml";
    write(&drafts, new, "new letter").unwrap();
    assert!(!legacy.exists());
    assert_eq!(
        read_manifest(&drafts).unwrap(),
        [
            (sha256(b"old letter"), old.to_owned()),
            (sha256(b"new letter"), new.to_owned())
        ]
    );

    // `clean` deletes both, and the emptied folder goes.
    let cleaned = clean(&drafts, true).unwrap();
    assert_eq!(cleaned.deleted, 2);
    assert!(!drafts.exists());
}

#[test]
fn both_manifest_names_stop_draft_changes_without_losing_receipts() {
    let dir = tempfile::tempdir().unwrap();
    let drafts = private_folder(dir.path());
    let old = "example-au-GS-ABCDE.eml";
    let new = "example-au-HH-FGHJK.eml";
    let old_record = format!("{} {old}\n", sha256(b"old letter"));
    let new_record = format!("{} {new}\n", sha256(b"new letter"));
    fs::write(drafts.join(old), "old letter").unwrap();
    fs::write(drafts.join(new), "new letter").unwrap();
    fs::write(drafts.join(LEGACY_MANIFEST), &old_record).unwrap();
    fs::write(drafts.join(MANIFEST), &new_record).unwrap();

    for error in [
        write(&drafts, "example-au-HH-22222.eml", "another letter").unwrap_err(),
        clean(&drafts, true).unwrap_err(),
        can_remove(&drafts, old).unwrap_err(),
        Redraft::default().stage(&drafts, new).unwrap_err(),
    ] {
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("both draft manifests"));
    }
    for (name, expected) in [
        (old, "old letter"),
        (new, "new letter"),
        (LEGACY_MANIFEST, &old_record),
        (MANIFEST, &new_record),
    ] {
        assert_eq!(fs::read_to_string(drafts.join(name)).unwrap(), expected);
    }
    assert_eq!(fs::read_dir(&drafts).unwrap().count(), 4);
}

#[test]
fn a_failed_first_directory_sync_keeps_the_legacy_receipt() {
    let dir = tempfile::tempdir().unwrap();
    let old = "example-au-GS-ABCDE.eml";
    let digest = sha256(b"old letter");
    let receipt = format!("{digest} {old}\n");
    let legacy = dir.path().join(LEGACY_MANIFEST);
    fs::write(&legacy, &receipt).unwrap();

    let error = save_manifest_with(
        dir.path(),
        &[(digest, old.to_owned())],
        plain_file_present,
        |folder| {
            assert_eq!(fs::read_to_string(folder.join(MANIFEST)).unwrap(), receipt);
            Err(io::Error::other("directory sync failed"))
        },
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "directory sync failed");
    assert_eq!(fs::read_to_string(&legacy).unwrap(), receipt);
}

#[test]
fn a_failed_legacy_lookup_leaves_the_receipt_and_prevents_publication() {
    let dir = tempfile::tempdir().unwrap();
    let legacy = dir.path().join(LEGACY_MANIFEST);
    fs::write(&legacy, "existing receipt").unwrap();
    let error = save_manifest_with(
        dir.path(),
        &[(PENDING.to_owned(), "example-au-HH-ABCDE.eml".to_owned())],
        |path| {
            assert_eq!(path, legacy);
            Err(io::ErrorKind::PermissionDenied.into())
        },
        |_| panic!("the manifest must be checked before any replacement"),
    )
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(fs::read_to_string(&legacy).unwrap(), "existing receipt");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn clean_deletes_a_ghostsoap_folder_with_only_its_old_manifest() {
    let dir = tempfile::tempdir().unwrap();
    let drafts = private_folder(dir.path());
    let old = "example-au-GS-ABCDE.txt";
    fs::write(drafts.join(old), "old letter").unwrap();
    fs::write(
        drafts.join(LEGACY_MANIFEST),
        format!("{} {old}\n", sha256(b"old letter")),
    )
    .unwrap();
    assert!(is_leftover(".ghostsoap-drafts.12-34.tmp"));
    assert!(is_leftover(".example-au-GS-ABCDE.eml.tmp"));
    let cleaned = clean(&drafts, true).unwrap();
    assert_eq!(cleaned.deleted, 1);
    assert!(!drafts.exists(), "nothing of GhostSoap's is left behind");
}

/// A `drafts` folder in `parent` that only its owner can open, as GhostSoap made them.
fn private_folder(parent: &Path) -> PathBuf {
    let drafts = parent.join("drafts");
    fs::create_dir(&drafts).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&drafts, fs::Permissions::from_mode(0o700)).unwrap();
    }
    drafts
}
