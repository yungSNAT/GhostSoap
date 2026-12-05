// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! Platform data-folder discovery.

use super::*;

#[test]
fn linux_falls_back_to_the_home_folder_without_xdg_data_home() {
    let vars = |name: &str| (name == "HOME").then(|| "home".into());
    assert_eq!(
        data_dir_for("linux", vars, missing).unwrap(),
        Path::new("home/.local/share/hadeshelm")
    );
}

#[test]
fn data_directory_uses_the_platform_and_explicit_override() {
    let env = std::collections::BTreeMap::from([
        ("LOCALAPPDATA", "appdata"),
        ("HOME", "home"),
        ("XDG_DATA_HOME", "xdg"),
        ("HADESHELM_HOME", ""),
    ]);
    let vars = |name: &str| env.get(name).map(std::ffi::OsString::from);
    for (os, parent, rest) in [
        ("windows", "appdata", "HadesHelm"),
        ("macos", "home", "Library/Application Support/HadesHelm"),
        ("linux", "xdg", "hadeshelm"),
    ] {
        assert_eq!(
            data_dir_for(os, vars, missing).unwrap(),
            Path::new(parent).join(rest)
        );
        assert_eq!(
            data_dir_for(
                os,
                |name| (name == "HADESHELM_HOME").then(|| "override".into()),
                |_| panic!("an explicit home bypasses detection")
            )
            .unwrap(),
            Path::new("override")
        );
    }
}

#[test]
fn data_directory_still_finds_state_from_before_the_rename() {
    let env = std::collections::BTreeMap::from([
        ("LOCALAPPDATA", "appdata"),
        ("HOME", "home"),
        ("XDG_DATA_HOME", "xdg"),
    ]);
    let vars = |name: &str| env.get(name).map(std::ffi::OsString::from);
    for (os, parent, current, legacy) in [
        ("windows", "appdata", "HadesHelm", "GhostSoap"),
        (
            "macos",
            "home",
            "Library/Application Support/HadesHelm",
            "Library/Application Support/GhostSoap",
        ),
        ("linux", "xdg", "hadeshelm", "ghostsoap"),
    ] {
        let (current, legacy) = (
            Path::new(parent).join(current),
            Path::new(parent).join(legacy),
        );
        // Only the GhostSoap folder exists: it is used.
        assert_eq!(
            data_dir_for(os, vars, |p| if p == legacy { Ok(()) } else { missing(p) }).unwrap(),
            legacy
        );
        // Both exist: the HadesHelm folder wins.
        assert_eq!(data_dir_for(os, vars, |_| Ok(())).unwrap(), current);
    }
    // The old variable still works, and the new one wins over it.
    let old = |name: &str| (name == "GHOSTSOAP_HOME").then(|| "old".into());
    assert_eq!(
        data_dir_for("linux", old, missing).unwrap(),
        Path::new("old")
    );
    let both = |name: &str| match name {
        "GHOSTSOAP_HOME" => Some("old".into()),
        "HADESHELM_HOME" => Some("new".into()),
        _ => None,
    };
    assert_eq!(
        data_dir_for("linux", both, missing).unwrap(),
        Path::new("new")
    );
}

fn missing(_: &Path) -> io::Result<()> {
    Err(io::ErrorKind::NotFound.into())
}

#[test]
fn a_failed_platform_home_lookup_stops_instead_of_switching_vaults() {
    let vars = |name: &str| (name == "XDG_DATA_HOME").then(|| "xdg".into());
    let error = data_dir_for("linux", vars, |path| {
        if path == Path::new("xdg/hadeshelm") {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            Ok(())
        }
    })
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}
