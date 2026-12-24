"""#10692 재현 문서를 처음부터 만든다. 글은 모두 지어낸 것이고 그림은 단색이다.

앞 글 28줄 뒤에 자리차지 그림(문단 기준 · 쪽 영역 안으로 제한 · 겹침 허용 안 함)을 가진 빈 문단이 온다. 그림은
1쪽에 남은 높이보다 커서 그림만 다음 쪽 맨 위로 넘어가고, 그림 사이 글과 뒤 글은 1쪽에 남는다.

- deferred-pictures-two.hwpx: 넘어가는 그림이 둘(높이 18517 · 20117). 사이에 글 3줄.
- deferred-pictures-three.hwpx: 넘어가는 그림이 셋(높이 18517 · 20117 · 15000).
- deferred-pictures-sum-over-page.hwpx: 두 그림(높이 40000 · 30000)의 합이 한 쪽을 넘는다.
- deferred-pictures-same-paragraph.hwpx: 두 그림(높이 22000 · 24000)이 한 문단에 있다.
- deferred-pictures-side-by-side.hwpx: 한 문단의 두 그림(폭 20000)이 가로로 떨어져 있다.
- deferred-pictures-allow-overlap.hwpx: 두 그림 모두 겹침 허용.
- deferred-pictures-first-allows-overlap.hwpx: 앞 그림만 겹침 허용.
- deferred-picture-one-control.hwpx: 넘어가는 그림이 하나인 대조군.

뼈대(header · container)는 저장소의 공개 견본 samples/cell_negative_offset_stack/grid2x2.hwpx 를 빌린다.
쓰는 법: python3 make_deferred_pictures.py <rhwp 저장소> <출력 폴더>   (Pillow 필요)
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


def position(offset, x=0, allow_overlap=0, restricted=1):
    return (f'<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="{restricted}" allowOverlap="{allow_overlap}" holdAnchorAndSO="0" '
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


def document(name, pictures, next_page_y, between=1, same_paragraph=False):
    """pictures = [picture(...)], next_page_y = 다음 쪽 첫 글의 저장 줄 위치."""
    s = Section()
    s.fill(28)
    if same_paragraph:
        s.add("".join(pictures))
    else:
        for i, item in enumerate(pictures, 1):
            s.add(item)
            for k in range(between if i < len(pictures) else 0):
                s.add(text(f"Between {i}-{k + 1}"))
    tail = 1
    while s.y + 1000 <= HEIGHT:
        s.add(text(f"Tail {tail}"))
        tail += 1
    s.y = next_page_y
    for i in range(1, 4):
        s.add(text(f"Next page {i}"))
    write(name, s)


ONE, TWO = (18517, 18635), (20117, 8389)  # (높이, 세로 오프셋)
document("deferred-pictures-two", [picture(1, WIDTH, *ONE), picture(2, WIDTH, *TWO)], 18517 + 20117, between=3)
document("deferred-pictures-three", [picture(1, WIDTH, *ONE), picture(2, WIDTH, 20117, 14000), picture(3, WIDTH, 15000, 12000)],
         18517 + 20117 + 15000)
document("deferred-pictures-sum-over-page", [picture(1, WIDTH, 40000, 0), picture(2, WIDTH, 30000, 0)], 40000, between=3)
document("deferred-pictures-same-paragraph", [picture(1, WIDTH, 22000, 0), picture(2, WIDTH, 24000, 0)], 22000 + 24000, same_paragraph=True)
document("deferred-pictures-side-by-side", [picture(1, 20000, 22000, 0), picture(2, 20000, 24000, 0, x=22000)], 24000, same_paragraph=True)
document("deferred-pictures-allow-overlap",
         [picture(1, WIDTH, *ONE, allow_overlap=1), picture(2, WIDTH, *TWO, allow_overlap=1)], 18517 + 20117, between=3)
document("deferred-pictures-first-allows-overlap",
         [picture(1, WIDTH, *ONE, allow_overlap=1), picture(2, WIDTH, *TWO)], 18517 + 20117, between=3)
document("deferred-picture-one-control", [picture(1, WIDTH, *ONE)], 18517)
