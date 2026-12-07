# PR #9966 검토 — Canvas2D 화면의 그림 배치 조회

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9966](https://github.com/edwardkim/rhwp/pull/9966), seo-rii, 원 head `11b990586822b3d7bfb953908c51771b86680b35`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `91c6ca3460ee2915c59595bf801503afe624bccf` · `0125d5dd4e2d3db8aefb27148107b270a7339bd0`
- 참조 이슈 [#3315](https://github.com/edwardkim/rhwp/issues/3315)

## 변경과 검토 범위

활성 Canvas 메트릭에서 좁은 그림 질의가 full-tree fallback과 같은 쪽 소속, 원본 이미지, 배치, 클립을 반환하는지 66쪽에서 대조한다.

## 검증 입력과 결과

활성 Canvas 메트릭에서 66쪽의 그림 33개와 배치·클립·레이어 요약이 전체 트리 조회와 일치했습니다. 14쪽 실제 Chrome 화면 PNG도 같았습니다. 한컴 2024 Hancom PDF Print를 96 DPI로 비교한 최저값은 Native 99.36%, WASM 99.35%입니다. 원 PR·devel·통합 후보를 같은 Mac에서 재산출하고 페이지별 U+2024 글꼴 근거를 기록했습니다. [검증 증적](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/same-environment.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

원 제출표와 통합 후보의 초기 비교에서 Native 2쪽 99.94% → 99.90%, 3쪽 99.45% → 99.36%, WASM 3쪽 99.41% → 99.35%, 55쪽 99.99% → 99.97%로 차이가 났습니다. 원 PR head·devel·후보를 같은 PDF 래스터·글꼴 공급·출력 경로·DPI로 다시 비교해 Native·WASM 모두 원 PR 대비 하락 0쪽을 확인했습니다. [입력·기준 PDF SHA](../assets/arcsolver_seo_rii_20261207/claims/input-receipts.json) · [윤곽·배치 차이 판독](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/dot-suppliers.json)

[Native 전쪽 대조](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native-same-environment.tsv) · [WASM 전쪽 대조](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm-same-environment.tsv)

## 시각 증적

[14쪽 실제 Canvas2D 화면](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/screen-p014.png)

- native 2쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/review-002.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/overlay-002.png)
- native 3쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/review-003.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/overlay-003.png)
- native 19쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/review-019.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/overlay-019.png)
- native 46쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/review-046.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/native/overlay-046.png)
- wasm 3쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/review-003.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/overlay-003.png)
- wasm 19쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/review-019.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/overlay-019.png)
- wasm 46쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/review-046.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/overlay-046.png)
- wasm 55쪽 [review](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/review-055.png) · [overlay](../assets/arcsolver_seo_rii_20261207/claims/canvas-images/wasm/overlay-055.png)

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
