# PR #9951 검토 — 본문 안쪽 쪽 번호 자리

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9951](https://github.com/edwardkim/rhwp/pull/9951), ArcSolver, 원 head `35721be7e599dbfe20ce66a61738f4bebcb98e89`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `378dc9b922fa63e8d5fabd5500c41d7b4fea1742` · `7f05cfe8ee7992e696c12ac135f0252c7bbc3b89`
- 종료 이슈 [#9945](https://github.com/edwardkim/rhwp/issues/9945)

## 변경과 검토 범위

본문 사이 새 쪽 번호가 8유닛을 차지하고 뒤쪽 글자 서식 및 이미 저장된 쪽 번호와 같은 스트림 순서를 유지하는지 확인한다.

## 검증 입력과 결과

본문의 논리 글자 위치 2에 쪽 번호를 넣는 두 회귀가 통과했습니다. 재열기에서도 번호 자리, 본문 및 뒤 하이퍼링크가 유지됐습니다. 새 WASM에서 HWP·HWPX를 각각 두 번 저장해 번호의 위치를 확인했습니다. [검증 증적](../assets/arcsolver_seo_rii_20261207/claims/wasm-edit-save.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
