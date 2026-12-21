"""#10465 재현 문서를 처음부터 만든다. 글은 모두 지어낸 것이다.

한 문단에 제목 글 → 줄 나눔 → 글자처럼 취급 표(5×5)가 있고, 저장 줄(LINE_SEG)은 제목 줄과
표 줄 두 개다. 표의 세로 오프셋만 다른 두 파일을 만든다.

- tac-table-text-host-offset-206.hwpx: vertOffset 206 HU(재현)
- tac-table-text-host-offset-0.hwpx: vertOffset 0(대조군)

그림 파일 자리는 단색 BMP 로 채운다(Pillow). 뼈대(header · container)는 저장소의 공개 견본 samples/cell_negative_offset_stack/grid2x2.hwpx 를 빌린다.
쓰는 법: python3 make_tac_table_offset.py <rhwp 저장소> <출력 폴더>
"""
import io
import os
import re
import sys
import zipfile

from PIL import Image, ImageDraw

REPO, OUT = sys.argv[1], sys.argv[2]
SKELETON = os.path.join(REPO, "samples", "cell_negative_offset_stack", "grid2x2.hwpx")
os.makedirs(OUT, exist_ok=True)

with zipfile.ZipFile(SKELETON) as z:
    PARTS = [(i.filename, z.read(i.filename)) for i in z.infolist()]
BASE = dict(PARTS)["Contents/section0.xml"].decode("utf-8")
HEAD = BASE[: BASE.index("<hp:p ")]  # 이름공간 선언
SECPR = re.search(r"<hp:secPr .*?</hp:secPr><hp:ctrl><hp:colPr [^>]*/></hp:ctrl>", BASE, re.S).group(0)
WIDTH = 42520  # 본문 폭(HWPUNIT)


def seg(textpos, vertpos, size, width=WIDTH, spacing=600, flags=393216):
    return (f'<hp:lineseg textpos="{textpos}" vertpos="{vertpos}" vertsize="{size}" textheight="{size}" '
            f'baseline="{size * 85 // 100}" spacing="{spacing}" horzpos="0" horzsize="{width}" flags="{flags}"/>')


def para(pid, body, segs):
    return (f'<hp:p id="{pid}" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0">'
            f'<hp:run charPrIDRef="0">{body}</hp:run><hp:linesegarray>{"".join(segs)}</hp:linesegarray></hp:p>')


def t(s):
    return f"<hp:t>{s}</hp:t>"


def cell(col, row, width, height, paras, valign="CENTER"):
    return ('<hp:tc name="" header="0" hasMargin="0" protect="0" editable="0" dirty="0" borderFillIDRef="3">'
            f'<hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="{valign}" linkListIDRef="0" '
            f'linkListNextIDRef="0" textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0">{"".join(paras)}</hp:subList>'
            f'<hp:cellAddr colAddr="{col}" rowAddr="{row}"/><hp:cellSpan colSpan="1" rowSpan="1"/>'
            f'<hp:cellSz width="{width}" height="{height}"/>'
            '<hp:cellMargin left="510" right="510" top="141" bottom="141"/></hp:tc>')


def table(tid, rows, width, height, tac, offset, margin=141):
    cols = rows[0].count("<hp:tc ")
    return (f'<hp:tbl id="{tid}" zOrder="1" numberingType="TABLE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" '
            f'dropcapstyle="None" pageBreak="CELL" repeatHeader="1" rowCnt="{len(rows)}" colCnt="{cols}" cellSpacing="0" '
            'borderFillIDRef="3" noAdjust="0">'
            f'<hp:sz width="{width}" widthRelTo="ABSOLUTE" height="{height}" heightRelTo="ABSOLUTE" protect="0"/>'
            f'<hp:pos treatAsChar="{tac}" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" '
            f'horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="{offset % (1 << 32)}" horzOffset="0"/>'
            f'<hp:outMargin left="{margin}" right="{margin}" top="{margin}" bottom="{margin}"/>'
            '<hp:inMargin left="510" right="510" top="141" bottom="141"/>'
            + "".join(f"<hp:tr>{r}</hp:tr>" for r in rows) + "</hp:tbl>")


def bmp():
    """뼈대의 BinData/image1.bmp 를 단색 그림으로 바꾼다(이 문서는 그림을 쓰지 않는다)."""
    im = Image.new("RGB", (120, 130), (70, 130, 180))
    ImageDraw.Draw(im).rectangle((0, 0, 119, 129), outline=(20, 40, 80), width=3)
    b = io.BytesIO()
    im.save(b, "BMP")
    return b.getvalue()


def write(name, paras):
    section = HEAD + "".join(paras) + "</hs:sec>"
    with zipfile.ZipFile(os.path.join(OUT, name + ".hwpx"), "w", zipfile.ZIP_DEFLATED) as z:
        for fn, data in PARTS:
            if fn == "Contents/section0.xml":
                data = section.encode("utf-8")
            elif fn == "BinData/image1.bmp":
                data = bmp()
            z.writestr(zipfile.ZipInfo(fn, (2026, 1, 1, 0, 0, 0)), data,
                       zipfile.ZIP_STORED if fn == "mimetype" else zipfile.ZIP_DEFLATED)
    print(name)


def tac_table(offset, lines_before=20):
    """제목 글 · 줄 나눔 · «글자처럼 취급» 표가 한 문단. 표에 세로 오프셋 값이 남아 있다."""
    out = [para(1, SECPR + t("Filler line 1"), [seg(0, 0, 1000)])]
    out += [para(i + 1, t(f"Filler line {i + 1}"), [seg(0, 1600 * i, 1000)]) for i in range(1, lines_before)]
    y, title, row_h, n = 1600 * lines_before, "Title line, then a table in the same paragraph", 4742, 5
    cw = 40045 // 5
    rows = ["".join(cell(c, r, cw, row_h, [para(500 + r * 5 + c, t(f"r{r + 1} c{c + 1}"), [seg(0, 0, 1000, cw - 1020)])])
                    for c in range(5)) for r in range(n)]
    h = row_h * n
    body = f"<hp:t>{title}<hp:lineBreak/></hp:t>" + table(700, rows, cw * 5, h, 1, offset)
    out.append(para(100, body, [seg(0, y, 1000), seg(len(title) + 1, y + 1600, h + 282, flags=1441792)]))
    out.append(para(101, t("Paragraph after the table"), [seg(0, y + 1600 + h + 282 + 600, 1000)]))
    write(f"tac-table-text-host-offset-{offset}", out)


for off in (206, 0):
    tac_table(off)
