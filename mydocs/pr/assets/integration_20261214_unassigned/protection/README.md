# 보호 문서 검증

코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`에서 Native와 fresh WASM
각 24종·2,632쪽을 기존 원본과 PDF로 검증했다. 편람 HWP·HWPX 전쪽은 이 검사에 포함한다.
후보 최저는 98.27%다. 공식 표시값과 비교해 4행이 올랐고, 1행에 환경별 리뷰 하한을 적용했다. 적용 하한 대비 하락·누락은 0행이다.
[공식 정본 TSV](../../visual-protected-baseline/final.tsv) · [전쪽 비교 기록과 후보 TSV](candidate-audit.json)

| 문서와 위치 | 공식값 | 후보 | 증적 |
| --- | ---: | ---: | --- |
| 농업직업교육 보고서, Native 84·312쪽 | 99.82% · 99.79% | 100.00% · 100.00% | [전후 비교](agri-native/README.md) |
| 농업직업교육 보고서, fresh WASM 84쪽 | 99.82% | 100.00% | [이전 review](agri-wasm/before/review-084.png) · [이전 overlay](agri-wasm/before/overlay-084.png) · [후보 review](agri-wasm/candidate/review-084.png) · [후보 overlay](agri-wasm/candidate/overlay-084.png) |
| 농업직업교육 보고서, fresh WASM 312쪽 | 99.79% | 100.00% | [이전 review](agri-wasm/before/review-312.png) · [이전 overlay](agri-wasm/before/overlay-312.png) · [후보 review](agri-wasm/candidate/review-312.png) · [후보 overlay](agri-wasm/candidate/overlay-312.png) |
| 농업직업교육 보고서, fresh WASM 211쪽 | 99.85% | 99.84% | [후보 review](agri-wasm/p211/review-211.png) · [후보 overlay](agri-wasm/p211/overlay-211.png) |

같은 원본과 PDF, 글꼴 프로그램 53개와 동일한 글꼴 설정으로 고정 devel과 후보를 비교했다. 211쪽 raw 정밀값은 둘 다 99.84449%였으며 출력 PNG와 PDF 래스터의 SHA-256이 각각 일치했다. 동일한 출력이므로 해당 Mac의 리뷰 하한은 99.84%다. 공식 정본과 대조해 기록한 4개 상승값의 증적은 위 표에 연결했다.

[211쪽 고정 devel·후보의 SHA와 환경별 하한](agri-wasm/p211/fixed-devel-floor.json) · [devel TSV](agri-wasm/p211/devel.tsv) · [후보 TSV](agri-wasm/p211/candidate.tsv)
