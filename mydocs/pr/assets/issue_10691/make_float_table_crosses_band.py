"""#10691 재현 문서를 처음부터 만든다. 글은 모두 지어낸 것이다.

앞 글 7줄 뒤 [표 ONE(자리차지 · 문단 기준 · 세로 오프셋 4070) + 제목 글] 문단과, 표 TWO(자리차지 · 문단 기준)만
가진 빈 문단이 이어진다. 따로 적지 않으면 두 표 모두 겹침을 허용하지 않는다. TWO 는 ONE 의 띠보다 위에서 시작해 띠를 가로지른다.

- float-table-crosses-band-negative-offset.hwpx: TWO 의 세로 오프셋 -21116.
- float-table-crosses-band-zero-offset.hwpx: TWO 의 세로 오프셋 0.
- float-table-after-text-control.hwpx: ONE 의 조판 부호가 제목 글 뒤에 있는 대조군.
- float-tables-side-by-side.hwpx: 두 표가 가로로 떨어져 있다(ONE 0..20000, TWO 22000..42000).
- float-table-crosses-band-first-allows-overlap.hwpx: ONE 만 겹침 허용.
- float-table-crosses-band-not-restricted.hwpx: TWO 만 «쪽 영역 안으로 제한» 을 껐다.
  위 셋은 TWO(높이 20000)가 앵커 자리에 남아 ONE 보다 먼저 끝나고, 뒤 글은 ONE 아래에서 시작한다.
- float-table-crosses-band-next-page.hwpx: TWO 높이 40000. ONE 아래 남은 자리(28597)에 다 들어가지 않는다.

뼈대(header · container)는 저장소의 공개 견본 samples/cell_negative_offset_stack/grid2x2.hwpx 를 빌린다.
쓰는 법: python3 make_float_table_crosses_band.py <rhwp 저장소> <출력 폴더>
"""
import os
import re
import sys
import zipfile

REPO, OUT = sys.argv[1], sys.argv[2]
SKELETON = os.path.join(REPO, "samples", "cell_negative_offset_stack", "grid2x2.hwpx")
os.makedirs(OUT, exist_ok=True)

with zipfile.ZipFile(SKELETON) as z:
    PARTS = [(i.filename, z.read(i.filename)) for i in z.infolist()]
BASE = dict(PARTS)["Contents/section0.xml"].decode("utf-8")
HEAD = BASE[: BASE.index("<hp:p ")]  # 이름공간 선언
SECPR = re.search(r"<hp:secPr .*?</hp:secPr><hp:ctrl><hp:colPr [^>]*/></hp:ctrl>", BASE, re.S).group(0)
WIDTH, HEIGHT = 42520, 65768  # 본문 폭 · 높이(HWPUNIT)
STAMP = (2026, 1, 1, 0, 0, 0)


def line(y, size=1000, gap=600, width=WIDTH, x=0):
    return (f'<hp:lineseg textpos="0" vertpos="{y}" vertsize="{size}" textheight="{size}" baseline="{size * 85 // 100}" '
            f'spacing="{gap}" horzpos="{x}" horzsize="{width}" flags="393216"/>')


class Section:
    """글 줄 하나짜리 문단을 위에서 아래로 쌓는다. y 는 다음 문단의 저장 줄 위치."""

    def __init__(self):
        self.paragraphs, self.y = [], 0

    def add(self, body, at=None, size=1000, gap=600, x=0, width=None):
        y = self.y if at is None else at
        self.paragraphs.append(
            f'<hp:p id="{len(self.paragraphs) + 1}" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0">'
            f'<hp:run charPrIDRef="0">{body}</hp:run><hp:linesegarray>'
            f'{line(y, size, gap, WIDTH - x if width is None else width, x)}</hp:linesegarray></hp:p>')
        self.y = y + size + gap

    def fill(self, count):
        self.add(SECPR + text("Filler line 1"))
        for i in range(2, count + 1):
            self.add(text(f"Filler line {i}"))


def text(s):
    return f"<hp:t>{s}</hp:t>"


def position(offset, x=0, allow_overlap=0, restricted=1):
    return (f'<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="{restricted}" allowOverlap="{allow_overlap}" holdAnchorAndSO="0" '
            f'vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="{offset % (1 << 32)}" horzOffset="{x}"/>')


