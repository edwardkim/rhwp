# PR #9969 검토 — Flutter Android GPU의 오래된 프레임 복구

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9969](https://github.com/edwardkim/rhwp/pull/9969), seo-rii, 원 head `a7ebef8510e8f413c6111362dcffeeec9b279f0e`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `c6fb2374245c8352c264d88fea09dd2fbd255749`

## 변경과 검토 범위

오래된 GPU 스냅샷을 거절하면 동일 GPU 뷰에서 현재 스냅샷을 다시 만들고, 시도 한도를 넘기면 fallback으로 전환한다.

## 검증 입력과 결과

Flutter 3.50.2 위젯·프로토콜 검사에서 동일 GPU 뷰 재캡처와 한도 초과 대체 경로를 확인했습니다. Flutter 전체 529건 통과, 환경 조건으로 28건 건너뜀. [검증 증적](../assets/arcsolver_seo_rii_20261207/candidate-and-benchmarks.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
