#!/usr/bin/env python3
"""#2063 이어지는 표 조각 끝 여유 실험의 HWPX 입력을 만든다.

원천은 공개 샘플을 rhwp 로 내보낸 HWPX 다:

    rhwp export-hwpx samples/issue2063_huge_cellbreak_table.hwp <작업>/full.hwpx
    venv/bin/python make_inputs.py <작업>/full.hwpx <출력 폴더>

변형(ctrl·om0·vo0)은 원 표를 1,300행까지만 남긴다. 합성 문서는 머리행 3개와 데이터 행
70개를 복제한 표를 여러 개 만들고(표마다 새 쪽에서 시작), 데이터 행 높이와 표의 여백을 바꾼다.
각 합성 문서 옆에 표별 조건을 적은 `<이름>.cases.json` 을 남긴다.
"""
import json
import re
import sys
import zipfile
from pathlib import Path

SRC, OUT = Path(sys.argv[1]), Path(sys.argv[2])
DATA_ROWS = 70
H2 = list(range(1600, 1760, 8))
SYNTH = {
    # 바깥 아래 여백(HU) × 행 높이(HU)
    'synth': [dict(outer_bottom_hu=om, row_hu=h) for om, hs in (
        (141, (1500, 1517, 1533, 1550, 1567, 1583, 1600, 1623, 1650, 1677, 1700, 1733)),
        (0, (1500, 1533, 1567, 1600, 1650, 1700)),
        (566, (1500, 1533, 1567, 1600, 1650, 1700))) for h in hs],
    # 표 안 아래 여백(HU)
    'synth_im': [dict(outer_bottom_hu=141, row_hu=h, in_bottom_hu=im)
                 for im in (0, 400) for h in H2] + [
                 dict(outer_bottom_hu=141, row_hu=h, in_bottom_hu=141) for h in H2[::2]],
    # 바깥 위 여백(HU)
    'synth_ot': [dict(outer_bottom_hu=141, row_hu=h, outer_top_hu=ot) for ot in (0, 566) for h in H2],
    # 회귀 문서(samples/issue2063_continuation_bottom_reserve.hwpx)
    'reg': [dict(outer_bottom_hu=om, row_hu=h)
            for om, h in ((141, 1583), (141, 1700), (0, 1533), (566, 1567))],
}

section = zipfile.ZipFile(SRC).read('Contents/section0.xml').decode('utf-8')
tbl_start = section.find('<hp:tbl ')
para_start = section.rfind('<hp:p ', 0, tbl_start)
para_end = section.find('</hp:p>', section.find('</hp:tbl>', tbl_start)) + len('</hp:p>')
para = section[para_start:para_end]
ta, te = para.find('<hp:tbl '), para.find('</hp:tbl>') + len('</hp:tbl>')
table = para[ta:te]
tr = [m.start() for m in re.finditer('<hp:tr>', table)]


def write(name, xml):
    with zipfile.ZipFile(SRC) as zin, zipfile.ZipFile(OUT / f'{name}.hwpx', 'w', zipfile.ZIP_DEFLATED) as zout:
        for item in zin.infolist():
            data = xml.encode('utf-8') if item.filename == 'Contents/section0.xml' else zin.read(item.filename)
            zout.writestr(item, data)


def variants():
    end = section.find('</hp:tbl>', tbl_start)
    base = (section[:tbl_start + tr[1300]] + section[end:]).replace('rowCnt="5277"', 'rowCnt="1300"', 1)
    write('ctrl', base)
    write('om0', base.replace('<hp:outMargin left="141" right="141" top="141" bottom="141"/>',
                              '<hp:outMargin left="141" right="141" top="141" bottom="0"/>', 1))
    write('vo0', base.replace('vertOffset="140"', 'vertOffset="0"', 1))


def synthetic(name, cases):
    head = table[:tr[0]]
    rows = [table[tr[i]:tr[i + 1]] for i in range(3 + DATA_ROWS)]
    paras = []
    for i, case in enumerate(cases):
        data = [re.sub(r'(<hp:cellSz width="\d+" height=")\d+', rf'\g<1>{case["row_hu"]}', r)
                for r in rows[3:]]
        t = head.replace('rowCnt="5277"', f'rowCnt="{3 + DATA_ROWS}"', 1)
        t = re.sub(r'<hp:tbl id="\d+"', f'<hp:tbl id="{1900000000 + i}"', t, count=1)
        t = re.sub(r'(<hp:outMargin left="\d+" right="\d+" top="\d+" bottom=")\d+',
                   rf'\g<1>{case["outer_bottom_hu"]}', t, count=1)
        if 'outer_top_hu' in case:
            t = re.sub(r'(<hp:outMargin left="\d+" right="\d+" top=")\d+',
                       rf'\g<1>{case["outer_top_hu"]}', t, count=1)
        if 'in_bottom_hu' in case:
            t = re.sub(r'(<hp:inMargin left="\d+" right="\d+" top="\d+" bottom=")\d+',
                       rf'\g<1>{case["in_bottom_hu"]}', t, count=1)
        p = para[:ta] + t + ''.join(rows[:3]) + ''.join(data) + '</hp:tbl>' + para[te:]
        p = re.sub(r'<hp:p id="\d+"', f'<hp:p id="{90000 + i}"', p, count=1)
        if i:
            p = p.replace('pageBreak="0"', 'pageBreak="1"', 1)
        paras.append(p)
    write(name, section[:para_start] + ''.join(paras) + section[para_end:])
    (OUT / f'{name}.cases.json').write_text(
        json.dumps([dict(table=i, **c) for i, c in enumerate(cases)], ensure_ascii=False, indent=1) + '\n')


OUT.mkdir(parents=True, exist_ok=True)
variants()
for name, cases in SYNTH.items():
    synthetic(name, cases)
