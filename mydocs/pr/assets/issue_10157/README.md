# #10157 문단 세로 정렬 글자 줄 기준선 검증

- base `upstream/devel` 1bba20e990, 후보 `task/10157-para-valign-text-baseline`
- 기준 PDF: MCP `hwp2024Convert` engine 2020, `Hwp 2020 11.0.0.9172` Hancom PDF Print
- 측정: `scripts/visual_sweep.py --silhouette-only`, 96 DPI, `silhouette_raw_match_percent`
  (색상 경계 보정 전 2px 내용 실루엣), Native release-test(native-skia)·fresh WASM
- 글꼴: `RHWP_FONT_PATH` = KoPub 디렉터리 + 사용자 글꼴 디렉터리, WASM 은 같은 두 경로를 `--font-path` 로 공급

## 입력

공공 보고서 「2022년 어린이집 이용자 만족도 조사 결과보고서」(HWP, 315쪽) 289쪽(Ⅷ 장 표지)을
`rhwp extract-pages` 로 발췌하고 HWPX 로 저장한 뒤, 그 장 표지 구역 하나만 남기고 글 뒤 배경 무늬
그림을 지운 축소본이다. 변형 두 개는 문단 모양의 세로 정렬과 Bold 글꼴 이름만 바꿨다(저장 줄 그대로).

| 입력 | SHA-256 | 기준 PDF | PDF SHA-256 | 쪽수 |
|---|---|---|---|---|
| `samples/issue10157/kids_cover_viii.hwpx` (0행 아래쪽·1행 가운데) | 39c7c182… | `pdf/issue10157/kids_cover_viii-hancom2020.pdf` | 283818d6… | 1/1 |
| `samples/issue10157/kids_cover_viii_kopub_top.hwpx` (0행 위쪽) | a0a726f1… | `pdf/issue10157/kids_cover_viii_kopub_top-hancom2020.pdf` | 50a15ce1… | 1/1 |
| `samples/issue10157/kids_cover_viii_hcr_top_bottom.hwpx` (함초롬, 0행 위쪽·1행 아래쪽) | 3251c2e2… | `pdf/issue10157/kids_cover_viii_hcr_top_bottom-hancom2020.pdf` | 1c0d0db5… | 1/1 |

## 결과 (raw)

| 입력 | devel 1bba20e990 Native | 후보 Native | 후보 fresh WASM |
|---|---|---|---|
| 원본 | 91.26 | 100.00 | 100.00 |
| KoPub 위쪽 | 73.59 | 100.00 | 100.00 |
| 함초롬 위쪽·아래쪽 | 60.07 | 100.00 | 100.00 |

TSV 원본: `native/`, `wasm/`. `*_review.png` 는 한컴(왼쪽)·rhwp(오른쪽), `*_overlay.png` 는
한컴만 빨강·rhwp만 파랑(Native, 2배 확대).

## 축소에서 뺀 차이

원 발췌본(15구역)에는 이 수정과 무관한 두 차이가 남는다. 수정 전후 같다.

- 글 뒤 배경 무늬 비트맵: 선 위치는 같고 표본화한 선의 굵기·농도가 달라 장 표지 쪽 raw 가 92~94%.
- 가로 구역 쪽: 한컴은 쪽 번호를 왼쪽 위에도 회전해 찍고 아래 쪽 번호 위치도 다르다.
