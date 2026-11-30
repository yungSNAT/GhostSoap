// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! End-to-end tests for `draft --format pdf`.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{PASSPHRASE, emls, ghostsoap, init, text};

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| !p.file_name().unwrap().to_str().unwrap().starts_with('.'))
        .collect();
    files.sort();
    files
}

#[test]
fn a_postal_letter_is_written_as_a_pdf_that_clean_removes() {
    let tmp = tempfile::tempdir().unwrap();
    let (home, drafts) = (tmp.path().join("home"), tmp.path().join("drafts"));
    init(&home);
    let out = ghostsoap(
        &home,
        &[
            "draft",
            "--entry",
            "anz-au",
            "--format",
            "pdf",
            "--out",
            drafts.to_str().unwrap(),
            "--passphrase-stdin",
        ],
        &format!("{PASSPHRASE}\n"),
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains("print and post to"));
    let written = files(&drafts);
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(emls(&drafts).is_empty());
    assert_eq!(written[0].extension().unwrap(), "pdf");
    let pdf = fs::read_to_string(&written[0]).unwrap();
    assert!(pdf.starts_with("%PDF-1.4\n") && pdf.contains("(Name: Lara Croft) Tj T*"));

    let cleaned = ghostsoap(&home, &["clean", "--out", drafts.to_str().unwrap()], "");
    assert_eq!(cleaned.status.code(), Some(0), "{}", text(&cleaned.stderr));
    assert!(!written[0].exists());
}

/// A profile under a made-up name: 王小明 the PDF fonts can show, 홍길동 they cannot.
fn named(home: &Path, name: &str) {
    let answers = format!(
        "{name}\n\nname@example.com\n0400 000 001\n1990-01-01\n\
         1 Example Street, Sydney NSW 2000\n\n2000\n{PASSPHRASE}\n{PASSPHRASE}\n"
    );
    let made = ghostsoap(home, &["init", "--passphrase-stdin"], &answers);
    assert_eq!(made.status.code(), Some(0), "{}", text(&made.stderr));
}

fn draft(home: &Path, drafts: &Path, format: &str) -> std::process::Output {
    let out = drafts.to_str().unwrap();
    let args = [
        "draft", "--entry", "anz-au", "--format", format, "--out", out,
    ];
    ghostsoap(
        home,
        &[&args[..], &["--passphrase-stdin"]].concat(),
        &format!("{PASSPHRASE}\n"),
    )
}

fn status(home: &Path) -> String {
    let pass = format!("{PASSPHRASE}\n");
    text(&ghostsoap(home, &["status", "--passphrase-stdin"], &pass).stdout)
}

#[test]
fn a_chinese_name_is_written_in_the_embedded_font() {
    let tmp = tempfile::tempdir().unwrap();
    let (home, drafts) = (tmp.path().join("home"), tmp.path().join("drafts"));
    named(&home, "王小明");
    let written = draft(&home, &drafts, "pdf");
    assert_eq!(written.status.code(), Some(0), "{}", text(&written.stderr));
    let written = files(&drafts);
    assert_eq!(written.len(), 1, "{written:?}");
    let pdf = fs::read_to_string(&written[0]).unwrap();
    assert!(pdf.contains("/FontFile2") && !pdf.contains("/Courier"));
    assert!(status(&home).contains("anz-au"));
}

#[test]
fn a_name_the_pdf_fonts_cannot_show_stops_the_run_before_anything_is_recorded() {
    let tmp = tempfile::tempdir().unwrap();
    let (home, drafts) = (tmp.path().join("home"), tmp.path().join("drafts"));
    named(&home, "홍길동");

    let refused = draft(&home, &drafts, "pdf");
    assert_ne!(refused.status.code(), Some(0));
    let stderr = text(&refused.stderr);
    assert!(
        stderr.contains("'홍' (U+D64D)") && stderr.contains("--format text"),
        "{stderr}"
    );
    assert!(!drafts.exists() || files(&drafts).is_empty());
    assert!(!status(&home).contains("anz-au"));

    let written = draft(&home, &drafts, "text");
    assert_eq!(written.status.code(), Some(0), "{}", text(&written.stderr));
    let written = files(&drafts);
    assert_eq!(written.len(), 1);
    let letter = fs::read(&written[0]).unwrap();
    assert!(String::from_utf8_lossy(&letter).contains("홍길동"));

    // A refusal with a draft already written leaves the draft and the records as they were.
    let before = status(&home);
    assert_ne!(draft(&home, &drafts, "pdf").status.code(), Some(0));
    assert_eq!(files(&drafts), written);
    assert_eq!(fs::read(&written[0]).unwrap(), letter);
    assert_eq!(status(&home), before);
}

#[test]
fn copy_prints_text_whatever_the_characters() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    named(&home, "홍길동");
    let args = ["draft", "--entry", "anz-au", "--format", "pdf", "--copy"];
    let copied = ghostsoap(
        &home,
        &[&args[..], &["--passphrase-stdin"]].concat(),
        &format!("{PASSPHRASE}\n"),
    );
    assert_eq!(copied.status.code(), Some(0), "{}", text(&copied.stderr));
    assert!(text(&copied.stdout).contains("Name: 홍길동"));
}

/// The executable carries the font, so the SIL OFL 1.1 asks for its licence in every release
/// archive: each `fonts/OFL-*.txt` must be one of `release.yml`'s `data-files`.
#[test]
fn every_font_licence_ships_in_the_release_archives() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let release = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap();
    let shipped: Vec<&str> = release
        .lines()
        .skip_while(|line| line.trim() != "data-files: |")
        .skip(1)
        .take_while(|line| !line.contains(':') && !line.trim().starts_with('#'))
        .map(str::trim)
        .collect();
    let licences: Vec<String> = fs::read_dir(root.join("fonts"))
        .unwrap()
        .map(|f| format!("fonts/{}", f.unwrap().file_name().to_str().unwrap()))
        .filter(|f| f.starts_with("fonts/OFL-"))
        .collect();
    assert_eq!(licences.len(), 2);
    let missing: Vec<&String> = licences
        .iter()
        .filter(|l| !shipped.contains(&l.as_str()))
        .collect();
    assert!(missing.is_empty(), "{missing:?} not in {shipped:?}");
}
