from pathlib import Path
from zipfile import ZipFile
import re

source = Path('samples/issue10678/leading-space-box.hwpx')
target = Path('samples/issue10684/multiline-inline-box.hwpx')
cases = iter([(2005, ' XX'), (1440, ' XYZ'), (1441, ' XYZ')])

def change_box(match):
    try:
        width, text = next(cases)
    except StopIteration:
        return match.group()
    box = match.group()
    box = box.replace('width="1356"', f'width="{width}"')
    box = box.replace('lastWidth="1356"', f'lastWidth="{width}"')
    box = box.replace('centerX="678"', f'centerX="{width // 2}"')
    box = box.replace('x="1356"', f'x="{width}"')
    return re.sub(r'<hp:t>[^<]*</hp:t>', f'<hp:t>{text}</hp:t>', box, count=1)

with ZipFile(source) as original, ZipFile(target, 'w') as output:
    for info in original.infolist():
        contents = original.read(info.filename)
        if info.filename == 'Contents/section0.xml':
            contents = re.sub(r'<hp:rect\b.*?</hp:rect>', change_box,
                              contents.decode('utf-8'), flags=re.S).encode('utf-8')
        output.writestr(info, contents)
