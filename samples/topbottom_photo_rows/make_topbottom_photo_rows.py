"""합성 재현물: 쪽을 넘는 사진 표에서 1쪽 끝에 남는 짧은 행(위아래 사진 칸 행의 온전한 행 예약 높이).

공개 샘플 test-image.hwpx(구역 정의·그림)와 issue3738/tac_sibling_shape_line_advance.hwpx(표·실선 테두리)를
조합한다. 저장 줄(linesegarray)은 모두 지운다(사진 표 생성계 문서처럼 저장 줄이 없는 문서).

표 하나(자리차지, 쪽나눔=셀 단위 나눔), 2칸.
  행 0..K-1 : 칸 0 "R{n}" 한 문단 / 칸 1 글자 없는 문단 하나에 문단 기준 위아래(TopAndBottom) 사진 한 장
              (글자처럼 취급 끔, 세로 오프셋 0, 겹침 허용 끔)
              칸 선언 높이 = 사진 높이 + 안 여백 위아래(141HU x 2) - --decl-short-hu
              (선언이 사진을 다 담지 못해 사진이 행을 키우는 칸)
  행 K      : 칸 0 "TAIL" / 칸 1 "TAIL" 한 줄 글 행(선언 높이 --tail-h-hu)
  행 K+1..  : 사진 행 --after-rows 개(표가 다음 쪽으로 이어지게 한다)
판별: TAIL 행이 1쪽 끝에 남는가, 2쪽 첫 행으로 넘어가는가.
  사진 행 하나의 그린 높이는 사진 + 안 여백이다. 자리 줄(400HU = 5.33px)을 사진 위에 쌓아 예약하면
  K 행에서 K x 5.33px 만큼 커져 TAIL 행이 넘어간다. 기본값은 1쪽 남는 자리가 TAIL 행보다 크고
  TAIL 행 + K x 5.33px 보다 작게 골랐다.
--hwp5 <rhwp 바이너리>: rhwp convert 로 HWP5 저장 뒤 OLE 스트림 이름 RhwpHwpxOrigin 을 같은 길이의
XhwpHwpxOrigin 으로 바꾼다(UTF-16LE 바이트 치환). 원본 HWP5 경로로 열려야 실문서와 같은 측정 경로를 탄다.
사용: make_topbottom_photo_rows.py <rhwp 저장소> <out.hwpx> [--hwp5 <rhwp>]
      [--rows 8 --pic-h-hu 7420 --decl-short-hu 228 --tail-h-hu 1131 --after-rows 3]
"""
import argparse
import re
import subprocess
import zipfile

