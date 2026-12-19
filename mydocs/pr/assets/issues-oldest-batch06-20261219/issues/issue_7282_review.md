# 이슈 #7282 검토 — 전폭 표와 다단 흐름

## 신고 및 재현

[원 이슈 #7282](https://github.com/edwardkim/rhwp/issues/7282)

KGS 양식의 전폭 표 예약이 첫 단에서 누락됐고, 용지 기준 자리차지 표가 이미 앵커 위에 배치된 경우에도 빈 앵커의 저장 줄 전진량이 없어졌다.

## 보정

전폭 예약을 실제 저장 첫 줄과 연결하고, 원본 표 하단·앵커 원점·후속 저장 줄이 연속하는 경우 1,600 HU의 독립 줄 진행을 그대로 소비하도록 했다.

## 회귀 검사

`issue_7282_full_width_square_column_reserve`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

KGS 본문과 전폭 표 경계, 용지 기준 표 뒤 독립 저장 줄은 회귀에서 모두 통과했다. 용지 기준 표 원본 첫 쪽은 93.19%에서 100.00%로 개선했다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| kgs | 3 | 98.16% | 98.18% | [native TSV](../cases/kgs/native/silhouette.tsv) · [review](../cases/kgs/native/review-002.png) · [overlay](../cases/kgs/native/overlay-002.png) / [wasm TSV](../cases/kgs/wasm/silhouette.tsv) · [review](../cases/kgs/wasm/review-002.png) · [overlay](../cases/kgs/wasm/overlay-002.png) |
| 7282-wide | 2 | 100.00% | 100.00% | [native TSV](../cases/7282-wide/native/silhouette.tsv) · [review](../cases/7282-wide/native/review-002.png) · [overlay](../cases/7282-wide/native/overlay-002.png) / [wasm TSV](../cases/7282-wide/wasm/silhouette.tsv) · [review](../cases/7282-wide/wasm/review-002.png) · [overlay](../cases/7282-wide/wasm/overlay-002.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../claims-native.json)와 [WASM](../claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
