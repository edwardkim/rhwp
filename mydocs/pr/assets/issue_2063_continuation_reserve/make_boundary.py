#!/usr/bin/env python3
"""#2063 이어지는 조각 끝 여유의 경계(100 HU) 고정용 합성 HWPX.

make_inputs.py 와 같은 원천(공개 샘플을 rhwp export-hwpx 한 full.hwpx)에서 머리행 3개·데이터 행 60개
표(셀 간격 0, 바깥 아래 여백 0, 데이터 행 1696 HU)를 둘 만들고 머리행 높이만 175·185 HU 늘린다.
이어지는 첫 쪽에서 마지막 행을 받은 뒤 남는 높이가 103·93 HU 가 된다. 표마다 새 쪽에서 시작한다.

    python3 make_boundary.py full.hwpx <출력 폴더>
"""
import json
import re
import sys
import zipfile
from pathlib import Path

SRC, OUT = Path(sys.argv[1]), Path(sys.argv[2])
DATA_ROWS = 60
H2 = list(range(1600, 1760, 4))
CASES = [dict(cell_spacing_hu=0, outer_bottom_hu=0, row_hu=1696, head_add_hu=d) for d in (175, 185)]

section = zipfile.ZipFile(SRC).read('Contents/section0.xml').decode('utf-8')
tbl_start = section.find('<hp:tbl ')
para_start = section.rfind('<hp:p ', 0, tbl_start)
para_end = section.find('</hp:p>', section.find('</hp:tbl>', tbl_start)) + len('</hp:p>')
para = section[para_start:para_end]
ta, te = para.find('<hp:tbl '), para.find('</hp:tbl>') + len('</hp:tbl>')
table = para[ta:te]
tr = [m.start() for m in re.finditer('<hp:tr>', table)]
head = table[:tr[0]]
rows = [table[tr[i]:tr[i + 1]] for i in range(3 + DATA_ROWS)]
row_count = re.search(r'rowCnt="(\d+)"', head).group(1)
assert 'cellSpacing="0"' in head, head[:400]

paras = []
for i, case in enumerate(CASES):
    data = [re.sub(r'(<hp:cellSz width="\d+" height=")\d+', rf'\g<1>{case["row_hu"]}', r) for r in rows[3:]]
    t = head.replace(f'rowCnt="{row_count}"', f'rowCnt="{3 + DATA_ROWS}"', 1)
    t = t.replace('cellSpacing="0"', f'cellSpacing="{case["cell_spacing_hu"]}"', 1)
    t = re.sub(r'<hp:tbl id="\d+"', f'<hp:tbl id="{1900000000 + i}"', t, count=1)
    t = re.sub(r'(<hp:outMargin left="\d+" right="\d+" top="\d+" bottom=")\d+',
               rf'\g<1>{case["outer_bottom_hu"]}', t, count=1)
    head_rows = list(rows[:3])
    head_rows[0] = re.sub(r'(<hp:cellSz width="\d+" height=")(\d+)',
                          lambda m: m.group(1) + str(int(m.group(2)) + case['head_add_hu']), head_rows[0])
    p = para[:ta] + t + ''.join(head_rows) + ''.join(data) + '</hp:tbl>' + para[te:]
    p = re.sub(r'<hp:p id="\d+"', f'<hp:p id="{90000 + i}"', p, count=1)
    if i:
        p = p.replace('pageBreak="0"', 'pageBreak="1"', 1)
    paras.append(p)

OUT.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(SRC) as zin, zipfile.ZipFile(OUT / 'boundary.hwpx', 'w', zipfile.ZIP_DEFLATED) as zout:
    for item in zin.infolist():
        data = (section[:para_start] + ''.join(paras) + section[para_end:]).encode('utf-8') \
            if item.filename == 'Contents/section0.xml' else zin.read(item.filename)
        zout.writestr(item, data)
(OUT / 'boundary.cases.json').write_text(
    json.dumps([dict(table=i, **c) for i, c in enumerate(CASES)], ensure_ascii=False, indent=1) + '\n')
print(len(CASES), 'tables')
