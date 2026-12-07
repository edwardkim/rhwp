#!/usr/bin/env python3
"""#9763 공개 합성 재현물 생성기 (한컴 저장본 레코드 편집, 섹터 배치 보존).

  python3 -I gen_issue9763_fixtures.py <repo> <출력 폴더>

바탕: samples/issue7840/1150200_youth_vision2030_application.hwp (공공 문서, 한컴 저장본, 압축,
COMPATIBLE_DOCUMENT 레코드 없음). DocInfo·BodyText/Section0·PrvText 세 스트림만 새로 쓰고,
OLE 섹터 배치와 다른 스트림은 바탕 그대로 둔다. 압축 스트림은 sync flush + 빈 deflate 블록으로
원래 길이에 맞춘다(samples/reg9428/gen_word_compat_pitch.py 와 같은 방식). 실문서 내용은 쓰지 않는다.

DocInfo 편집(레코드 수 그대로):
  글꼴  한글 2 = 맑은 고딕, 한글 3 = 함초롬바탕, 영문 2 = 맑은 고딕, 영문 3 = 함초롬바탕
  글자 모양  0 = 맑은 고딕 20pt, 1 = 굴림 10pt(바탕 그대로), 2 = 맑은 고딕 11pt,
             3 = 함초롬바탕 11pt, 5 = 굴림 13pt (모두 보통 굵기)
  문단 모양  1 = 양쪽 정렬, 비율 160%, 여백·간격 0 / 2 = 같은 조건, 비율 100%
모든 본문 문단과 셀 문단에 저장 줄(PARA_LINE_SEG)을 두지 않는다.

1) 어울림 표 세로 오프셋 (저장 줄 없는 빈 구역 첫 문단)
   문단 0  구역·단 정의 + 어울림 표(2행×2열, 행 3000HU, 문단 기준 위·왼쪽, 가로 오프셋 0,
           바깥 여백 141, 쪽 나눔 RowBreak). 글자 모양 5(굴림 13pt), 문단 모양 1(160%).
   문단 1  "END" (글자 모양 1, 문단 모양 1)
   square-offset-1799.hwp  세로 오프셋 1799HU (줄 높이 13pt×160% = 2080HU 보다 작다), 띠 600HU
   square-offset-2174.hwp  세로 오프셋 2174HU (줄 높이보다 크다), 띠 600HU
   square-offset-0.hwp     세로 오프셋 0, 띠 600HU (대조군)
   square-band-1450.hwp    세로 오프셋 0, 띠 1450HU (한/글 최소 줄 폭 1440HU 이상)
   (띠 = 단 폭 - 표 폭 - 바깥 여백 좌우)
2) 줄 높이 (저장 줄 없음, 호환 레코드 없음, 비율 100% 한 줄 문단)
   line-height-fonts.hwp  문단 0 구역·단 정의만(빈 문단) / 맑은 고딕 20pt 10줄 / 맑은 고딕 11pt 10줄 /
                          함초롬바탕 11pt 10줄 / "END"
필요: olefile.
"""
import os, shutil, struct, sys, zlib
import olefile

BASE = 'samples/issue7840/1150200_youth_vision2030_application.hwp'
PARA_HEADER, PARA_TEXT, PARA_CHAR_SHAPE, PARA_LINE_SEG, CTRL_HEADER, LIST_HEADER, TABLE = 66, 67, 68, 69, 71, 72, 77
FACE_NAME, CHAR_SHAPE, PARA_SHAPE = 19, 21, 25
COLUMN_HU = 59528 - 5669 - 5669          # 바탕 쪽 여백 좌우 20mm
OUTER = 141
ROW_HU = 3000
CS_MALGUN20, CS_GULIM10, CS_MALGUN11, CS_HCR11, CS_GULIM13 = 0, 1, 2, 3, 5
PS_160, PS_100 = 1, 2


def records(buf):
    pos, out = 0, []
    while pos + 4 <= len(buf):
        h = struct.unpack_from('<I', buf, pos)[0]
        tag, level, size, hdr = h & 0x3FF, (h >> 10) & 0x3FF, h >> 20, 4
        if size == 0xFFF:
            size = struct.unpack_from('<I', buf, pos + 4)[0]; hdr = 8
        out.append([tag, level, bytearray(buf[pos + hdr:pos + hdr + size])])
        pos += hdr + size
    assert pos == len(buf)
    return out


def serialize(recs):
    out = bytearray()
    for tag, level, data in recs:
        size = len(data)
        out += struct.pack('<I', tag | (level << 10) | (min(size, 0xFFF) << 20))
        if size >= 0xFFF: out += struct.pack('<I', size)
        out += data
    return bytes(out)