def table(number, label, rows, width, height, offset, margin=0, split="CELL", x=0, allow_overlap=0, restricted=1):
    each = height // rows
    body = ""
    for r in range(rows):
        h = each if r + 1 < rows else height - each * (rows - 1)
        cell = (f'<hp:p id="{100 * number + r}" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0"><hp:run charPrIDRef="0">'
                f'{text(f"{label} row {r + 1}")}</hp:run><hp:linesegarray>{line(0, width=width - 1020)}</hp:linesegarray></hp:p>')
        body += ('<hp:tr><hp:tc name="" header="0" hasMargin="0" protect="0" editable="0" dirty="0" borderFillIDRef="3">'
                 '<hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="CENTER" linkListIDRef="0" linkListNextIDRef="0" '
                 f'textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0">{cell}</hp:subList><hp:cellAddr colAddr="0" rowAddr="{r}"/>'
                 f'<hp:cellSpan colSpan="1" rowSpan="1"/><hp:cellSz width="{width}" height="{h}"/>'
                 '<hp:cellMargin left="510" right="510" top="141" bottom="141"/></hp:tc></hp:tr>')
    return (f'<hp:tbl id="{700 + number}" zOrder="{10 + number}" numberingType="TABLE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" '
            f'dropcapstyle="None" pageBreak="{split}" repeatHeader="1" rowCnt="{rows}" colCnt="1" cellSpacing="0" borderFillIDRef="3" noAdjust="0">'
            f'<hp:sz width="{width}" widthRelTo="ABSOLUTE" height="{height}" heightRelTo="ABSOLUTE" protect="0"/>{position(offset, x, allow_overlap, restricted)}'
            f'<hp:outMargin left="{margin}" right="{margin}" top="{margin}" bottom="{margin}"/>'
            f'<hp:inMargin left="510" right="510" top="141" bottom="141"/>{body}</hp:tbl>')


def write(name, section):
    xml = HEAD + "".join(section.paragraphs) + "</hs:sec>"
    with zipfile.ZipFile(os.path.join(OUT, name + ".hwpx"), "w") as z:
        for part, data in PARTS:
            if part.startswith("BinData/"):
                continue
            if part == "Contents/section0.xml":
                data = xml.encode()
            elif part == "Contents/content.hpf":  # 뼈대의 그림 항목은 쓰지 않는다
                data = re.sub(r'<opf:item [^>]*BinData/image1[^>]*/>', "", data.decode()).encode()
            z.writestr(zipfile.ZipInfo(part, STAMP), data, zipfile.ZIP_STORED if part == "mimetype" else zipfile.ZIP_DEFLATED)


def document(name, offset=0, height=24886, table_first=True, beside=False, overlap=0, restricted=1, after=None):
    """after = 뒤 글의 저장 줄 위치. 주지 않으면 ONE 아래에 놓인 TWO 의 아래 끝이다."""
    s = Section()
    s.fill(7)
    width = 20000 if beside else WIDTH
    one = table(1, "ONE", 10, width, ONE_HEIGHT, ONE_OFFSET, allow_overlap=overlap)
    s.add(one + text("Heading with table ONE") if table_first else text("Heading with table ONE") + one)
    s.add(table(2, "TWO", 10, width, height, offset, x=22000 if beside else 0, restricted=restricted))
    s.add(text("After both tables"), at=ONE_BOTTOM + height if after is None else after)
    write(name, s)


LINE = 1600  # 10pt 줄과 간격
ONE_OFFSET, ONE_HEIGHT = 4070, 21901
ONE_BOTTOM = 7 * LINE + ONE_OFFSET + ONE_HEIGHT
document("float-table-crosses-band-negative-offset", offset=-21116)
document("float-table-crosses-band-zero-offset")
document("float-table-after-text-control", offset=-21116, table_first=False)
document("float-tables-side-by-side", height=20000, beside=True, after=ONE_BOTTOM)
document("float-table-crosses-band-first-allows-overlap", height=20000, overlap=1, after=ONE_BOTTOM)
document("float-table-crosses-band-not-restricted", height=20000, restricted=0, after=ONE_BOTTOM)
document("float-table-crosses-band-next-page", height=40000, after=ONE_BOTTOM)  # TWO 만 다음 쪽으로 간다
