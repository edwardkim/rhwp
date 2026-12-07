# PR #9963 검토 — Skia 그림 캐시의 디코딩 비용 계산

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9963](https://github.com/edwardkim/rhwp/pull/9963), seo-rii, 원 head `291e8a2d95126cee90cca0aab8f0571a0aee6260`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `ce846f05fa29e9c5f9d1b34c28f37333dd70b352`

## 변경과 검토 범위

픽처를 실제로 보존할 때 디코딩 비용을 계산한다. 예상 디코딩 비용을 포함해 한도를 넘는 캐시 항목은 건너뛰며 같은 RGBA를 출력한다.

## 검증 입력과 결과

Native Skia 타일 모듈 42건이 통과했습니다. 디코딩 비용을 포함하면 예산을 초과하는 픽처는 캐시를 건너뛰었으며, 캐시 없는 출력과 RGBA가 일치했습니다. [검증 증적](../assets/arcsolver_seo_rii_20261207/native-skia.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

[#8701](https://github.com/edwardkim/rhwp/issues/8701)을 참조합니다.

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
