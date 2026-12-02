#!/usr/bin/env python3
"""Rebuild the native editor's U+21B5 fallback from the licensed Noto Sans Math webfont."""

from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "assets/fonts/NotoSansMath-Regular.woff2"
DESTINATION = ROOT / "assets/native-skia/RHWPParagraphMark-Regular.ttf"


def main():
    font = TTFont(SOURCE, recalcTimestamp=False)
    font.flavor = None
    options = subset.Options()
    # Keep the source advance, outlines, hints and embedded license notices.
    options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    options.drop_tables += ["MATH", "GSUB", "GPOS", "GDEF"]
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=[0x21B5])
    subsetter.subset(font)
    names = {
        1: "RHWP Paragraph Mark",
        3: "RHWPParagraphMark-Regular",
        4: "RHWP Paragraph Mark Regular",
        6: "RHWPParagraphMark-Regular",
    }
    for entry in font["name"].names:
        if entry.nameID in names:
            entry.string = names[entry.nameID].encode(entry.getEncoding())
    font.save(DESTINATION)


if __name__ == "__main__":
    main()
