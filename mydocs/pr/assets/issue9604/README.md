# 자리차지 중첩 표의 한컴 Print 기준

[flow 합성 입력](../../../../samples/stored-nested-content-flow/README.md)에서 첫 표는 자리를 차지한다. Top, Center, Bottom에서 같은 세 문구가 얼마나 이동하는지를 [기존 조판 회귀](../../../../tests/cases/stored_nested_content_flow.rs)의 자체 기하 계산과 독립적으로 대조할 수 있다. #7200에서 인쇄한 overlay는 배경 표이며 width는 재저장한 HWP다.

같은 Windows 한컴 2020 빌드 `11.0.0.9172`에서 세 파일을 각각 열어 Hancom PDF 드라이버로 한 쪽씩 인쇄했다. 세 출력 모두 360 × 600 pt 한 쪽이며 `Start`, `End`, `Second`가 각각 한 번씩 있다. [영수증](receipts.json)에 원본과 PDF의 저장소 경로, 두 SHA-256, 실제 job과 인쇄·다운로드 근거가 있다.

아래 좌표는 PDFium으로 읽은 글리프 경계의 **페이지 위쪽에서부터의 거리(pt)**다. 정렬을 바꿨을 때 세 문구가 함께 아래로 이동한다.

| 정렬 | Start | End | Second |
| --- | ---: | ---: | ---: |
| Top | 96.701 | 123.495 | 163.407 |
| Center | 110.618 | 137.532 | 177.324 |
| Bottom | 124.655 | 151.569 | 191.362 |

## 재현

저장소 루트에서 다음 명령으로 경로, 바이트, 독립 Print 기록을 대조한다. 2020 드라이버의 현행 입력·다운로드 기록을 읽는 감사기 버전은 [#9595](https://github.com/edwardkim/rhwp/pull/9595)에 있다.

```sh
python3 tools/oracle_public/audit_print_pairs.py --repo-root . \
  --receipts mydocs/pr/assets/issue9604/receipts.json --output output/flow-print-audit.json
```

PDF의 쪽 수, 문자열과 좌표는 `pypdfium2==5.13.0`에서 다음과 같이 읽었다.

```python
from pathlib import Path
import pypdfium2 as pdfium

for align in ("top", "center", "bottom"):
    path = Path(f"pdf/stored-nested-content-flow/flow-{align}-hwpx-2020.pdf")
    with pdfium.PdfDocument(path) as pdf:
        assert len(pdf) == 1
        page = pdf[0]
        text = page.get_textpage()
        values = []
        for label in ("Start", "End", "Second"):
            assert text.get_text_range().count(label) == 1
            offset, length = text.search(label).get_next()
            glyphs = [text.get_charbox(i) for i in range(offset, offset + length)]
            values.append(round(page.get_height() - max(box[3] for box in glyphs), 3))
        print(align, page.get_size(), values)
```

rhwp 비교에는 `rhwp export-render-tree samples/stored-nested-content-flow/flow-top.hwpx --compat 2022 -o output/flow-top`을 세 정렬에 반복한다. 각 `render_tree_001.json`의 해당 문자열 노드에서 `bbox.y`를 읽는다. 글리프 상단과 TextRun 상단의 정의가 다르므로 각 문자열의 Top 대비 변화량을 비교한다. PDF의 pt는 96/72를 곱해 96 DPI의 px로 환산한다.

대조에 사용한 rhwp CLI의 버전 표시는 `v0.9.1`, 실행물 SHA-256은 `6296d7fa2c370d2a291a232b92f53aac40395570639bf49a3f7242beaac1eec5`이다. Start의 rhwp 이동은 Center +18.7px, Bottom +37.4px였고, Print에서 읽은 이동은 +18.556px, +37.272px였다. Center·Bottom의 세 문구에 대한 상대 이동 차이의 최댓값은 0.145px 미만이었다. 이 관측은 이 세 입력의 세로 이동에 한정한다.
