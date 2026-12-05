// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! A postal letter as an A4 PDF to print. A letter in English or another Western European
//! language uses Courier, one of the standard fonts every PDF reader supplies, so nothing is
//! embedded. Any other letter embeds the glyphs it uses from HadesHelm Letter (`font`), which
//! adds Central European, Turkish and Vietnamese Latin, Greek, Cyrillic and GB 2312's
//! simplified Chinese. A letter holding a character neither font shows is refused, never
//! altered. U+301C and U+FF5E share a glyph, so text copied from a letter holding both reads
//! one as the other.

mod font;

use super::Letter;

/// The body is wrapped at 76 columns; a longer word is broken here so no character runs off
/// the page.
const COLUMNS: usize = 76;
/// 58 lines of 12 points fill an A4 page between 64-point margins.
const LINES_PER_PAGE: usize = 58;

/// The PDF, all ASCII, or the first character neither font can show.
pub fn pdf(letter: &Letter) -> Result<String, char> {
    let body = letter.body.trim_end_matches('\n');
    let (lines, used) = match layout(body) {
        Ok(lines) => (
            lines.iter().map(|l| format!("({})", escape(l))).collect(),
            None,
        ),
        Err(_) => font::layout(body).map(|(lines, used)| (lines, Some(used)))?,
    };
    let pages: Vec<&[String]> = lines.chunks(LINES_PER_PAGE).collect();
    let fonts = match used {
        None => vec![
            "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>"
                .to_owned(),
        ],
        Some(used) => font::objects(&used, 4 + 2 * pages.len()),
    };
    Ok(serialise(&objects(&pages, fonts)))
}

/// The body's lines as WinAnsi bytes, each at most `COLUMNS` long.
fn layout(body: &str) -> Result<Vec<Vec<u8>>, char> {
    let mut lines = Vec::new();
    for line in body.split('\n') {
        let mut bytes = Vec::new();
        for c in line.chars() {
            bytes.push(win_ansi(c).ok_or(c)?);
        }
        if bytes.is_empty() {
            lines.push(bytes);
        } else {
            lines.extend(bytes.chunks(COLUMNS).map(<[u8]>::to_vec));
        }
    }
    Ok(lines)
}

/// Objects: 1 catalogue, 2 page tree, 3 the first of `fonts`, then a page and its content for
/// each page, then the rest of `fonts`. Each line is a PDF string to show.
fn objects(pages: &[&[String]], fonts: Vec<String>) -> Vec<String> {
    let mut fonts = fonts.into_iter();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            (0..pages.len())
                .map(|i| format!("{} 0 R", 4 + 2 * i))
                .collect::<Vec<_>>()
                .join(" "),
            pages.len()
        ),
    ];
    objects.extend(fonts.next());
    for (i, page) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] \
             /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            5 + 2 * i
        ));
        let mut content = String::from("BT\n/F1 10 Tf\n12 TL\n64 778 Td\n");
        for line in page.iter() {
            content.push_str(line);
            content.push_str(" Tj T*\n");
        }
        content.push_str("ET");
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ));
    }
    objects.extend(fonts);
    objects
}

/// The file: header, numbered objects, the cross-reference table at their byte offsets and
/// the trailer.
fn serialise(objects: &[String]) -> String {
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{object}\nendobj\n", i + 1));
    }
    let xref = out.len();
    out.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    ));
    for offset in offsets {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));
    out
}

/// A PDF string's contents: printable ASCII as itself, with `(`, `)` and `\` escaped, and every
/// other byte as an octal escape, so the file stays ASCII.
fn escape(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        match b {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(b as char);
            }
            b' '..=b'~' => out.push(b as char),
            _ => out.push_str(&format!("\\{b:03o}")),
        }
    }
    out
}

