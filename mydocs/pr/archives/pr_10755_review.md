# PR #10755 검토 — 앞 표의 띠를 가로지르는 자리차지 표 배치

## 최종 판정

**승인**

[통합 PR #10761](pr_10761_review.md)의 [코드 CI](../assets/issues-oldest-batch32-20261224/code-ci.json)가 통과했다.

## 접수와 변경

[원 PR #10755](https://github.com/edwardkim/rhwp/pull/10755) · 저자 johndoekim · 대상 `devel`.
원 head `b220bab1ac5540e24019bb005d6f85834ded89dc`. 검토 담당자는 `jangster77`이다.
기준 `6e915519ba90b9b71b569db692c106176d2fd1ca` 위에 원 커밋 5개를 적용했다. 마지막 적용 커밋은 `510c57c0c055fa4cd5ae71cd23ec45583d333630`이다.
관련 [이슈 #10691](https://github.com/edwardkim/rhwp/issues/10691)는 병합 뒤 증적 댓글과 함께 종료한다.

앞 표의 문단 띠와 가로로 겹치고 뒤 표의 시작점이 앞 표의 띠를 위에서 가로지르면, 뒤 표를 앞 표 아래에 배치한다. 남은 높이에 들어가지 않는 표는 통째로 다음 쪽으로 넘긴다. 겹침을 허용하거나 가로로 떨어진 표, 제한이 꺼진 표 및 그림·글상자 띠의 동작을 대조군으로 확인했다.

## 실제 검증과 한컴 대조

원 PR의 한컴 2022 출력은 작성자의 측정 이력이다. 같은 공개 합성 HWPX를 데스크톱 한컴 2024
`Hancom PDF` Print(한 쪽씩 출력, method 0)로 다시 출력하고 96 DPI에서 동일 페이지를 대조했다.
두 인쇄본은 통합 조판 표본 33쪽의 raw 실루엣 마스크가 같다. 32쪽은 RGB 픽셀까지 같고,
짧은 표 견본 2쪽의 옅은 가로선 차이도 raw 마스크에는 영향을 주지 않는다.
[2022·2024 인쇄 기준 동일성](../assets/issues-oldest-batch32-20261224/geometry-reference-pixel-identity.json).
회귀는 개체의 소속·순서·포함 및 페이지 경계를 확인한다.
[회귀 모듈](../../../tests/cases/issue_10691_float_table_crosses_band.rs) · [입력·기준 PDF·출력 확인서](../assets/issues-oldest-batch32-20261224/geometry-claims.json) · [원 PR 쪽별 대조표](../assets/issues-oldest-batch32-20261224/geometry-source-pr-comparison.json).

| 경로 | 입력 수·전체 쪽 | 원 PR 최저 | 후보 최저 | 원 PR보다 낮은 쪽 |
| --- | ---: | ---: | ---: | ---: |
| Native Skia | 7건·8쪽 | 100.00% | 100.00% | 0 |
| fresh WASM Canvas2D | 7건·8쪽 | 100.00% | 100.00% | 0 |

음수 오프셋과 0 오프셋에서 앞 표의 마지막 행 아래에 뒤 표가 이어진다. 다음 쪽 대조에서는 후보가 한컴과 같은 2쪽을 가지며, 뒤 표가 2쪽 상단에 놓인다.

## 시각 증적

| 입력과 쪽 | Native | fresh WASM |
| --- | --- | --- |
| `float-table-crosses-band-negative-offset` 1쪽 | [Review](../assets/issues-oldest-batch32-20261224/issue10691/native/float-table-crosses-band-negative-offset-p001-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10691/native/float-table-crosses-band-negative-offset-p001-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10691/native/float-table-crosses-band-negative-offset-silhouette.tsv) | [Review](../assets/issues-oldest-batch32-20261224/issue10691/wasm/float-table-crosses-band-negative-offset-p001-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10691/wasm/float-table-crosses-band-negative-offset-p001-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10691/wasm/float-table-crosses-band-negative-offset-silhouette.tsv) |
| `float-table-crosses-band-next-page` 2쪽 | [Review](../assets/issues-oldest-batch32-20261224/issue10691/native/float-table-crosses-band-next-page-p002-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10691/native/float-table-crosses-band-next-page-p002-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10691/native/float-table-crosses-band-next-page-silhouette.tsv) | [Review](../assets/issues-oldest-batch32-20261224/issue10691/wasm/float-table-crosses-band-next-page-p002-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10691/wasm/float-table-crosses-band-next-page-p002-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10691/wasm/float-table-crosses-band-next-page-silhouette.tsv) |

## 로컬 검증

코드 후보 `f7c39be4319f46ec2c76424fc01a798d20486415`에서 전체 nextest 15,995건, Native Skia 277건, 5,264 보호 페이지와 최종 CLI·WASM 대표 출력 대조를 통과했다.
[로컬 검증](../assets/issues-oldest-batch32-20261224/local-validation.json) · [보호 비교](../assets/issues-oldest-batch32-20261224/protected-validation.json) · [최종 경로 비교](../assets/issues-oldest-batch32-20261224/final-runtime-comparison.json).

## 병합 뒤 원 PR 검토

위 표의 입력과 페이지를 사용해 원 PR의 첫 Comment review에 review·overlay를 표시한다.
병합 SHA에 고정한 raw 이미지와 전체 TSV의 응답을 확인한다. 원 head, 댓글, 이슈 종료를 재조회한다.
