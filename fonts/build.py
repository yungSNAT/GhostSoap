# Copyright 2026 Ryan Duguid
# SPDX-License-Identifier: AGPL-3.0-or-later
# Additional terms under AGPL-3.0 section 7(b): see NOTICE.

"""Builds HadesHelmLetter.ttf, which `draft --format pdf` embeds for a letter Courier cannot show.

It merges 2 SIL OFL 1.1 fonts (see OFL-NotoSans.txt and OFL-NotoSansSC.txt), instanced at
weight 400 and cut to the characters below, then renamed as a modified version:

- Noto Sans (google/fonts ofl/notosans/NotoSans[wdth,wght].ttf at commit
  2984c575fdce412ee02b2baaba67672b9a9434d8): Latin, Greek, Cyrillic;
- Noto Sans SC (ofl/notosanssc/NotoSansSC[wght].ttf at commit
  2894aab31764f10f29c421bdfd2340d3b382d384): the 6,763 simplified Chinese characters of
  GB 2312 (both levels) and CJK punctuation.

The build stops unless each source has the SHA-256 sum in SOURCES.

Composite glyphs are decomposed, so the PDF writer's subsetter keeps a glyph without following
references. fontTools has no Rust equivalent for instancing and merging, so this one-off build
step stays in Python; the output is committed.

    uv run --with fonttools==4.69.1 python -I fonts/build.py

after saving the 2 source files as fonts/NotoSans.ttf and fonts/NotoSansSC.ttf (Git ignores
them).
"""

import hashlib
import os

from fontTools import subset
from fontTools.merge import Merger
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

SOURCES = {
    "NotoSans.ttf": "bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d",
    "NotoSansSC.ttf": "a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da",
}


def sha256(path):
    with open(path, "rb") as file:
        return hashlib.sha256(file.read()).hexdigest()


def checked(path):
    """`path`, once its SHA-256 sum is the one SOURCES records for it."""
    expected = SOURCES[os.path.basename(path)]
    if sha256(path) != expected:
        raise SystemExit(f"{path}: SHA-256 is not {expected}; save the source named above")
    return path


def ranges(*spans):
    """The characters in the inclusive code point spans."""
    return {chr(c) for lo, hi in spans for c in range(lo, hi + 1)}


def gb2312_hanzi():
    """GB 2312's 2 levels: 6,763 simplified Chinese characters, common names included."""
    pairs = (bytes([hi, lo]) for hi in range(0xB0, 0xF8) for lo in range(0xA1, 0xFF))
    return {c for pair in pairs for c in pair.decode("gb2312", errors="ignore")}


def part(path, axes, chars, out):
    """Writes the font at `path`, instanced at `axes` and cut to `chars`, to `out`."""
    font = instancer.instantiateVariableFont(TTFont(path), axes)
    options = subset.Options()
    options.layout_features = []
    options.hinting = False
    options.notdef_outline = True
    options.name_IDs = [0, 13, 14]
    options.drop_tables += [
        "BASE", "GSUB", "GPOS", "GDEF", "STAT", "DSIG", "vhea", "vmtx", "VORG", "meta", "gasp",
    ]
    subsetter = subset.Subsetter(options)
    subsetter.populate(text="".join(sorted(chars)))
    subsetter.subset(font)
    font.save(out)
    return out


def decompose(font):
    """Replaces each composite glyph with the outlines of its components."""
    glyphs = font.getGlyphSet()
    glyf = font["glyf"]
    for name in font.getGlyphOrder():
        if glyf[name].isComposite():
            recording = DecomposingRecordingPen(glyphs)
            glyphs[name].draw(recording)
            pen = TTGlyphPen(None)
            recording.replay(pen)
            glyf[name] = pen.glyph()


def main():
    """Builds the font from the 2 source files beside this script."""
    here = os.path.dirname(os.path.abspath(__file__))
    sans, sc = (checked(os.path.join(here, name)) for name in SOURCES)
    out = os.path.join(here, "HadesHelmLetter.ttf")
    alphabets = ranges(
        (0x20, 0x7E), (0xA0, 0x24F), (0x2B0, 0x2FF), (0x1E00, 0x1EFF), (0x370, 0x3FF),
        (0x400, 0x52F), (0x2000, 0x206F), (0x20A0, 0x20CF), (0x2100, 0x214F),
    )
    # Invisible format characters (soft hyphen, zero-width and direction marks) and combining
    # marks, which would be drawn unplaced without GPOS, are left out, so a letter holding one
    # is refused rather than printed with a stray mark.
    alphabets -= ranges(
        (0xAD, 0xAD), (0x483, 0x489), (0x200B, 0x200F), (0x2028, 0x202E), (0x2060, 0x206F),
    )
    cjk = gb2312_hanzi() | ranges((0x3000, 0x3029), (0x3030, 0x303F), (0xFF01, 0xFF5E))
    latin = part(sans, {"wght": 400, "wdth": 100}, alphabets, out + ".latin")
    chinese = part(sc, {"wght": 400}, cjk - alphabets, out + ".cjk")
    merged = Merger().merge([latin, chinese])
    os.remove(latin)
    os.remove(chinese)
    decompose(merged)
    names = merged["name"]
    for record in list(names.names):
        if record.nameID not in (13, 14):
            names.removeNames(nameID=record.nameID)
    names.setName(
        "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/latin-greek-cyrillic). "
        "Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'.",
        0, 3, 1, 0x409,
    )
    for name_id, text in [(1, "HadesHelm Letter"), (2, "Regular"), (3, "HadesHelm Letter Regular"),
                          (4, "HadesHelm Letter"), (6, "HadesHelmLetter")]:
        names.setName(text, name_id, 3, 1, 0x409)
    merged["post"].formatType = 3.0
    # Noto Sans's dates, so a rebuild is byte for byte the same.
    source = TTFont(sans)["head"]
    merged["head"].created, merged["head"].modified = source.created, source.modified
    merged.recalcTimestamp = False
    merged["head"].indexToLocFormat = 1
    merged.save(out)
    print(out, os.path.getsize(out), "bytes,", len(merged.getBestCmap()), "characters,",
          len(merged.getGlyphOrder()), "glyphs, SHA-256", sha256(out))


main()
