# PR #10541 검토 — 공무원직장협의회 대장의 용지 기준 표

## 접수 및 검토 범위

- 원 PR [#10541](https://github.com/edwardkim/rhwp/pull/10541), planet6897, head `ae3a6cbb5cf42309b291b0313d091407708f295b`.
- 원 PR의 1쪽 → 2쪽과 표 아래 「※ 공무원수 A=B+C」 주석의 배치를 검증한다. 독립 한컴 2024 Hancom PDF로 동일 HWP 3.0 원본을 다시 인쇄했다.

## 독립 기준과 회귀

[한컴 인쇄 영수증](../assets/issues-oldest-batch06-20261219/pr-print-receipts.json). `register_paper_table_band`.

## 최종 판정 및 증적

**승인**. 원 PR의 주장과 독립 인쇄 및 회귀 결과가 일치한다.

원 PR의 2쪽 각각 100.00%와 동일하다. 독립 2024 Print에서 주석과 마지막 빈 문단의 쪽 소유도 확인했다. 원 PR 구현을 그대로 수용한다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 10541-register | 2 | 100.00% | 100.00% | [native TSV](../assets/issues-oldest-batch06-20261219/cases/10541-register/native/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10541-register/native/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10541-register/native/overlay-001.png) / [wasm TSV](../assets/issues-oldest-batch06-20261219/cases/10541-register/wasm/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10541-register/wasm/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10541-register/wasm/overlay-001.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../assets/issues-oldest-batch06-20261219/claims-native.json)와 [WASM](../assets/issues-oldest-batch06-20261219/claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../assets/issues-oldest-batch06-20261219/contributor-gate.json).

## 병합 후 원 PR 안내

통합 PR 번호와 merge SHA를 연결하고, 위 각 주장의 실제 원본에 해당하는 Native 및 fresh WASM review·overlay 이미지를 통합 커밋의 raw URL로 본문에 표시한다.
