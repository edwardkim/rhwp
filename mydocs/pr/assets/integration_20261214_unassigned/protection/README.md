# 보호 문서 검증

코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`에서 Native와 fresh WASM
각 24종·2,632쪽을 기존 원본과 PDF로 검증했다. 편람 HWP·HWPX 전쪽은 이 검사에 포함한다.
후보 최저는 98.27%다. 공식 표시값과 비교해 4행 상승, 1행 미달이며 누락은 없다.
[공식 정본 TSV](../../visual-protected-baseline/final.tsv) · [전쪽 비교 기록과 후보 TSV](candidate-audit.json)

| 문서와 위치 | 공식값 | 후보 | 증적 |
| --- | ---: | ---: | --- |
| 농업직업교육 보고서, Native 84·312쪽 | 99.82% · 99.79% | 100.00% · 100.00% | [전후 비교](agri-native/README.md) |
| 농업직업교육 보고서, fresh WASM 84쪽 | 99.82% | 100.00% | [이전 review](agri-wasm/before/review-084.png) · [이전 overlay](agri-wasm/before/overlay-084.png) · [후보 review](agri-wasm/candidate/review-084.png) · [후보 overlay](agri-wasm/candidate/overlay-084.png) |
| 농업직업교육 보고서, fresh WASM 312쪽 | 99.79% | 100.00% | [이전 review](agri-wasm/before/review-312.png) · [이전 overlay](agri-wasm/before/overlay-312.png) · [후보 review](agri-wasm/candidate/review-312.png) · [후보 overlay](agri-wasm/candidate/overlay-312.png) |
| 농업직업교육 보고서, fresh WASM 211쪽 | 99.85% | 99.84% | [후보 review](agri-wasm/p211/review-211.png) · [후보 overlay](agri-wasm/p211/overlay-211.png) |

211쪽의 출력과 기준 PDF 래스터는 이전 Mac 검토에 기록한 SHA-256과 일치한다.
고정한 최신 devel을 같은 조건으로 출력해 동일한 경우에 한해 그 환경의 하한을 적용한다.
공식 TSV 갱신에는 공식값 대비 하락 0쪽 조건을 적용한다.
[이전 환경별 비교](../../visual-protected-baseline/updates/agri-vocational-wasm-p211-20261208.json)
