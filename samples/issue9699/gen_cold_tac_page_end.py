#!/usr/bin/env python3
"""저장 줄 없는 문서의 「글자처럼 취급 + 글 앞으로」 표가 쪽 끝에 거의 꼭 맞을 때의 공개 재현물 (HWP5).

  python3 -I gen_cold_tac_page_end.py samples/issue8493/table_tail.hwp <출력.hwp> \\
      [--pre N] [--height HU] [--margin HU] [--host-spaces N] [--wrap infront|topbottom]

바탕: samples/issue8493/table_tail.hwp (한/글 2022 저장, 문단 모양 0 = 줄간격 160%, 글자 모양 1 = 10pt).
BodyText/Section0 을 다음 순서로 다시 짠다. 레코드 바이트는 바탕의 같은 종류 레코드를 복사해 글자 수·
컨트롤 속성·크기 칸만 고친다(실문서 내용 없음).
  문단 0  바탕 문단 0 그대로(구역 정의·단 정의).
  PRE     바탕의 한 줄 문단 「PRE nn」 N 개(표 위 흐름 높이를 정한다).
  host    표 컨트롤 뒤에 공백 --host-spaces 개를 둔 문단. 표는 3행 1열(폭 --width, 기본 45000HU), 글자처럼 취급(attr bit0),
          본문과의 배치 --wrap(기본 글 앞으로), 바깥 여백 위·아래·왼·오른 --margin(기본 284HU = 1mm),
          쪽 경계 나눔 --page-break(기본 나누지 않음), 선언 높이 --height(행 높이는 HEAD 1800 · BODY 나머지 · FOOT 1800).
          BODY 행 둘째 문단에 1행 1열 글자처럼 취급 중첩 표(--no-nested 로 뺀다).
  END     「END」 한 줄 문단.
  모든 PARA_LINE_SEG 를 두지 않는다(PARA_HEADER 줄 수 0, 저장 줄 없는 문서 = 한/글이 열 때 다시 조판).
판별 축: 표 높이 + 바깥 여백(위+아래)은 남은 자리에 들어가지만, 여백을 한 번 더 세면 넘치는 높이.
  기본 --pre 47 에서 남은 자리 = 본문 높이 − PRE 47 줄. sweep 은 --height 만 바꿔 여러 개 만든다.
필요: olefile. 스트림 맞춤은 samples/issue9440/gen_cold_cell_row.py 와 같다.
"""
import argparse, shutil, struct, zlib
import olefile

PARA_HEADER, PARA_TEXT, PARA_CHAR_SHAPE, PARA_LINE_SEG, CTRL_HEADER, LIST_HEADER, TABLE = 66, 67, 68, 69, 71, 72, 77
WRAP = {'square': 0, 'topbottom': 1, 'behind': 2, 'infront': 3}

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

def groups(recs, level):
    out = []
    for r in recs:
        if r[0] == PARA_HEADER and r[1] == level: out.append([r])
        elif out: out[-1].append(r)
    return out

class Inst:
    n = 0x3000
    @classmethod
    def next(cls):
        cls.n += 1; return cls.n

