# PR #10540 검토 — 납부통지서의 빈 어울림 표와 그림 순서

## 접수 및 검토 범위

- 원 PR [#10540](https://github.com/edwardkim/rhwp/pull/10540), planet6897, head `7ef69e521fc793666c4fcfe1f7868bb3c9247b76`.
- 원 PR의 2쪽 → 1쪽, 기관명 표 4개와 그림의 그리기 순서를 검토한다. 독립 한컴 2024 Hancom PDF로 동일 원본을 다시 인쇄했다.

## 독립 기준과 회귀

[한컴 인쇄 영수증](../assets/issues-oldest-batch06-20261219/pr-print-receipts.json). `payment_notice_square_floats`.

## 최종 판정 및 증적

**승인**. 원 PR의 주장과 독립 인쇄 및 회귀 결과가 일치한다.

원 PR의 2022 인쇄 99.99%와 동일한 공식 표시값을 허용된 한컴 2024 Print 기준에서 얻었다. 1쪽, 그림 1개와 원문 4개 표 소유·그리기 순서의 회귀 통과. 원 PR 조판 구현을 그대로 수용한다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 10540-notice | 1 | 99.99% | 99.99% | [native TSV](../assets/issues-oldest-batch06-20261219/cases/10540-notice/native/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10540-notice/native/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10540-notice/native/overlay-001.png) / [wasm TSV](../assets/issues-oldest-batch06-20261219/cases/10540-notice/wasm/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10540-notice/wasm/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10540-notice/wasm/overlay-001.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../assets/issues-oldest-batch06-20261219/claims-native.json)와 [WASM](../assets/issues-oldest-batch06-20261219/claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../assets/issues-oldest-batch06-20261219/contributor-gate.json).

## 병합 후 원 PR 안내

통합 PR 번호와 merge SHA를 연결하고, 위 각 주장의 실제 원본에 해당하는 Native 및 fresh WASM review·overlay 이미지를 통합 커밋의 raw URL로 본문에 표시한다.
