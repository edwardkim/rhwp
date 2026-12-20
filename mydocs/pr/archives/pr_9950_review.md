# PR #9950 검토 — 쪽 감추기 표식의 문단 시작 위치

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9950](https://github.com/edwardkim/rhwp/pull/9950), ArcSolver, 원 head `a58339773634baec931c81b8e4aff7440bdc1664`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `9a0d8fee84ffb992975dc9f330ae45f0a1e0da2f` · `5ffa81f5bb56a1d6b043ca2bbb6e540a5b354f42`
- 종료 이슈 [#9944](https://github.com/edwardkim/rhwp/issues/9944)

## 변경과 검토 범위

구역·단 정의 뒤 본문 시작에 8유닛 PageHide 자리를 넣는다. 설정과 해제 및 문단 시작 쪽의 소유를 검사한다.

## 검증 입력과 결과

문단 시작·쪽 소유·설정 해제 3건이 통과했습니다. 구역·단 정의 뒤의 8유닛 자리와 새 표식의 문단 시작 위치를 확인했습니다. 새 WASM에서 HWP·HWPX를 각각 두 번 저장해 같은 순서와 설정을 확인했습니다. [검증 증적](../assets/arcsolver_seo_rii_20261207/claims/wasm-edit-save.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
