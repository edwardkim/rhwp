# PR #9958 검토 — 표 전치 시 병합 칸 영역 유지

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9958](https://github.com/edwardkim/rhwp/pull/9958), ArcSolver, 원 head `2a575ff062fc2055fc0acea2b67c6e04922eed55`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `880925fe6e99773f0bbac730a81c7ff65bcea5ea` · `ec7baf4b9216f4280494a0dbfc2c91b1ae5c8c7e`
- 종료 이슈 [#9954](https://github.com/edwardkim/rhwp/issues/9954)

## 변경과 검토 범위

행·열 전치가 셀 영역 양 끝의 행·열을 교환하고 테두리·배경 ID를 유지한다. 전치를 두 번 하면 셀 영역의 전체 속성이 복원된다.

## 검증 입력과 결과

전치와 복원 2건이 통과했습니다. 세 저장 경로에서 두 번씩 열어 영역 속성을 확인했습니다. 실제 Native CLI의 두 차례 전치와 HWPX 재저장에서도 영역 좌표, 테두리·배경 ID 4, 회색 채움이 유지됐습니다. [검증 증적](../assets/arcsolver_seo_rii_20261207/claims/table-zone-roundtrip.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
