# #7418 한컴 저장본 재개방 인쇄 대조

[공백 최소폭 회귀 검사](../../../../tests/cases/issue_7418_condense_new_word_needs_natural_fit.rs)는 생성 문서와 한컴에서 저장한 문서를 각각 읽는다. 기존 PDF는 앞선 세션의 인쇄본이다. 이번에는 `samples/issue7418/*-hancom-2024.hwpx` 저장본 11개를 각각 새 작업으로 열어 한 쪽씩 인쇄했다. 두 입력은 [생성기](../../../tech/investigations/issue-7418/probes)에 대응하는 합성 본문을 담고 있으며 파일 바이트는 서로 다르다. 측정한 각 저장본의 SHA-256은 [Print 영수증](receipts.json)에 있다.

한컴 2024 일반 인쇄 드라이버의 `hancom2024_pdf_driver_one_up`, method 0, 전처리 `none`을 사용했다. 각 작업의 시작 옵션과 성공 상태, 다운로드 기록 및 실제 PDF 바이트를 대조했다. 기존 PDF와 새 PDF는 서로 다른 경로에 있다.

두 인쇄본은 총 50쪽이며 각 대응 쪽의 용지 크기와 PDFium 추출 텍스트가 일치했다. 96 DPI에서 같은 좌표의 RGB 채널 하나 이상이 다르면 차이 1픽셀로 셌다. 45쪽은 일치했고 5쪽에서 차이가 관측됐다. 이 비교의 두 대상은 모두 한컴 인쇄본이다. 글꼴 또는 인쇄 환경이 차이에 얼마나 기여했는지는 확인되지 않았다.

| 저장본 | 기존 쪽수 | 재개방 쪽수 | 96 DPI RGB 차이 |
|---|---:|---:|---|
| `condense_break_synthetic-hancom-2024.hwpx` | 6 | 6 | 0 |
| `condense_bullet_synthetic-hancom-2024.hwpx` | 2 | 2 | 1쪽 244픽셀 |
| `condense_cell_synthetic-hancom-2024.hwpx` | 13 | 13 | 0 |
| `condense_leading_space_synthetic-hancom-2024.hwpx` | 1 | 1 | 0 |
| `condense_letter_spacing_m12-hancom-2024.hwpx` | 5 | 5 | 0 |
| `condense_letter_spacing_m20-hancom-2024.hwpx` | 5 | 5 | 0 |
| `condense_letter_spacing_m6-hancom-2024.hwpx` | 5 | 5 | 0 |
| `condense_letter_spacing_p10-hancom-2024.hwpx` | 6 | 6 | 0 |
| `condense_numbered_synthetic-hancom-2024.hwpx` | 2 | 2 | 0 |
| `list_marker_head_synthetic-hancom-2024.hwpx` | 4 | 4 | 1쪽 770픽셀, 2쪽 780픽셀, 3쪽 898픽셀, 4쪽 122픽셀 |
| `trailing_space_synthetic-hancom-2024.hwpx` | 1 | 1 | 0 |

[쪽별 대조 원장](comparison.json)에 두 PDF의 경로와 SHA-256, 각 쪽의 용지 크기·RGB 해시·텍스트 일치 여부·서로 다른 픽셀 수를 기록했다. 쪽별 RGB 해시는 pypdfium2 5.13.0의 `page.render(scale=96/72).to_pil().convert("RGB").tobytes()`를 SHA-256으로 계산했다. 텍스트는 `get_textpage().get_text_range()` 원문끼리 비교했다.

저장소 루트에서 다음 명령으로 현재 원본과 새 PDF의 SHA-256 및 실제 Print 증거를 다시 확인할 수 있다.

```sh
python3 tools/oracle_public/audit_print_pairs.py --repo-root . \
  --receipts mydocs/pr/assets/issue9602/receipts.json \
  --output output/issue9602-audit.json
```
