"""그림을 보존한 #8236 원본에서 제목 표의 아래 여백 대조군을 생성한다."""

import argparse
from copy import copy
from pathlib import Path
import re
from zipfile import ZipFile


SOURCE = Path(
    "mydocs/pr/assets/issue_8236/regulatory_sandbox/"
    "156492236-regulatory-sandbox-full.hwpx"
)
SECTION = "Contents/section0.xml"
TITLE_TABLE_MARGIN = re.compile(
    rb'(<hp:tbl id="1872862252" [^>]+><hp:sz [^>]+/><hp:pos [^>]+/>'
    rb'<hp:outMargin [^>]*bottom=")141("/>)'
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=Path("output/issue_8236-margin-controls"))
    options = parser.parse_args()
    options.out.mkdir(parents=True, exist_ok=True)

    with ZipFile(SOURCE) as source:
        section = source.read(SECTION)
        for delta in (750, 1500):
            updated, count = TITLE_TABLE_MARGIN.subn(
                lambda match: match[1] + str(141 + delta).encode() + match[2], section
            )
            if count != 1:
                raise SystemExit("원본 제목 표의 아래 여백을 한 번만 수정해야 합니다.")
            target = options.out / f"sandbox-full-margin{delta}.hwpx"
            with ZipFile(target, "w") as output:
                for entry in source.infolist():
                    content = updated if entry.filename == SECTION else source.read(entry)
                    output.writestr(copy(entry), content)
            print(target)


if __name__ == "__main__":
    main()