def empty_tail(k, final_fixed):
    bits = []
    for _ in range(k): bits += [0, 1, 0] + [0] * 7
    bits += [1, 1, 0] + [0] * 7 if final_fixed else [1, 0, 0]
    bits += [0] * (-len(bits) % 8)
    out = bytes(sum(b << i for i, b in enumerate(bits[j:j + 8])) for j in range(0, len(bits), 8))
    return out if final_fixed else out + b'\x00\x00\xff\xff'


def fit(plain, length):
    for level in range(9, 0, -1):
        c = zlib.compressobj(level, zlib.DEFLATED, -15)
        head = c.compress(plain) + c.flush(zlib.Z_SYNC_FLUSH)
        pad = length - len(head)
        for m in range(max(pad // 5, 0) + 1):
            for k in range(8):
                for final_fixed in (False, True):
                    data = head + b'\x00\x00\x00\xff\xff' * m + empty_tail(k, final_fixed)
                    if len(data) == length:
                        assert zlib.decompress(data, -15) == plain
                        return data
    raise SystemExit(f'원래 스트림 길이에 맞출 수 없다 (필요 {len(head)} / {length})')


# ---------- DocInfo ----------
def rename_face(data, name):
    attr = data[0]
    n = struct.unpack_from('<H', data, 1)[0]
    tail = data[3 + 2 * n:]
    enc = name.encode('utf-16-le')
    return bytearray(bytes([attr]) + struct.pack('<H', len(enc) // 2) + enc + tail)


def build_docinfo(plain):
    recs = records(plain)
    faces = [r for r in recs if r[0] == FACE_NAME]
    for idx, name in ((2, '맑은 고딕'), (3, '함초롬바탕'), (6, '맑은 고딕'), (7, '함초롬바탕')):
        faces[idx][2] = rename_face(faces[idx][2], name)
    shapes = [r for r in recs if r[0] == CHAR_SHAPE]
    for cs, face, size in ((CS_MALGUN20, 2, 2000), (CS_MALGUN11, 2, 1100), (CS_HCR11, 3, 1100),
                           (CS_GULIM13, 0, 1300), (CS_GULIM10, 0, 1000)):
        d = shapes[cs][2]
        struct.pack_into('<7H', d, 0, face, face, 0, 0, 0, 0, 0)
        struct.pack_into('<7B', d, 14, *([100] * 7))      # 장평
        struct.pack_into('<7b', d, 21, *([0] * 7))        # 자간
        struct.pack_into('<7B', d, 28, *([100] * 7))      # 상대 크기
        struct.pack_into('<7b', d, 35, *([0] * 7))        # 글자 위치
        struct.pack_into('<i', d, 42, size)
        struct.pack_into('<I', d, 46, 0)                  # 기울임·굵게 등 속성 없음
    paras = [r for r in recs if r[0] == PARA_SHAPE]
    for ps, ratio in ((PS_160, 160), (PS_100, 100)):
        d = paras[ps][2]
        struct.pack_into('<I', d, 0, 0x180)               # 양쪽 정렬, 비율(퍼센트) 줄 간격
        struct.pack_into('<5i', d, 4, 0, 0, 0, 0, 0)      # 왼쪽·오른쪽·들여쓰기·위·아래
        struct.pack_into('<i', d, 24, ratio)
    return serialize(recs)


# ---------- Section0 ----------
INST = [0x5000]
DIVIDE = [0]   # 구역 첫 문단만 구역·단 나누기(0x03)


def para_header(nchars, ctrl_mask, ps, cs_count, last):
    INST[0] += 1
    return bytearray(struct.pack('<IIHBBHHHI', nchars | (0x8000_0000 if last else 0), ctrl_mask,
                                 ps, 0, DIVIDE[0], cs_count, 0, 0, INST[0]))


def text_para(level, text, cs, ps, last):
    body = text.encode('utf-16-le') + b'\r\x00'
    out = [[PARA_HEADER, level, para_header(len(body) // 2, 0, ps, 1, last)]]
    if text:
        out.append([PARA_TEXT, level + 1, bytearray(body)])
    out.append([PARA_CHAR_SHAPE, level + 1, bytearray(struct.pack('<II', 0, cs))])
    return out


def ctrl_char(code, ctrl_id):
    return struct.pack('<H', code) + ctrl_id + b'\x00' * 8 + struct.pack('<H', code)


def table_records(voff, width):
    col = width // 2
    height = ROW_HU * 2
    INST[0] += 1
    attr = 0x080A2310   # 어울림, 문단 기준 위·왼쪽, 쪽 영역 안으로 제한, 크기 고정, 번호 종류 표
    hdr = b' lbt' + struct.pack('<IiiIIi4HI', attr, voff, 0, width, height, 0,
                                OUTER, OUTER, OUTER, OUTER, INST[0]) + b'\x00' * 4
    out = [[CTRL_HEADER, 1, bytearray(hdr)]]
    out.append([TABLE, 2, bytearray(struct.pack('<IHHH4H2HH', 0x04000006, 2, 2, 0,
                                                141, 141, 141, 141, 2, 2, 4))])
    n = 0
    for row in range(2):
        for c in range(2):
            n += 1
            lh = struct.pack('<IIHHHHII4HHI', 1, 0x20, c, row, 1, 1, col, ROW_HU,
                             141, 141, 141, 141, 4, col)
            out.append([LIST_HEADER, 2, bytearray(lh)])
            out += text_para(2, f'S{n}', CS_GULIM10, PS_160, True)
    return out


def section_head(plain):
    """바탕 문단 0 의 구역·단 정의 레코드(컨트롤 헤더와 하위 레코드)."""
    recs = records(plain)
    end = next(i for i, r in enumerate(recs) if i > 0 and r[0] == PARA_HEADER and r[1] == 0)
    ctrls = []
    for r in recs[:end]:
        if r[0] == CTRL_HEADER and r[1] == 1:
            ctrls.append([r])
        elif ctrls and r[1] >= 2:
            ctrls[-1].append(r)
    ids = [bytes(c[0][2][:4]) for c in ctrls]
    assert ids == [b'dces', b'dloc'], ids
    return ctrls


def first_para(head, cs, ps, table=None, last=False):
    text = ctrl_char(2, b'dces') + ctrl_char(2, b'dloc')
    mask = 1 << 2
    if table is not None:
        text += ctrl_char(11, b' lbt'); mask |= 1 << 11
    text += b'\r\x00'
    DIVIDE[0] = 0x03
    first = para_header(len(text) // 2, mask, ps, 1, last)
    DIVIDE[0] = 0
    out = [[PARA_HEADER, 0, first],
           [PARA_TEXT, 1, bytearray(text)],
           [PARA_CHAR_SHAPE, 1, bytearray(struct.pack('<II', 0, cs))]]
    for c in head:
        out += [list(r) for r in c]
    if table is not None:
        out += table
    return out


def square_section(head, voff, band):
    width = COLUMN_HU - 2 * OUTER - band
    recs = first_para(head, CS_GULIM13, PS_160, table_records(voff, width))
    recs += text_para(0, 'END', CS_GULIM10, PS_160, True)
    return serialize(recs)


def lines_section(head):
    recs = first_para(head, CS_GULIM10, PS_100)
    for cs, label in ((CS_MALGUN20, '맑은 이십'), (CS_MALGUN11, '맑은 십일'), (CS_HCR11, '함초롬 십일')):
        for n in range(10):
            recs += text_para(0, f'{label} 줄 {n + 1:02d}', cs, PS_100, False)
    recs += text_para(0, 'END', CS_GULIM10, PS_100, True)
    return serialize(recs)


def write(src, out, docinfo, section, prv_len):
    shutil.copyfile(src, out)
    ole = olefile.OleFileIO(out, write_mode=True)
    ole.write_stream('DocInfo', docinfo)
    ole.write_stream('BodyText/Section0', section)
    ole.write_stream('PrvText', ('END' + ' ' * (prv_len // 2 - 3)).encode('utf-16-le'))
    ole.close()


def main():
    repo, out_dir = sys.argv[1], sys.argv[2]
    src = os.path.join(repo, BASE)
    ole = olefile.OleFileIO(src)
    assert struct.unpack_from('<I', ole.openstream('FileHeader').read(), 36)[0] & 1
    raw_doc = ole.openstream('DocInfo').read()
    raw_sec = ole.openstream('BodyText/Section0').read()
    prv_len = len(ole.openstream('PrvText').read())
    ole.close()
    docinfo = fit(build_docinfo(zlib.decompress(raw_doc, -15)), len(raw_doc))
    head = section_head(zlib.decompress(raw_sec, -15))
    variants = {
        'square-offset-1799.hwp': square_section(head, 1799, 600),
        'square-offset-2174.hwp': square_section(head, 2174, 600),
        'square-offset-0.hwp': square_section(head, 0, 600),
        'square-band-1450.hwp': square_section(head, 0, 1450),
        'line-height-fonts.hwp': lines_section(head),
    }
    for name, plain in variants.items():
        write(src, os.path.join(out_dir, name), docinfo, fit(plain, len(raw_sec)), prv_len)
        print(name)


if __name__ == '__main__':
    main()
