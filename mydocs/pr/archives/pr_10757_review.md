# PR #10757 검토 — 어울림 그림 뒤 새 쪽에서 시작하는 자리차지 표

## 최종 판정

**승인**

[통합 PR #10761](pr_10761_review.md)의 [코드 CI](../assets/issues-oldest-batch32-20261224/code-ci.json)가 통과했다.

## 접수와 변경

[원 PR #10757](https://github.com/edwardkim/rhwp/pull/10757) · 저자 johndoekim · 대상 `devel`.
원 head `af3ef4345293f2fce9acb0692a48fe9f5e74e325`. 검토 담당자는 `jangster77`이다.
기준 `6e915519ba90b9b71b569db692c106176d2fd1ca` 위에 원 커밋 4개를 적용했다. 마지막 적용 커밋은 `8bb5c6cc5db13bba6b4cbb6a847846943d71073e`이다.
관련 [이슈 #10693](https://github.com/edwardkim/rhwp/issues/10693)는 병합 뒤 증적 댓글과 함께 종료한다.

어울림 띠 안에 들어갈 수 없는 표 문단의 저장 첫 줄이 새 쪽을 가리키면, 띠를 닫고 기존 새 쪽 경계에서 해당 문단을 시작한다. 저장 줄이 유효한 긴 표와 짧은 표, 어울림 그림이 없는 대조군을 확인했다.

## 실제 검증과 한컴 대조

원 PR의 한컴 2022 출력은 작성자의 측정 이력이다. 같은 공개 합성 HWPX를 데스크톱 한컴 2024
`Hancom PDF` Print(한 쪽씩 출력, method 0)로 다시 출력하고 96 DPI에서 동일 페이지를 대조했다.
두 인쇄본은 통합 조판 표본 33쪽의 raw 실루엣 마스크가 같다. 32쪽은 RGB 픽셀까지 같고,
짧은 표 견본 2쪽의 옅은 가로선 차이도 raw 마스크에는 영향을 주지 않는다.
[2022·2024 인쇄 기준 동일성](../assets/issues-oldest-batch32-20261224/geometry-reference-pixel-identity.json).
회귀는 개체의 소속·순서·포함 및 페이지 경계를 확인한다.
[회귀 모듈](../../../tests/cases/issue_10693_square_wrap_next_page_table.rs) · [입력·기준 PDF·출력 확인서](../assets/issues-oldest-batch32-20261224/geometry-claims.json) · [원 PR 쪽별 대조표](../assets/issues-oldest-batch32-20261224/geometry-source-pr-comparison.json).

| 경로 | 입력 수·전체 쪽 | 원 PR 최저 | 후보 최저 | 원 PR보다 낮은 쪽 |
| --- | ---: | ---: | ---: | ---: |
| Native Skia | 3건·8쪽 | 98.31% | 98.31% | 0 |
| fresh WASM Canvas2D | 3건·8쪽 | 98.55% | 98.55% | 0 |

긴 표는 2쪽 상단, 뒤 문장은 3쪽이다. 짧은 표도 2쪽에서 시작한다. 두 표 견본의 1쪽에서 그림 바깥 테두리와 옆 글의 작은 편차가 남았다. Native 98.31%, fresh WASM 98.55%로 원 PR 수치와 같다.

## 시각 증적

| 입력과 쪽 | Native | fresh WASM |
| --- | --- | --- |
| `square-wrap-then-next-page-table` 1쪽 | [Review](../assets/issues-oldest-batch32-20261224/issue10693/native/square-wrap-then-next-page-table-p001-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10693/native/square-wrap-then-next-page-table-p001-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10693/native/square-wrap-then-next-page-table-silhouette.tsv) | [Review](../assets/issues-oldest-batch32-20261224/issue10693/wasm/square-wrap-then-next-page-table-p001-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10693/wasm/square-wrap-then-next-page-table-p001-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10693/wasm/square-wrap-then-next-page-table-silhouette.tsv) |
| `square-wrap-then-next-page-table` 2쪽 | [Review](../assets/issues-oldest-batch32-20261224/issue10693/native/square-wrap-then-next-page-table-p002-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10693/native/square-wrap-then-next-page-table-p002-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10693/native/square-wrap-then-next-page-table-silhouette.tsv) | [Review](../assets/issues-oldest-batch32-20261224/issue10693/wasm/square-wrap-then-next-page-table-p002-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10693/wasm/square-wrap-then-next-page-table-p002-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10693/wasm/square-wrap-then-next-page-table-silhouette.tsv) |

## 로컬 검증

코드 후보 `f7c39be4319f46ec2c76424fc01a798d20486415`에서 전체 nextest 15,995건, Native Skia 277건, 5,264 보호 페이지와 최종 CLI·WASM 대표 출력 대조를 통과했다.
[로컬 검증](../assets/issues-oldest-batch32-20261224/local-validation.json) · [보호 비교](../assets/issues-oldest-batch32-20261224/protected-validation.json) · [최종 경로 비교](../assets/issues-oldest-batch32-20261224/final-runtime-comparison.json).

## 병합 뒤 원 PR 검토

위 표의 입력과 페이지를 사용해 원 PR의 첫 Comment review에 review·overlay를 표시한다.
병합 SHA에 고정한 raw 이미지와 전체 TSV의 응답을 확인한다. 원 head, 댓글, 이슈 종료를 재조회한다.
