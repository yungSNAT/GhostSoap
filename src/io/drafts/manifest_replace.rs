// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

use std::{fs, io, path::Path};

use super::MANIFEST;

#[cfg(not(windows))]
pub(super) fn replace_manifest(dir: &Path, temporary_name: &str) -> io::Result<()> {
    fs::rename(dir.join(temporary_name), dir.join(MANIFEST))
}

#[cfg(windows)]
pub(super) fn replace_manifest(dir: &Path, temporary_name: &str) -> io::Result<()> {
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    // Canonicalise the parent for long Windows paths without following a link at either name.
    let dir = fs::canonicalize(dir)?;
    // `replace_atomic` uses MoveFileExW with MOVEFILE_WRITE_THROUGH on Windows.
    atomicwrites::replace_atomic(&dir.join(temporary_name), &dir.join(MANIFEST))
}