PAD_HU = 141


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("repo")
    ap.add_argument("out")
    ap.add_argument("--rows", type=int, default=8)
    ap.add_argument("--pic-h-hu", type=int, default=7420)
    ap.add_argument("--pic-w-hu", type=int, default=8500)
    ap.add_argument("--decl-short-hu", type=int, default=228)
    ap.add_argument("--tail-h-hu", type=int, default=1131)
    ap.add_argument("--after-rows", type=int, default=3)
    ap.add_argument("--label-w-hu", type=int, default=6000)
    ap.add_argument("--photo-w-hu", type=int, default=9000)
    ap.add_argument("--hwp5", default="", help="rhwp 바이너리 경로(주면 같은 이름의 .hwp 도 만든다)")
    a = ap.parse_args()
    base = f"{a.repo}/samples/test-image.hwpx"
    tsrc = f"{a.repo}/samples/issue3738/tac_sibling_shape_line_advance.hwpx"
    z = zipfile.ZipFile(base)
    sec = z.read("Contents/section0.xml").decode("utf-8")
    header = z.read("Contents/header.xml").decode("utf-8")
    tsec = zipfile.ZipFile(tsrc).read("Contents/section0.xml").decode("utf-8")
    solid = re.search(r'<hh:borderFill id="2".*?</hh:borderFill>',
                      zipfile.ZipFile(tsrc).read("Contents/header.xml").decode("utf-8"), re.S).group(0)
    header = header.replace("</hh:borderFills>", solid.replace('id="2"', 'id="3"', 1) + "</hh:borderFills>")
    header = re.sub(r'(<hh:borderFills itemCnt=")(\d+)', lambda m: f"{m.group(1)}{int(m.group(2)) + 1}", header)
    tbl = re.search(r"<hp:tbl\b.*?</hp:tbl>", tsec, re.S).group(0)
    tc = re.search(r"<hp:tc\b.*?</hp:tc>", tbl, re.S).group(0)
    pic = re.search(r"<hp:pic\b.*?</hp:pic>", sec, re.S).group(0)
    pic = re.sub(r"<hp:shapeComment>.*?</hp:shapeComment>", "", pic, flags=re.S)

    def picture(pid, w, h):
        p = re.sub(r'id="\d+"', f'id="{pid}"', pic, count=1)
        p = re.sub(r'textWrap="[A-Z_]+"', 'textWrap="TOP_AND_BOTTOM"', p, count=1)
        p = re.sub(r'<hp:sz width="\d+" widthRelTo="ABSOLUTE" height="\d+"',
                   f'<hp:sz width="{w}" widthRelTo="ABSOLUTE" height="{h}"', p)
        p = re.sub(r'<hp:curSz width="\d+" height="\d+"/>', f'<hp:curSz width="{w}" height="{h}"/>', p)
        p = re.sub(r"<hp:pos [^>]*/>",
                   '<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="1" allowOverlap="0" '
                   'holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="PARA" vertAlign="TOP" horzAlign="LEFT" '
                   'vertOffset="0" horzOffset="0"/>', p)
        return p

    def para(pid, text="", objs=""):
        t = f"<hp:t>{text}</hp:t>" if text else ""
        return (f'<hp:p id="{pid}" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0">'
                f'<hp:run charPrIDRef="0">{objs}{t}</hp:run></hp:p>')

    photo_h = a.pic_h_hu + 2 * PAD_HU - a.decl_short_hu

    def cell(col, row, paras, width, height):
        c = re.sub(r"<hp:subList\b(.*?)>.*</hp:subList>",
                   lambda m: f"<hp:subList{m.group(1)}>{''.join(paras)}</hp:subList>", tc, flags=re.S)
        c = c.replace('borderFillIDRef="2"', 'borderFillIDRef="3"')
        c = re.sub(r'<hp:cellAddr colAddr="\d+" rowAddr="\d+"', f'<hp:cellAddr colAddr="{col}" rowAddr="{row}"', c)
        c = re.sub(r'<hp:cellSz width="\d+" height="\d+"', f'<hp:cellSz width="{width}" height="{height}"', c)
        return c

    def photo_row(r):
        return ("<hp:tr>"
                + cell(0, r, [para(1000 + r * 2, f"R{r}")], a.label_w_hu, photo_h)
                + cell(1, r, [para(1001 + r * 2, objs=picture(2000 + r, a.pic_w_hu, a.pic_h_hu))],
                       a.photo_w_hu, photo_h)
                + "</hp:tr>")

    tail = a.rows
    total = a.rows + 1 + a.after_rows
    rows = "".join(
        ("<hp:tr>"
         + cell(0, r, [para(1000 + r * 2, "TAIL")], a.label_w_hu, a.tail_h_hu)
         + cell(1, r, [para(1001 + r * 2, "TAIL")], a.photo_w_hu, a.tail_h_hu)
         + "</hp:tr>") if r == tail else photo_row(r)
        for r in range(total)
    )
    t = re.sub(r'id="\d+"', 'id="300"', tbl, count=1).replace('borderFillIDRef="2"', 'borderFillIDRef="3"')
    t = t.replace('colCnt="1"', 'colCnt="2"').replace('rowCnt="1"', f'rowCnt="{total}"')
    t = t.replace('treatAsChar="1"', 'treatAsChar="0"')
    t = re.sub(r'<hp:sz width="\d+"', f'<hp:sz width="{a.label_w_hu + a.photo_w_hu}"', t)
    t = re.sub(r'(<hp:sz [^>]*height=")\d+', rf"\g<1>{(total - 1) * photo_h + a.tail_h_hu}", t)
    t = re.sub(r"<hp:tr>.*</hp:tr>", lambda m: rows, t, flags=re.S)

    head = sec[:sec.index("<hp:p ")]
    first = sec[sec.index("<hp:p "):]
    prefix = first[:first.index("</hp:run>") + len("</hp:run>")]
    run = '<hp:run charPrIDRef="0">'
    body = head + prefix + run + t + "</hp:run></hp:p>" + \
        f'<hp:p id="2" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0">{run}<hp:t>END</hp:t></hp:run></hp:p></hs:sec>'
    body = re.sub(r"<hp:linesegarray>.*?</hp:linesegarray>", "", body, flags=re.S)
    with zipfile.ZipFile(base) as zin, zipfile.ZipFile(a.out, "w") as zout:
        for info in zin.infolist():
            if info.filename in ("META-INF/rhwp-hwp5-origin", "Preview/PrvImage.png"):
                continue
            data = {"Contents/section0.xml": body, "Contents/header.xml": header}.get(info.filename)
            data = data.encode("utf-8") if data is not None else zin.read(info.filename)
            if info.filename == "Preview/PrvText.txt":
                data = b""
            zout.writestr(info, data, compress_type=info.compress_type)
    print(a.out)
    if a.hwp5:
        hwp = re.sub(r"\.hwpx$", ".hwp", a.out)
        subprocess.run([a.hwp5, "convert", a.out, hwp], check=True, capture_output=True)
        raw = open(hwp, "rb").read()
        old, new = "RhwpHwpxOrigin".encode("utf-16-le"), "XhwpHwpxOrigin".encode("utf-16-le")
        if old in raw:
            open(hwp, "wb").write(raw.replace(old, new))
        print(hwp)


if __name__ == "__main__":
    main()
