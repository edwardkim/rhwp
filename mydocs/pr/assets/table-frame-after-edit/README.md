# 다른 문단을 편집한 뒤의 표 위치

수정 전 엔진은 `23039c5b2673d7497ff39391a42128abc3108c78`의 `src`로 빌드했다. 측정은 2026-12-26, `scripts/visual_sweep.py --silhouette-only`, 96 DPI, 호환 세대 2022, 인쇄 프로필, 공개 웹폰트 조건이다. 값은 `silhouette_raw_match_percent`다.

문서를 열어 글자 하나를 넣었다 지운 뒤의 출력을 쟀다. 내용이 원본과 같으므로 원본의 한컴 PDF가 기준이 된다. Native는 문서를 연 직후 `insert_text_native`와 `delete_text_native`를 부르는 측정용 갈래를 넣어 빌드했고, 이 갈래는 커밋에 없다. WASM은 커밋과 같은 소스로 빌드하고 `insertText`와 `deleteText`를 불렀다.

## 18287769_food_truck_form.hwp

- 입력: `samples/issue9817/18287769_food_truck_form.hwp`, 넷째 문단 편집
- 기준: `pdf/issue9817/18287769_food_truck_form-2020.pdf`(한컴 2020 Print, 2쪽)

| 쪽 | 수정 전 Native | 수정 후 Native | 수정 전 WASM | 수정 후 WASM |
| --- | --- | --- | --- | --- |
| 1 | 56.34 | 98.88 | 56.48 | 98.89 |
| 2 | 99.89 | 99.89 | 99.89 | 99.89 |

## hwpx-01.hwp

- 입력: `samples/hwpx/hancom-hwp/hwpx-01.hwp`, 일곱째 문단 편집
- 기준: `pdf/hwpx/hancom-hwp/hwpx-01-hwp-2020.pdf`(`Creator: Hwp 2022 0.0.0.0`, `Hancom PDF 1.3.0.550`, 9쪽)

| 쪽 | 수정 전 Native | 수정 후 Native | 수정 전 WASM | 수정 후 WASM |
| --- | --- | --- | --- | --- |
| 1 | 60.58 | 99.93 | 60.80 | 99.93 |
| 2 | 99.98 | 99.98 | 99.98 | 99.98 |
| 3 | 99.95 | 99.95 | 99.95 | 99.95 |
| 4 | 99.72 | 99.97 | 99.65 | 99.97 |
| 5 | 99.96 | 99.96 | 99.97 | 99.97 |
| 6 | 99.96 | 99.96 | 99.94 | 99.94 |
| 7 | 99.58 | 99.97 | 99.55 | 99.97 |
| 8 | 99.97 | 99.97 | 99.97 | 99.97 |
| 9 | 98.59 | 98.59 | 98.62 | 98.62 |

## 파일

- 원본 TSV: `{base,head}/{native,wasm}/<문서>_silhouette.tsv`
- `form-p001-tables-pdf-native-wasm.png`, `press-p001-tables-pdf-native-wasm.png`: 왼쪽부터 기준 PDF, 수정 전 Native, 수정 후 Native, 수정 전 WASM, 수정 후 WASM
- `form-p001-*`, `press-p001-*`의 review와 overlay: 수정 후 출력
- `handbook-383-native.tsv`: 수정 후 엔진의 행정업무운영 편람 383쪽. 수정 전 엔진의 TSV와 바이트까지 같고 383쪽 PNG의 SHA-256도 모두 같다
