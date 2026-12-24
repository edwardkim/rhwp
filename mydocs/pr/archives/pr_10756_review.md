# PR #10756 검토 — 이월된 자리차지 그림 순서와 남은 높이

## 최종 판정

**승인**

[통합 PR #10761](pr_10761_review.md)의 [코드 CI](../assets/issues-oldest-batch32-20261224/code-ci.json)가 통과했다.

## 접수와 변경

[원 PR #10756](https://github.com/edwardkim/rhwp/pull/10756) · 저자 johndoekim · 대상 `devel`.
원 head `1e822a266240d638d18c8fb316a86f7949049bde`. 검토 담당자는 `jangster77`이다.
기준 `6e915519ba90b9b71b569db692c106176d2fd1ca` 위에 원 커밋 4개를 적용했다. 마지막 적용 커밋은 `0ccd78badcfc9534e6531d34d34fe92883121e52`이다.
관련 [이슈 #10692](https://github.com/edwardkim/rhwp/issues/10692)는 병합 뒤 증적 댓글과 함께 종료한다.

격리된 그림 두세 개가 같은 쪽으로 이월되면 겹치지 않도록 문서 순서대로 이전 그림 아래에 놓는다. 남은 높이가 모자라면 그림을 다음 쪽 위로 넘긴다. 가로로 분리되거나 어느 한쪽에 겹침이 허용된 경우와 하나만 놓인 경우를 대조했다.

## 실제 검증과 한컴 대조

원 PR의 한컴 2022 출력은 작성자의 측정 이력이다. 같은 공개 합성 HWPX를 데스크톱 한컴 2024
`Hancom PDF` Print(한 쪽씩 출력, method 0)로 다시 출력하고 96 DPI에서 동일 페이지를 대조했다.
두 인쇄본은 통합 조판 표본 33쪽의 raw 실루엣 마스크가 같다. 32쪽은 RGB 픽셀까지 같고,
짧은 표 견본 2쪽의 옅은 가로선 차이도 raw 마스크에는 영향을 주지 않는다.
[2022·2024 인쇄 기준 동일성](../assets/issues-oldest-batch32-20261224/geometry-reference-pixel-identity.json).
회귀는 개체의 소속·순서·포함 및 페이지 경계를 확인한다.
[회귀 모듈](../../../tests/cases/issue_10692_deferred_pictures_stack.rs) · [입력·기준 PDF·출력 확인서](../assets/issues-oldest-batch32-20261224/geometry-claims.json) · [원 PR 쪽별 대조표](../assets/issues-oldest-batch32-20261224/geometry-source-pr-comparison.json).

| 경로 | 입력 수·전체 쪽 | 원 PR 최저 | 후보 최저 | 원 PR보다 낮은 쪽 |
| --- | ---: | ---: | ---: | ---: |
| Native Skia | 8건·17쪽 | 100.00% | 100.00% | 0 |
| fresh WASM Canvas2D | 8건·17쪽 | 100.00% | 100.00% | 0 |

2쪽의 그림 둘은 위아래 순서로 배치되고 뒤 문구가 두 그림 아래에 유지된다. 합계 높이가 한 쪽을 넘는 견본에서 400 높이 그림은 2쪽, 300 높이 그림은 3쪽 상단에 남는다.

## 시각 증적

| 입력과 쪽 | Native | fresh WASM |
| --- | --- | --- |
| `deferred-pictures-two` 2쪽 | [Review](../assets/issues-oldest-batch32-20261224/issue10692/native/deferred-pictures-two-p002-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10692/native/deferred-pictures-two-p002-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10692/native/deferred-pictures-two-silhouette.tsv) | [Review](../assets/issues-oldest-batch32-20261224/issue10692/wasm/deferred-pictures-two-p002-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10692/wasm/deferred-pictures-two-p002-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10692/wasm/deferred-pictures-two-silhouette.tsv) |
| `deferred-pictures-sum-over-page` 3쪽 | [Review](../assets/issues-oldest-batch32-20261224/issue10692/native/deferred-pictures-sum-over-page-p003-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10692/native/deferred-pictures-sum-over-page-p003-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10692/native/deferred-pictures-sum-over-page-silhouette.tsv) | [Review](../assets/issues-oldest-batch32-20261224/issue10692/wasm/deferred-pictures-sum-over-page-p003-review.png) · [Overlay](../assets/issues-oldest-batch32-20261224/issue10692/wasm/deferred-pictures-sum-over-page-p003-overlay.png) · [전쪽 TSV](../assets/issues-oldest-batch32-20261224/issue10692/wasm/deferred-pictures-sum-over-page-silhouette.tsv) |

## 로컬 검증

코드 후보 `f7c39be4319f46ec2c76424fc01a798d20486415`에서 전체 nextest 15,995건, Native Skia 277건, 5,264 보호 페이지와 최종 CLI·WASM 대표 출력 대조를 통과했다.
[로컬 검증](../assets/issues-oldest-batch32-20261224/local-validation.json) · [보호 비교](../assets/issues-oldest-batch32-20261224/protected-validation.json) · [최종 경로 비교](../assets/issues-oldest-batch32-20261224/final-runtime-comparison.json).

## 병합 뒤 원 PR 검토

위 표의 입력과 페이지를 사용해 원 PR의 첫 Comment review에 review·overlay를 표시한다.
병합 SHA에 고정한 raw 이미지와 전체 TSV의 응답을 확인한다. 원 head, 댓글, 이슈 종료를 재조회한다.
