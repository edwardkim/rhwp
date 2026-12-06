# PR #9952 검토 — 머리말·꼬리말 삭제의 인덱스 보정

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9952](https://github.com/edwardkim/rhwp/pull/9952), ArcSolver, 원 head `5039dbddf20a1dea812ec4174f6e71ad70bb58db`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `f7207438bb0acd4329d45accdbcf6dba03d38e9f` · `d4293fad03b454fe9d48b0f7d1eb81cdc227a866`
- 종료 이슈 [#9948](https://github.com/edwardkim/rhwp/issues/9948)

## 변경과 검토 범위

머리말·꼬리말의 문단 내 제어 자리만 제거하고 뒤 제어의 누름틀·글자·CtrlData 인덱스를 함께 이동한다.

## 검증 입력과 결과

머리말·꼬리말 제거 후 글자 자리·누름틀·CtrlData를 확인하는 회귀가 통과했습니다. 새 WASM 편집에서 표가 글자 위치 2를 유지했으며 HWP·HWPX로 두 번씩 재저장해 확인했습니다. [검증 증적](../assets/arcsolver_seo_rii_20261207/claims/wasm-edit-save.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