def make_para(level, ph_tpl, cs_tpl, text, last):
    body = (text.encode('utf-16-le') if text else b'') + b'\r\x00'
    h = bytearray(ph_tpl)
    struct.pack_into('<I', h, 0, (len(body) // 2) | (0x8000_0000 if last else 0))
    struct.pack_into('<I', h, 4, 0)
    struct.pack_into('<H', h, 16, 0)
    struct.pack_into('<I', h, 18, Inst.next())
    out = [[PARA_HEADER, level, h]]
    if text: out.append([PARA_TEXT, level + 1, bytearray(body)])
    out.append([PARA_CHAR_SHAPE, level + 1, bytearray(cs_tpl)])
    return out

def nested_table(level, ph_tpl, cs_tpl, ctrl_chars, ctrl_tpl, table_tpl, lh_tpl, c_ph, c_cs, mask, last):
    """칸 문단 하나에 1행 1열 글자처럼 취급 표(높이 2400HU)를 담는다."""
    h = bytearray(ph_tpl)
    body = ctrl_chars + b'\r\x00'
    struct.pack_into('<I', h, 0, (len(body) // 2) | (0x8000_0000 if last else 0))
    struct.pack_into('<I', h, 4, mask)
    struct.pack_into('<H', h, 16, 0)
    struct.pack_into('<I', h, 18, Inst.next())
    ctrl = bytearray(ctrl_tpl)
    attr = struct.unpack_from('<I', ctrl, 4)[0]
    struct.pack_into('<I', ctrl, 4, (attr & ~(0x7 << 21)) | (WRAP['topbottom'] << 21) | 1)
    struct.pack_into('<I', ctrl, 16, 20000)
    struct.pack_into('<I', ctrl, 20, 2400)
    struct.pack_into('<hhhh', ctrl, 28, 0, 0, 0, 0)
    t = bytearray(table_tpl)
    head = bytes(t[:4]) + struct.pack('<HH', 1, 1) + bytes(t[8:18])
    t = bytearray(head + struct.pack('<H', 1) + bytes(t[-4:]))
    lh = bytearray(lh_tpl)
    struct.pack_into('<H', lh, 0, 1)
    struct.pack_into('<HH', lh, 8, 0, 0)
    struct.pack_into('<I', lh, 16, 20000)
    struct.pack_into('<I', lh, 20, 2400)
    out = [[PARA_HEADER, level, h], [PARA_TEXT, level + 1, bytearray(body)],
           [PARA_CHAR_SHAPE, level + 1, bytearray(cs_tpl)], [CTRL_HEADER, level + 1, ctrl],
           [TABLE, level + 2, t], [LIST_HEADER, level + 2, lh]]
    return out + make_para(level + 2, c_ph, c_cs, 'NESTED', True)

def build(plain, a):
    recs = records(plain)
    top = groups(recs, 0)
    first = [r for r in top[0] if not (r[0] == PARA_LINE_SEG and r[1] == 1)]
    struct.pack_into('<H', first[0][2], 16, 0)
    first[0][2][3] &= 0x7F  # 마지막 문단 표시 해제
    pre = top[1]
    body_ph, body_cs = pre[0][2], next(r[2] for r in pre if r[0] == PARA_CHAR_SHAPE)
    host = next(g for g in top if any(r[0] == CTRL_HEADER and r[2][0:4] == b' lbt' for r in g))
    h_ph = bytearray(host[0][2]); struct.pack_into('<H', h_ph, 16, 0)
    h_ph[3] &= 0x7F
    h_text = bytearray(next(r for r in host if r[0] == PARA_TEXT)[2])
    h_cs = next(r for r in host if r[0] == PARA_CHAR_SHAPE)
    k = bytes(h_text).find(b'\x0b\x00 lbt')
    assert k >= 0
    # 표 컨트롤 글자(8 글자) 뒤에 공백을 끼운다.
    ctrl_end = k + 16
    h_text = h_text[:ctrl_end] + (' ' * a.host_spaces).encode('utf-16-le') + h_text[ctrl_end:]
    struct.pack_into('<I', h_ph, 0, len(h_text) // 2)
    ctrl = bytearray(next(r for r in host if r[0] == CTRL_HEADER)[2])
    attr = struct.unpack_from('<I', ctrl, 4)[0]
    attr = (attr & ~(0x7 << 21)) | (WRAP[a.wrap] << 21) | 1
    struct.pack_into('<I', ctrl, 4, attr)
    struct.pack_into('<I', ctrl, 16, a.width)
    struct.pack_into('<I', ctrl, 20, a.height)
    struct.pack_into('<hhhh', ctrl, 28, a.margin, a.margin, a.margin, a.margin)
    table = bytearray(next(r for r in host if r[0] == TABLE)[2])
    lh_tpl = next(r for r in host if r[0] == LIST_HEADER)[2]
    cell_groups = groups([r for r in host if r[1] >= 2 and r[0] != TABLE and r[0] != LIST_HEADER], 2)
    c_ph = cell_groups[0][0][2]; c_cs = next(r[2] for r in cell_groups[0] if r[0] == PARA_CHAR_SHAPE)
    body_h = a.height - 3600
    body = [f'BODY {n + 1:02d}' for n in range(a.body_lines)]
    if a.nested:
        body.insert(1, 'NESTED')
    rows = [(1800, ['HEAD']), (body_h, body), (1800, ['FOOT'])]
    mask = struct.unpack_from('<I', host[0][2], 4)[0]
    nested_args = (bytes(h_text[k:k + 16]), bytes(ctrl), bytes(table), lh_tpl, c_ph, c_cs, mask)
    t_attr = (struct.unpack_from('<I', table, 0)[0] & ~0x3) | {'none': 0, 'cell': 1, 'row': 2}[a.page_break]
    head = struct.pack('<I', t_attr) + struct.pack('<HH', len(rows), 1) + bytes(table[8:18])
    new_table = bytearray(head + struct.pack('<H', 1) * len(rows) + bytes(table[-4:]))
    out = [r for r in first]
    out += make_para(0, body_ph, body_cs, 'TITLE', False)
    for n in range(a.pre):
        out += make_para(0, body_ph, body_cs, f'PRE {n + 1:02d}', False)
    out += [[PARA_HEADER, 0, h_ph], [PARA_TEXT, 1, h_text], h_cs, [CTRL_HEADER, 1, ctrl], [TABLE, 2, new_table]]
    for ri, (hh, paras) in enumerate(rows):
        lh = bytearray(lh_tpl)
        struct.pack_into('<H', lh, 0, len(paras))
        struct.pack_into('<HH', lh, 8, 0, ri)
        struct.pack_into('<I', lh, 16, a.width)
        struct.pack_into('<I', lh, 20, hh)
        out.append([LIST_HEADER, 2, lh])
        for pi, text in enumerate(paras):
            if text == 'NESTED' and ri == 1:
                out += nested_table(2, c_ph, c_cs, *nested_args, pi == len(paras) - 1)
            else:
                out += make_para(2, c_ph, c_cs, text, pi == len(paras) - 1)
    out += make_para(0, body_ph, body_cs, 'END', True)
    return serialize(out)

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

ap = argparse.ArgumentParser()
ap.add_argument('src'); ap.add_argument('out')
ap.add_argument('--pre', type=int, default=0)
ap.add_argument('--height', type=int, default=70000)
ap.add_argument('--width', type=int, default=45000)
ap.add_argument('--margin', type=int, default=284)
ap.add_argument('--host-spaces', type=int, default=3)
ap.add_argument('--body-lines', type=int, default=4)
ap.add_argument('--page-break', choices=('none', 'cell', 'row'), default='none')
ap.add_argument('--no-nested', dest='nested', action='store_false')
ap.add_argument('--wrap', choices=WRAP, default='infront')
a = ap.parse_args()
ole = olefile.OleFileIO(a.src)
assert struct.unpack_from('<I', ole.openstream('FileHeader').read(), 36)[0] & 1
raw = ole.openstream('BodyText/Section0').read(); ole.close()
new = fit(build(zlib.decompress(raw, -15), a), len(raw))
shutil.copyfile(a.src, a.out)
ole = olefile.OleFileIO(a.out, write_mode=True); ole.write_stream('BodyText/Section0', new); ole.close()
