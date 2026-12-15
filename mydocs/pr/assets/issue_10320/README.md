# #10320 폭이 다른 2단의 여백 있는 문단 — 시각 증적

- 입력: `tests/fixtures/issue10320/unequal_columns_indented.hwpx`(합성, 단 너비 14862/16965HU, 간격 939HU,
  문단 왼쪽·오른쪽 여백 2320HU). 실제 신고 문서(공정위 가구업종 표준대리점거래계약서 16쪽)는 로컬에 없어
  같은 조건을 만든 합성 입력으로 검증했다.
- 기준 PDF: `pdf/issue10320/unequal_columns_indented-2024.pdf`(Hwp 2024 13.0.0.4225, Hancom PDF 1.3.0.550, 1쪽).
- 측정: `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`, `silhouette_raw_match_percent`
  (색상 경계 보정 전 2px 내용 실루엣, 경계 보정 픽셀 0).
- source: 수정 head `02d616f434`(base `upstream/devel` `bb7d231c18`). fresh WASM `pkg/rhwp_bg.wasm`
  SHA-256 `ccedf2772ee6f3e3ebd8e4e6ee60aff38c537f1b275f6b4cb6d64abd7316ceeb`.

| 경로 | 1쪽(전 1쪽) | 파일 |
|---|---:|---|
| base Native | 25.54 | `base/unequal_columns_indented_silhouette.tsv`, `base/review_p001.png`, `base/overlay_p001.png` |
| 후보 Native | 100.00 | `native/unequal_columns_indented_silhouette.tsv`, `native/review_p001.png`, `native/overlay_p001.png` |
| 후보 fresh WASM | 100.00 | `wasm/unequal_columns_indented_silhouette.tsv`, `wasm/review_p001.png`, `wasm/overlay_p001.png` |

직접 판독: base 는 여백 있는 세 문단(LEFT 왼쪽 여백, RIGHT 오른쪽 여백, RIGHT 왼쪽 여백)이 통째로
빠진다. 후보는 Native·WASM 모두 네 문단의 줄바꿈·줄 원점·단 경계가 한컴 Print 와 같다.
