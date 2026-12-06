# 셀 정렬·본문 줄 간격·어울림 표의 한컴 인쇄 기준

[합성 문서](../../../../samples/stored-nested-content-flow/README.md)를 Windows 한컴 2020 빌드 `11.0.0.9172`에서 각각 열고 Hancom PDF 드라이버에서 1면 인쇄했다. 19개 원본과 [인쇄 기록](receipts.json)의 원본 해시, 다운로드 바이트와 PDF 해시, job별 1쪽을 대조했다. PDFium으로 확인한 모든 페이지의 크기는 360 × 600 pt다. 12개 셀 입력은 저장 앵커 두 종류와 HWP5 계보 마커 유무를 정렬 세 종류와 조합한다. 본문 4개는 선행 줄 간격과 계보 마커를 조합하며, 어울림 표는 정렬 세 종류다.

[기존 회귀 검사](../../../../tests/cases/stored_nested_content_flow.rs)에서 `nested_cell_alignment_uses_the_sequential_anchor_when_stored_positions_reset`은 바깥 표의 여유 높이를 기준으로 첫 문단 이동량을 계산한다. `preceding_negative_spacing_is_not_used_as_the_inline_table_host_spacing`은 Footer가 표 아래에 남는지 검사한다. `nested_alignment_uses_rewrapped_text_and_actual_float_flow`는 첫 문단의 이동량을 검사한다. 아래 값은 같은 문구의 두 입력 간 세로 이동량이며, 위 세 검사를 독립 출력과 대조할 때 쓴다.

| 입력과 변경 | 문구 | 한컴 PDF 글리프 이동 (96 DPI px) | rhwp TextRun 이동 (96 DPI px) |
| --- | --- | ---: | ---: |
| 셀, Top → Center (4조합 공통) | Start / End | +45.271 / +45.431 | +45.4 / +45.4 |
| 셀, Top → Bottom (4조합 공통) | Start / End | +90.541 / +90.701 | +90.7 / +90.7 |
| 본문, 선행 줄 간격 −600 → 0 HWPUNIT (2조합 공통) | Inside / Footer | 0 / 0 | +8.0 / +8.0 |
| 어울림 표, Top → Center | Start / End / Second | +34.232 / +34.392 / +34.393 | +38.7 / +38.7 / +38.6 |
| 어울림 표, Top → Bottom | Start / End / Second | +68.625 / +68.785 / +68.787 | +77.4 / +77.4 / +77.3 |

본문 네 인쇄물에서 Heading, Inside, Footer의 글리프 상단은 각각 96.620, 168.725, 239.871 pt였다. 선행 줄 간격을 바꿀 때 rhwp의 Heading은 같은 위치에 머물렀다. 어울림 표에서 Start의 Top → Bottom 이동 차이는 8.775px다. 셀 입력에서는 상대 이동 차이가 모두 0.16px 미만이었다. 비교한 rhwp CLI의 버전 표시는 `v0.9.1`, 실행물 SHA-256은 `6296d7fa2c370d2a291a232b92f53aac40395570639bf49a3f7242beaac1eec5`다. 이 실행물의 소스 커밋은 확인되지 않았다.

## 재현

저장소 루트에서 [#9595](https://github.com/edwardkim/rhwp/pull/9595)의 현행 2020 드라이버 계약을 지원하는 감사기로 19개 원본·PDF와 영수증을 대조한다.

```sh
python3 tools/oracle_public/audit_print_pairs.py --repo-root . \
  --receipts mydocs/pr/assets/issue9608/receipts.json --output output/issue9608-audit.json
```

다음 명령은 PDFium에서 각 문구의 글리프 상단을 읽는다. 좌표 원점은 페이지 왼쪽 위이며 단위는 pt다.

```sh
python3 - <<'PY'
import json
from pathlib import Path
import pypdfium2 as pdfium

rows = json.loads(Path("mydocs/pr/assets/issue9608/receipts.json").read_bytes())["cases"]
for row in rows:
    name = Path(row["input"]).stem
    labels = ["Heading", "Inside", "Footer"] if "body" in name else ["Start", "End"]
    if name.startswith("square-"):
        labels.append("Second")
    with pdfium.PdfDocument(row["pdf"]) as doc:
        assert len(doc) == 1
        page = doc[0]
        text = page.get_textpage()
        positions = {}
        for label in labels:
            assert text.get_text_range().count(label) == 1
            offset, length = text.search(label).get_next()
            top = max(text.get_charbox(i)[3] for i in range(offset, offset + length))
            positions[label] = round(page.get_height() - top, 3)
        print(name, positions)
PY
```

rhwp의 해당 입력은 `rhwp export-render-tree samples/stored-nested-content-flow/body-0.hwpx --compat 2022 -o output/body-0`과 같은 방법으로 내보낸다. `render_tree_001.json`에서 문자열이 같은 `TextRun`의 `bbox.y`를 읽는다. 각 출력에서 동일 문구의 높이 차이를 먼저 구하고, PDF 값에 96/72를 곱해 비교한다. PDF 글리프 상단과 TextRun 상단은 서로 다른 기준점을 쓴다.
