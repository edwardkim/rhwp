"""#10693 재현 문서를 처음부터 만든다. 글은 모두 지어낸 것이고 그림은 단색이다.

앞 글 17줄 뒤에 글 문단 5개와 자리차지 그림 문단 하나가 오고, 그다음 문단의 표(자리차지 · 문단 기준 ·
세로 오프셋 -91)는 저장 첫 줄이 0 이라 새 쪽 맨 위에서 시작한다.

- square-wrap-then-next-page-table.hwpx: 글 문단 5개와 그림 문단이 어울림 그림 옆(가로 10812 HU 부터)에
  놓인다. 표 문단은 어울림 띠의 가로 위치와 맞지 않는 첫 문단이다.
- square-wrap-then-next-page-short-table.hwpx: 같은 문서에서 표 높이만 30000.
- no-square-wrap-next-page-table-control.hwpx: 어울림 그림만 없는 대조군. 글이 본문 전체 폭에 놓인다.

뼈대(header · container)는 저장소의 공개 견본 samples/cell_negative_offset_stack/grid2x2.hwpx 를 빌린다.
쓰는 법: python3 make_square_wrap_next_page_table.py <rhwp 저장소> <출력 폴더>   (Pillow 필요)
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


def position(offset, x=0, allow_overlap=0):
    return (f'<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="1" allowOverlap="{allow_overlap}" holdAnchorAndSO="0" '
            f'vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="{offset % (1 << 32)}" horzOffset="{x}"/>')


def picture(number, width, height, offset, wrap="TOP_AND_BOTTOM", allow_overlap=0, x=0):
    matrix = "".join(f'<hc:{k} e1="1" e2="0" e3="0" e4="0" e5="1" e6="0"/>' for k in ("transMatrix", "scaMatrix", "rotMatrix"))
    return (f'<hp:pic id="{800 + number}" zOrder="{number}" numberingType="PICTURE" textWrap="{wrap}" textFlow="BOTH_SIDES" lock="0" '
            f'dropcapstyle="None" href="" groupLevel="0" instid="{900 + number}" reverse="0"><hp:offset x="0" y="0"/>'
            f'<hp:orgSz width="{width}" height="{height}"/><hp:curSz width="{width}" height="{height}"/><hp:flip horizontal="0" vertical="0"/>'
            f'<hp:rotationInfo angle="0" centerX="{width // 2}" centerY="{height // 2}" rotateimage="1"/><hp:renderingInfo>{matrix}</hp:renderingInfo>'
            f'<hc:img binaryItemIDRef="image{number}" bright="0" contrast="0" effect="REAL_PIC" alpha="0"/>'
            f'<hp:imgRect><hc:pt0 x="0" y="0"/><hc:pt1 x="{width}" y="0"/><hc:pt2 x="{width}" y="{height}"/><hc:pt3 x="0" y="{height}"/></hp:imgRect>'
            f'<hp:imgClip left="0" right="{width}" top="0" bottom="{height}"/><hp:inMargin left="0" right="0" top="0" bottom="0"/>'
            f'<hp:imgDim dimwidth="{width}" dimheight="{height}"/><hp:effects/>'
            f'<hp:sz width="{width}" widthRelTo="ABSOLUTE" height="{height}" heightRelTo="ABSOLUTE" protect="0"/>{position(offset, x, allow_overlap)}'
            '<hp:outMargin left="0" right="0" top="0" bottom="0"/></hp:pic>')


def bitmap(number):
    image = Image.new("RGB", (240, 120), [(70, 130, 180), (200, 120, 60), (90, 160, 90)][number - 1])
    ImageDraw.Draw(image).rectangle((0, 0, 239, 119), outline=(20, 20, 20), width=4)
    out = io.BytesIO()
    image.save(out, "BMP")
    return out.getvalue()


def table(number, label, rows, width, height, offset, margin=0, split="CELL", x=0, allow_overlap=0):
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
            f'<hp:sz width="{width}" widthRelTo="ABSOLUTE" height="{height}" heightRelTo="ABSOLUTE" protect="0"/>{position(offset, x, allow_overlap)}'
            f'<hp:outMargin left="{margin}" right="{margin}" top="{margin}" bottom="{margin}"/>'
            f'<hp:inMargin left="510" right="510" top="141" bottom="141"/>{body}</hp:tbl>')


def write(name, section):
    xml = HEAD + "".join(section.paragraphs) + "</hs:sec>"
    used = sorted(set(map(int, re.findall(r'binaryItemIDRef="image(\d)"', xml))))
    with zipfile.ZipFile(os.path.join(OUT, name + ".hwpx"), "w") as z:
        def put(part, data):
            z.writestr(zipfile.ZipInfo(part, STAMP), data, zipfile.ZIP_STORED if part == "mimetype" else zipfile.ZIP_DEFLATED)
        for part, data in PARTS:
            if part.startswith("BinData/"):
                continue
            if part == "Contents/section0.xml":
                data = xml.encode()
            elif part == "Contents/content.hpf":
                item = re.search(r'<opf:item [^>]*BinData/image1[^>]*/>', data.decode()).group(0)
                data = data.decode().replace(item, "".join(item.replace("image1", f"image{k}") for k in used)).encode()
            put(part, data)
        for number in used:
            put(f"BinData/image{number}.bmp", bitmap(number))

SQUARE = 10812  # 어울림 그림 폭 = 옆 글의 가로 시작


def document(name, square=True, height=62981):
    s = Section()
    s.fill(17)
    beside = dict(size=1200, gap=720, x=SQUARE if square else 0)
    s.add((picture(1, SQUARE, 10419, 16, "SQUARE") if square else "") + text("Beside 1"), **beside)
    for i in range(2, 6):
        s.add(text(f"Beside {i}"), **beside)
    s.add(picture(2, WIDTH, 26205, 2244), **beside)
    # 저장 첫 줄 0 = 새 쪽 맨 위. 표 아래 빈 문단, 그 뒤 글은 남은 자리에 안 들어가면 다음 쪽으로 간다.
    s.add(table(1, "NEXT PAGE", 9, 41049, height, -91, margin=283, split="TABLE"), at=0, size=1200, gap=720, width=0)
    s.add("", at=height + 2 * 283, size=1200, gap=720)
    s.add(text("After table"), at=s.y if s.y + 1000 <= HEIGHT else 0)
    write(name, s)


document("square-wrap-then-next-page-table")
document("square-wrap-then-next-page-short-table", height=30000)
document("no-square-wrap-next-page-table-control", square=False)
