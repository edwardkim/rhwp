# PR #10542 검토 — 크기 고정 표의 저장 행 높이 보존

## 접수 및 검토 범위

- 원 PR [#10542](https://github.com/edwardkim/rhwp/pull/10542), anthem82, head `3f77b5237d6e99bb32d368650f482c25d27eec1f`.
- 크기 고정된 글자처럼 취급 표와 일반 흐름 표의 넘친 칸 내용이 저장 행 높이를 늘리지 않아야 한다. 크기 고정이 해제된 자유 흐름 대조군은 원래 높이를 유지해야 한다. 세 합성 원본 모두 한컴 2020 Hancom PDF로 다시 인쇄했다.

## 독립 기준과 회귀

[한컴 인쇄 영수증](../assets/issues-oldest-batch06-20261219/pr-print-receipts.json). `issue_9703_size_protect_table_rows`.

## 최종 판정 및 증적

**승인**. 원 PR의 주장과 독립 인쇄 및 회귀 결과가 일치한다.

세 합성 원본으로 보호된 두 표의 첫 행 1282 HU 및 자유 표의 자연 높이를 대조했다. 독립 2020 Print 기준의 세 문서가 양쪽 모두 100.00%다. 원 PR 구현을 그대로 수용한다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 10542-free_flow | 1 | 100.00% | 100.00% | [native TSV](../assets/issues-oldest-batch06-20261219/cases/10542-free_flow/native/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10542-free_flow/native/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10542-free_flow/native/overlay-001.png) / [wasm TSV](../assets/issues-oldest-batch06-20261219/cases/10542-free_flow/wasm/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10542-free_flow/wasm/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10542-free_flow/wasm/overlay-001.png) |
| 10542-protect_flow | 1 | 100.00% | 100.00% | [native TSV](../assets/issues-oldest-batch06-20261219/cases/10542-protect_flow/native/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10542-protect_flow/native/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10542-protect_flow/native/overlay-001.png) / [wasm TSV](../assets/issues-oldest-batch06-20261219/cases/10542-protect_flow/wasm/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10542-protect_flow/wasm/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10542-protect_flow/wasm/overlay-001.png) |
| 10542-protect_tac | 1 | 100.00% | 100.00% | [native TSV](../assets/issues-oldest-batch06-20261219/cases/10542-protect_tac/native/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10542-protect_tac/native/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10542-protect_tac/native/overlay-001.png) / [wasm TSV](../assets/issues-oldest-batch06-20261219/cases/10542-protect_tac/wasm/silhouette.tsv) · [review](../assets/issues-oldest-batch06-20261219/cases/10542-protect_tac/wasm/review-001.png) · [overlay](../assets/issues-oldest-batch06-20261219/cases/10542-protect_tac/wasm/overlay-001.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../assets/issues-oldest-batch06-20261219/claims-native.json)와 [WASM](../assets/issues-oldest-batch06-20261219/claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../assets/issues-oldest-batch06-20261219/contributor-gate.json).

## 병합 후 원 PR 안내

통합 PR 번호와 merge SHA를 연결하고, 위 각 주장의 실제 원본에 해당하는 Native 및 fresh WASM review·overlay 이미지를 통합 커밋의 raw URL로 본문에 표시한다.
