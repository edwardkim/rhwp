#!/usr/bin/env python3
"""HFT paint 전용 CFF 계약용 독립 사각형을 생성한다. 한컴 출력 표본이 아니다."""
from pathlib import Path
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen


def generate(*, supplement_ascii=False):
    builder = FontBuilder(1000, isTTF=False)
    characters = {0xAC00: 'uniAC00'}
    if supplement_ascii:
        characters.update({code: f'fallback_ascii_u{code:04X}' for code in (0x28, 0x2D)})
    builder.setupGlyphOrder(['.notdef', *characters.values()])
    builder.setupCharacterMap(characters)
    empty = T2CharStringPen(900, None)
    pen = T2CharStringPen(900, None)
    pen.moveTo((100, 0))
    pen.lineTo((400, 0))
    pen.lineTo((400, 700))
    pen.lineTo((100, 700))
    pen.closePath()
    builder.setupHorizontalMetrics({'.notdef': (900, 0), **dict.fromkeys(characters.values(), (900, 100))})
    builder.setupHorizontalHeader(ascent=800, descent=-200)
    builder.setupNameTable({
        'familyName': 'RHWP HFT Outline Fixture', 'styleName': 'Regular',
        'fullName': 'RHWP HFT Outline Fixture Regular',
        'uniqueFontIdentifier': 'RHWP-HFT-Outline-Fixture-1',
        'psName': 'RHWP-HFT-Outline-Fixture', 'version': 'Version 1.000',
    })
    builder.setupOS2(sTypoAscender=800, sTypoDescender=-200,
                     usWinAscent=800, usWinDescent=200)
    builder.setupPost()
    builder.setupCFF('RHWP-HFT-Outline-Fixture', {},
                     {'.notdef': empty.getCharString(),
                      **{name: pen.getCharString() for name in characters.values()}}, {})
    builder.font['head'].created = builder.font['head'].modified = 2082844800
    builder.font.recalcTimestamp = False
    filename = 'RHWPHftOutlineAscii.otf' if supplement_ascii else 'RHWPHftOutline.otf'
    destination = Path(__file__).resolve().parents[1] / 'tests/fixtures/fonts' / filename
    builder.save(destination)


def generate_jamo():
    from fontTools.ttLib import TTFont
    root = Path(__file__).resolve().parents[1] / 'tests/fixtures/fonts'
    with TTFont(root / 'RHWPHftOutline.otf', recalcTimestamp=False) as font:
        # 원래 face에도 옛자모가 있을 때 전용 face 선택을 덮어쓰는 결함을 검출한다.
        for table in font['cmap'].tables:
            if table.isUnicode():
                table.cmap[0xA960] = 'uniAC00'
        font.save(root / 'RHWPHftOutlineJamo.otf')


if __name__ == '__main__':
    import sys
    if '--jamo-only' not in sys.argv:
        generate()
        generate(supplement_ascii=True)
    generate_jamo()
