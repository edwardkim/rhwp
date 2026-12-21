# 좁은 셀의 시간대와 통지 순서

[문서 #1293](https://github.com/planet6897/rhwp-issue-docs/issues/1293)에서 보고한 두 법령 서식의 HWP 원본을 기준 커밋 `2edbfad2c8`에서 HWPX로 변환했다.
수정 뒤 같은 명령으로 다시 만든 HWPX는 각각 기준 변환본과 SHA-256이 같다. 저장된 글자는 처음부터 남아 있었고, 그 줄을 다시 그릴 때 내용이 잘렸다.

| 원본과 변환본 | 원본 출처 | 검사한 위치 |
|---|---|---|
| [hours.hwp](../../../../samples/docs1293/hours.hwp) · [HWPX](../../../../samples/docs1293/hours.hwpx) | 금강수계 물관리 및 주민지원 등에 관한 법률 시행규칙 별지 제8호서식, 측정결과 기록일지(17854707) | 1쪽 시간대 1~24의 각 숫자와 앞뒤 칸 |
| [insurance.hwp](../../../../samples/docs1293/insurance.hwp) · [HWPX](../../../../samples/docs1293/insurance.hwpx) | 고용보험법 시행규칙 별지 제1호의2서식, 별정직ㆍ임기제 공무원 고용보험 신청서(18132061) | 2쪽 소속기관(신청인)에 통지, ◀, 통지, 전산입력 순서 |

## 인쇄 기준과 원본 대조

[한글 2020 Print PDF 네 건](../../../../pdf/docs1293)은 1면씩 인쇄했다. 두 원본의 저장 제품에 맞춰 `--compat 2022`로 비교했다.
[HWPX 인쇄 영수증](print-receipts.json)의 두 입력은 전처리가 없으며 `audit_print_pairs.py`의 verified 판정을 받았다.
[HWP 보조 인쇄 기록](hwp-print-details.json)은 인쇄 서비스의 `scripts_disabled` 전처리를 별도로 표시한다.
원본 두 건 모두 `Scripts/DefaultJScript`의 압축을 풀면 0 바이트 값 16개와 FF 값 4개인 빈 틀이다. 두 원본 모두 전처리 없는 HWPX의 독립 인쇄 결과와 96 DPI로 래스터화한 모든 쪽이 픽셀까지 같다.
입력과 PDF의 SHA-256, 인쇄 작업 번호, 제품 버전과 쪽수는 각 기록에서 확인할 수 있다.

## 줄의 측정과 배치

두 서식의 해당 줄은 들여쓰기와 열 시작이 0이고 저장 폭이 1,440 HWPUNIT이다. 기록일지는 좌우 문단 여백이 각각 500, 보험 신청서는 왼쪽 문단 여백이 1,500 HWPUNIT이다. 저장 줄의 최소 상자에 문단 여백을 다시 적용하면서 마지막 숫자나 화살표가 다음 줄로 밀려 셀을 벗어났다.

#8947과 #9709에서 다룬 저장 행의 출처를 `Document::layout_profile`에서 `StoredGeometryPolicy`로 전달한다.
`height_measurer`와 `layout/table_layout`은 `composer/nested_table_frames`와 `reflow_helpers`를 거쳐 `stored_minimum_cell_row_width`가 판정한 폭으로 줄을 구성한다.
최종 정렬에서 `layout/paragraph_layout`의 `effective_col_x`와 `effective_col_w`에도 같은 판정을 적용한다.
HWP5 원본과 그 출처 표식이 있는 HWPX가 같은 저장 행을 사용한다. 일반 HWPX의 셀 폭, 편집으로 오염된 줄, 들여쓰기와 명시 개행, 원본 전용 과밀 줄 처리, 표의 분할과 이월 예산은 기존 규칙을 유지한다.

## 전쪽 비교

2026-12-22 제품 변경 커밋 `7b7eae85f0`에서 측정한 96 DPI 경계 보정 전 2px 실루엣 최저 일치율이다. 전쪽 TSV는 각 디렉터리의 `before.tsv`와 `after.tsv`에 있다. HWPX 확대 그림은 위부터 한글 인쇄, 기준, 수정 결과다.

| 문서 | 쪽수 | Native 전 → 후 | fresh WASM 전 → 후 | 확대 비교 |
|---|---:|---|---|---|
| 기록일지 HWP | 1 | [100.00 → 100.00%](native/hours-hwp/) | [100.00 → 100.00%](wasm/hours-hwp/) | [원본](native/hours-hwp/review_001.png) |
| 기록일지 HWPX | 1 | [98.47 → 100.00%](native/hours-hwpx/) | [98.53 → 100.00%](wasm/hours-hwpx/) | [Native](native/hours-hwpx/detail.png) · [WASM](wasm/hours-hwpx/detail.png) |
| 보험 신청서 HWP | 3 | [100.00 → 100.00%](native/insurance-hwp/) | [100.00 → 100.00%](wasm/insurance-hwp/) | [원본](native/insurance-hwp/review_002.png) |
| 보험 신청서 HWPX | 3 | [99.88 → 100.00%](native/insurance-hwpx/) | [99.88 → 100.00%](wasm/insurance-hwpx/) | [Native](native/insurance-hwpx/detail.png) · [WASM](wasm/insurance-hwpx/detail.png) |

수정 전 두 관계 검사에서 기록일지의 숫자 0이 세로 경계를 벗어났고, 보험 신청서 2쪽의 ◀는 SVG에 나타나지 않았다. 수정 후 10~24시 칸의 끝 숫자 15개가 각각 자기 칸에 보이며 2쪽 화살표는 한 번만 나타난다. 보험 신청서 1·3쪽은 두 경로 모두 전후 100.00%다.
[편람 Native 383쪽](handbook-native.tsv)의 최저 일치율은 99.97%이고 381쪽이 100.00%다. 공통 보호 문서 네 건은 Native와 fresh WASM에서 모두 100.00%다.

## 재현

[글꼴 목록](fonts.sha256)의 파일을 준비하고 명령의 입력 이름과 형식을 바꿔 실행한다. WASM에서는 `--wasm-pkg "$WASM_PKG"`를 추가한다. 각 실행에 서로 다른 출력 경로를 사용한다.

```bash
python3 scripts/visual_sweep.py --silhouette-only --dpi 96 --compat 2022 \
  --key hours --rhwp-bin "$RHWP_BIN" --font-path "$FONT_DIR" \
  --hwp samples/docs1293/hours.hwpx --pdf pdf/docs1293/hours-hwpx-2020.pdf \
  --out output/docs1293/native-hours-hwpx
```
