"""Rebuild the find dialog font from RHWP Old Hangul and the search engine's PUA table.

Requires fonttools[woff] and uharfbuzz only when regenerating the checked-in WOFF2.
"""

import re
from pathlib import Path

import uharfbuzz as hb
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.teePen import TeePen
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "ttfs/opensource/RHWPOldHangul-Regular.otf"
OUTPUT = ROOT / "rhwp-studio/src/styles/RHWPFindOldHangul-Regular.woff2"
FAMILY = "RHWP Find Old Hangul"
POSTSCRIPT = "RHWPFindOldHangul-Regular"


def mappings():
    # Read the search engine's table, including multi-line, two-syllable entries.
    text = (ROOT / "src/renderer/pua_oldhangul.rs").read_text(encoding="utf-8")
    table = text.split("static PUA_OLDHANGUL_MAP:", 1)[1].split("];", 1)[0]
    pairs = re.findall(r"\(\s*0x([0-9A-F]+),\s*&\[([^]]+)\]", table)
    for code, value in pairs:
        yield int(code, 16), "".join(chr(int(c, 16)) for c in re.findall(r"\\u\{([0-9A-Fa-f]+)\}", value))


def shape(font, text):
    buffer = hb.Buffer()
    buffer.add_str(text)
    buffer.guess_segment_properties()
    hb.shape(font, buffer)
    if not buffer.glyph_infos or any(g.codepoint == 0 for g in buffer.glyph_infos):
        raise ValueError(f"Missing source glyph in {text!a}")
    return list(zip(buffer.glyph_infos, buffer.glyph_positions))


def build():
    source = TTFont(SOURCE)
    glyphs = source.getGlyphSet()
    font = hb.Font(hb.Face(SOURCE.read_bytes()))
    cmap, outlines, metrics = {}, {}, {}
    metrics[".notdef"] = source["hmtx"][".notdef"]
    missing = T2CharStringPen(metrics[".notdef"][0], None)
    glyphs[".notdef"].draw(missing)
    outlines[".notdef"] = missing.getCharString()
    for code, text in mappings():
        run = shape(font, text)
        width = sum(p.x_advance for _, p in run)
        outline, bounds = T2CharStringPen(width, None), BoundsPen(None)
        pen = TeePen(outline, bounds)
        x = 0
        for info, pos in run:
            glyph = glyphs[source.getGlyphName(info.codepoint)]
            glyph.draw(TransformPen(pen, (1, 0, 0, 1, x + pos.x_offset, pos.y_offset)))
            x += pos.x_advance
        name = f"uni{code:04X}"
        cmap[code] = name
        # Keep each original contour segment for an exact outline comparison.
        outlines[name] = outline.getCharString(optimize=False)
        # Only the stand-alone choseong and jungseong fillers have no ink.
        if not bounds.bounds and text not in ("\u115f", "\u1160"):
            raise ValueError(f"Empty outline for U+{code:04X}")
        metrics[name] = (width, round(bounds.bounds[0]) if bounds.bounds else 0)
    css = (OUTPUT.parent / "find-dialog.css").read_text(encoding="utf-8")
    ranges = re.findall(r"U\+([0-9A-F]+)-([0-9A-F]+)", css)
    covered = {cp for lo, hi in ranges for cp in range(int(lo, 16), int(hi, 16) + 1)}
    if len(cmap) != 5660 or cmap.keys() != covered:
        raise ValueError("Check the Hanyang PUA table and the find dialog unicode-range")

    builder = FontBuilder(source["head"].unitsPerEm, isTTF=False)
    builder.setupGlyphOrder(list(outlines))
    builder.setupCharacterMap(cmap)
    builder.setupHorizontalMetrics(metrics)
    builder.setupHorizontalHeader(ascent=source["hhea"].ascent, descent=source["hhea"].descent)
    builder.setupNameTable({
        "familyName": FAMILY, "styleName": "Regular", "fullName": FAMILY + " Regular",
        "psName": POSTSCRIPT, "uniqueFontIdentifier": POSTSCRIPT + ";1.0", "version": "Version 1.0",
        "copyright": source["name"].getDebugName(0),
        "licenseDescription": (ROOT / "assets/fonts/SourceHanSerifK-OFL.txt").read_text(encoding="utf-8"),
        "licenseInfoURL": "https://openfontlicense.org/",
    })
    os2 = source["OS/2"]
    builder.setupOS2(sTypoAscender=os2.sTypoAscender, sTypoDescender=os2.sTypoDescender,
                     usWinAscent=os2.usWinAscent, usWinDescent=os2.usWinDescent, fsType=0)
    builder.setupPost()
    builder.setupCFF(POSTSCRIPT, {"FamilyName": FAMILY, "FullName": FAMILY + " Regular",
                                  "Notice": source["CFF "].cff.topDictIndex[0].Notice}, outlines, {})
    builder.font["head"].created = builder.font["head"].modified = source["head"].modified
    builder.font.flavor = "woff2"
    builder.save(OUTPUT)


if __name__ == "__main__":
    build()
