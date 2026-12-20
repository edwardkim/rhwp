"""#10466 재현 문서를 처음부터 만든다. 글은 모두 지어낸 것이고 그림은 단색이다.

6×2 표의 오른쪽 칸 = [빈 문단 + 그림] + [글 문단]. 그림은 문단 기준 · 위 정렬 · 자리차지 ·
쪽 영역 안으로 제한(flowWithText=1)이고, 글 문단의 저장 줄 위치(vertpos=4008)는 그림 높이와 같다.
행마다 그림의 세로 오프셋만 다르다: 0 · -1 · -285 · -600 · 0 · -285 (HU).

- cell-picture-negative-offset-row-boundary.hwpx: 표가 4행 뒤에서 쪽을 넘는다(1쪽 4행 · 2쪽 2행).
  앞 글 19줄과 표 바깥 위 여백 500 HU 로 4행 뒤 남는 높이를 986 HU 로 맞췄다. 5행의 어떤 줄도
  (왼쪽 칸 한 줄 = 칸 위 여백 141 + 줄 1000 HU) 1쪽에 들어가지 않아 행 사이에서 나뉜다.
- cell-picture-negative-offset-table-across-pages.hwpx: 이슈 #10466 의 재현 파일(앞 글 18줄).
  5행이 쪽 경계에 걸린다.
- cell-picture-negative-offset-one-page-table.hwpx: 같은 표가 1쪽에 다 들어가는 대조군(앞 글 1줄).

그림 파일 자리는 단색 BMP 로 채운다(Pillow). 뼈대(header · container)는 저장소의 공개 견본
samples/cell_negative_offset_stack/grid2x2.hwpx 를 빌린다.
쓰는 법: python3 make_cell_picture_negative_offset.py <rhwp 저장소> <출력 폴더>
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


def table(tid, rows, width, height, margin_top=0):
    cols = rows[0].count("<hp:tc ")
    return (f'<hp:tbl id="{tid}" zOrder="1" numberingType="TABLE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" '
            f'dropcapstyle="None" pageBreak="CELL" repeatHeader="1" rowCnt="{len(rows)}" colCnt="{cols}" cellSpacing="0" '
            'borderFillIDRef="3" noAdjust="0">'
            f'<hp:sz width="{width}" widthRelTo="ABSOLUTE" height="{height}" heightRelTo="ABSOLUTE" protect="0"/>'
            '<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" '
            'horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="0" horzOffset="0"/>'
            f'<hp:outMargin left="0" right="0" top="{margin_top}" bottom="0"/>'
            '<hp:inMargin left="510" right="510" top="141" bottom="141"/>'
            + "".join(f"<hp:tr>{r}</hp:tr>" for r in rows) + "</hp:tbl>")


def picture(pid, width, height, offset):
    ident = '<hc:{0} e1="1" e2="0" e3="0" e4="0" e5="1" e6="0"/>'
    return (f'<hp:pic id="{pid}" zOrder="2" numberingType="PICTURE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" '
            f'dropcapstyle="None" href="" groupLevel="0" instid="{pid + 1}" reverse="0"><hp:offset x="0" y="0"/>'
            f'<hp:orgSz width="{width}" height="{height}"/><hp:curSz width="{width}" height="{height}"/>'
            f'<hp:flip horizontal="0" vertical="0"/><hp:rotationInfo angle="0" centerX="{width // 2}" centerY="{height // 2}" rotateimage="1"/>'
            f'<hp:renderingInfo>{ident.format("transMatrix")}{ident.format("scaMatrix")}{ident.format("rotMatrix")}</hp:renderingInfo>'
            '<hc:img binaryItemIDRef="image1" bright="0" contrast="0" effect="REAL_PIC" alpha="0"/>'
            f'<hp:imgRect><hc:pt0 x="0" y="0"/><hc:pt1 x="{width}" y="0"/><hc:pt2 x="{width}" y="{height}"/><hc:pt3 x="0" y="{height}"/></hp:imgRect>'
            f'<hp:imgClip left="0" right="{width}" top="0" bottom="{height}"/><hp:inMargin left="0" right="0" top="0" bottom="0"/>'
            f'<hp:imgDim dimwidth="{width}" dimheight="{height}"/><hp:effects/>'
            f'<hp:sz width="{width}" widthRelTo="ABSOLUTE" height="{height}" heightRelTo="ABSOLUTE" protect="0"/>'
            '<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" '
            f'horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="{offset % (1 << 32)}" horzOffset="641"/>'
            '<hp:outMargin left="0" right="0" top="0" bottom="0"/></hp:pic>')


def bmp():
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


def cell_picture_table(lead, name, margin_top=0):
    w, h, pic, lw = 41954, 8469, 4008, 10242
    offsets = [0, -1, -285, -600, 0, -285]
    rows = []
    for r, off in enumerate(offsets):
        left = cell(0, r, lw, h, [para(20 + r, t(f"offset {off}"), [seg(0, 0, 1000, lw - 1020)])])
        right = cell(1, r, w - lw, h, [
            para(40 + r, picture(800 + 10 * r, 3685, pic, off), [seg(0, 0, 1000, 0)]),
            para(60 + r, t(f"TEXT BELOW PICTURE {r + 1}"), [seg(0, pic, 1000, w - lw - 1020)]),
        ])
        rows.append(left + right)
    out = [para(1, SECPR + t("Filler line 1"), [seg(0, 0, 1000)])]
    out += [para(i + 1, t(f"Filler line {i + 1}"), [seg(0, 1600 * i, 1000)]) for i in range(1, lead)]
    out.append(para(100, table(702, rows, w, h * len(rows), margin_top), [seg(0, 1600 * lead, 1000, 0)]))
    out.append(para(101, t("Paragraph after the table"), [seg(0, 2 * h, 1000)]))
    write(name, out)


cell_picture_table(19, "cell-picture-negative-offset-row-boundary", margin_top=500)
cell_picture_table(18, "cell-picture-negative-offset-table-across-pages")
cell_picture_table(1, "cell-picture-negative-offset-one-page-table")