/// The WinAnsiEncoding byte for `c` (PDF 1.7, Annex D), if it has one.
fn win_ansi(c: char) -> Option<u8> {
    let byte = match c {
        // The soft hyphen is left out: the font would print it as a visible hyphen. A no-break
        // space prints as a space, as it looks in the text.
        ' '..='~' | '\u{A0}'..='\u{AC}' | '\u{AE}'..='\u{FF}' => c as u8,
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8A,
        '‹' => 0x8B,
        'Œ' => 0x8C,
        'Ž' => 0x8E,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9A,
        '›' => 0x9B,
        'œ' => 0x9C,
        'ž' => 0x9E,
        'Ÿ' => 0x9F,
        _ => return None,
    };
    Some(byte)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::register::ChannelKind;

    fn letter(body: &str) -> Letter {
        Letter {
            kind: ChannelKind::Post,
            to: "PO Box 1, Sydney NSW 2000".to_owned(),
            subject: "Privacy request".to_owned(),
            body: body.to_owned(),
        }
    }

    /// Each shown line, decoded back from the PDF's strings.
    fn shown_lines(pdf: &str) -> Vec<Vec<u8>> {
        let mut lines = Vec::new();
        for line in pdf.lines().filter(|l| l.ends_with(") Tj T*")) {
            let inner = &line[1..line.len() - ") Tj T*".len()];
            let bytes = inner.as_bytes();
            let mut out = Vec::new();
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    if bytes[i + 1].is_ascii_digit() {
                        let octal = std::str::from_utf8(&bytes[i + 1..i + 4]).unwrap();
                        out.push(u8::from_str_radix(octal, 8).unwrap());
                        i += 4;
                    } else {
                        out.push(bytes[i + 1]);
                        i += 2;
                    }
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            lines.push(out);
        }
        lines
    }

    #[test]
    fn the_xref_offsets_and_stream_lengths_match_the_file() {
        let body = (1..=70).map(|n| format!("Line {n}")).collect::<Vec<_>>();
        let pdf = pdf(&letter(&body.join("\n"))).unwrap();
        assert_well_formed(&pdf, 7);
        assert!(pdf.contains("/Kids [4 0 R 6 0 R] /Count 2"));
        assert!(pdf.contains("/BaseFont /Courier /Encoding /WinAnsiEncoding"));
    }

    /// The file is ASCII, each xref entry points at its object and each stream's length is
    /// right.
    fn assert_well_formed(pdf: &str, objects: usize) {
        assert!(pdf.is_ascii());
        assert!(pdf.starts_with("%PDF-1.4\n") && pdf.ends_with("%%EOF\n"));
        let xref: usize = pdf
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(
            pdf[xref..].starts_with(&format!("xref\n0 {}\n0000000000 65535 f \n", objects + 1))
        );
        let entries: Vec<&str> = pdf[xref..].lines().skip(3).take(objects).collect();
        assert_eq!(entries.len(), objects);
        for (i, entry) in entries.iter().enumerate() {
            assert_eq!(entry.len(), 19, "each entry is 20 bytes with its newline");
            let offset: usize = entry[..10].parse().unwrap();
            assert!(pdf[offset..].starts_with(&format!("{} 0 obj\n", i + 1)));
        }
        for part in pdf.split("<< /Length ").skip(1) {
            let (length, rest) = part.split_once(" >>\nstream\n").unwrap();
            // The font file's dictionary goes on after its length.
            let length: usize = length.split(' ').next().unwrap().parse().unwrap();
            assert!(rest[length..].starts_with("\nendstream"));
        }
    }

    #[test]
    fn every_character_reads_back_and_a_page_holds_58_lines() {
        let body = "Name: Zoë O’Brien (née Müller) \\ 50% – €5\n\nYours faithfully";
        let pdf = pdf(&letter(&body.repeat(30))).unwrap();
        let decoded: Vec<u8> = shown_lines(&pdf).join(&b'\n');
        let expected: Vec<u8> = (body.repeat(30).chars())
            .map(|c| {
                if c == '\n' {
                    b'\n'
                } else {
                    win_ansi(c).unwrap()
                }
            })
            .collect();
        assert_eq!(decoded, expected);
        assert!(pdf.contains(r"(Name: Zo\353 O\222Brien \(n\351e M\374ller\) \\ 50% \226 \2005"));
        // 30 copies of 3 lines, less the 29 joins, is 61 lines: 2 pages.
        assert!(pdf.contains("/Count 2"));
        let first_page = pdf.split("endstream").next().unwrap();
        assert_eq!(first_page.matches(") Tj T*").count(), 58);
    }

    #[test]
    fn a_trailing_newline_adds_no_blank_page() {
        let body = vec!["line"; LINES_PER_PAGE].join("\n") + "\n";
        assert!(pdf(&letter(&body)).unwrap().contains("/Count 1"));
    }

    #[test]
    fn a_long_word_is_broken_at_76_columns_without_losing_a_character() {
        let word = "x".repeat(200);
        let pdf = pdf(&letter(&format!("{}\n{word}", "y".repeat(76)))).unwrap();
        let lines = shown_lines(&pdf);
        let lengths: Vec<usize> = lines.iter().map(Vec::len).collect();
        assert_eq!(lengths, [76, 76, 76, 48]);
    }

    #[test]
    fn win_ansi_maps_its_0x80_to_0x9f_slots_and_leaves_c1_controls_out() {
        let specials = "€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ";
        let bytes: Vec<u8> = specials.chars().map(|c| win_ansi(c).unwrap()).collect();
        let undefined = [0x81, 0x8D, 0x8F, 0x90, 0x9D];
        let expected: Vec<u8> = (0x80..=0x9F).filter(|b| !undefined.contains(b)).collect();
        assert_eq!(bytes, expected);
        for c in '\u{80}'..='\u{9F}' {
            assert_eq!(win_ansi(c), None);
        }
        assert_eq!(win_ansi('\u{A0}'), Some(0xA0));
        assert_eq!(win_ansi('\u{AD}'), None);
        assert_eq!(win_ansi('\u{A1}'), Some(0xA1));
        assert_eq!(win_ansi('ÿ'), Some(0xFF));
    }

    #[test]
    fn a_character_the_font_cannot_show_is_refused() {
        for (body, refused) in [
            ("Name: 홍길동", '홍'),
            ("Name: Zoe\u{301}", '\u{301}'),
            ("Tab\there", '\t'),
            ("Name: 王小明\u{AD}", '\u{AD}'),
            ("Name: 王小明\u{202E}", '\u{202E}'),
            ("Name: 王小明\u{200B}", '\u{200B}'),
        ] {
            assert_eq!(pdf(&letter(body)), Err(refused));
        }
    }
    /// Each shown line of a letter in the embedded font, read back through its ToUnicode map.
    fn unicode_lines(pdf: &str) -> Vec<String> {
        let mut map = std::collections::HashMap::new();
        for block in pdf.split("beginbfchar\n").skip(1) {
            for entry in block.split("endbfchar").next().unwrap().lines() {
                let (gid, utf16) = entry.split_once("> <").unwrap();
                let units: Vec<u16> = utf16
                    .trim_end_matches('>')
                    .as_bytes()
                    .chunks(4)
                    .map(|u| u16::from_str_radix(std::str::from_utf8(u).unwrap(), 16).unwrap())
                    .collect();
                map.insert(
                    gid.trim_start_matches('<').to_owned(),
                    String::from_utf16(&units).unwrap(),
                );
            }
        }
        pdf.lines()
            .filter(|l| l.starts_with('<') && l.ends_with("> Tj T*"))
            .map(|l| {
                let hex = &l[1..l.len() - "> Tj T*".len()];
                (0..hex.len())
                    .step_by(4)
                    .map(|i| map[&hex[i..i + 4]].as_str())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_name_outside_win_ansi_is_shown_in_an_embedded_subset_font() {
        let body = "Name: 王小明 (Wang Xiaoming)\nИван Петров, Їжак — Ζωή Αλεξίου\n\n€5 ƒ ˆ™\n";
        let pdf = pdf(&letter(&body.repeat(20))).unwrap();
        // Catalogue, pages, the Type0 font, 2 pages and their contents, then the CID font,
        // its descriptor, the font file and the ToUnicode map.
        assert_well_formed(&pdf, 11);
        assert!(pdf.contains("/Kids [4 0 R 6 0 R] /Count 2"));
        assert!(!pdf.contains("/Courier"));
        for part in [
            "/Subtype /Type0",
            "/Encoding /Identity-H",
            "/DescendantFonts [8 0 R]",
            "/ToUnicode 11 0 R",
            "/Subtype /CIDFontType2",
            "/CIDToGIDMap /Identity",
            "/FontDescriptor 9 0 R",
            "/FontFile2 10 0 R",
            "/Filter /ASCIIHexDecode",
        ] {
            assert!(pdf.contains(part), "{part}");
        }
        assert_eq!(
            unicode_lines(&pdf).join("\n"),
            body.repeat(20).trim_end_matches('\n')
        );
        let first_page = pdf.split("endstream").next().unwrap();
        assert_eq!(first_page.matches("> Tj T*").count(), 58);
    }

    #[test]
    fn a_line_in_the_embedded_font_is_broken_by_width_without_losing_a_character() {
        // Each of these characters is 1,000 units wide: 45 fit in 456 points at 10 points.
        let pdf = pdf(&letter(&"王".repeat(100))).unwrap();
        let lengths: Vec<usize> = unicode_lines(&pdf)
            .iter()
            .map(|l| l.chars().count())
            .collect();
        assert_eq!(lengths, [45, 45, 10]);
    }
}
