# PR #10322 리뷰 — feat(studio): ←/→ 로 글자처럼 취급한 표 안팎 드나들기 (#9748)

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10322) · 작성자 `anthem82` · reviewer `jangster77`
- 원 head `d0140cc4d8dc9ecaead5637d9aa0290325a04e20`, 체리픽 순서 15/16, 적용 전 `a4d1d07c278fa650ec10bfc62cd7b75010332fef`, 적용 후 `411063b05407eb0c87051a282538b62cd9dd5178`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10322/applied-commits.txt)

## 변경과 검토 범위

본문과 중첩 칸에서 인라인 표의 첫 칸과 마지막 칸을 읽는 순서로 드나듭니다. Shift 선택, 세로 문단, 글상자와 일반 caret 이동은 기존 경로를 따릅니다. 실제 키 입력과 재저장 뒤 경계 조회를 검토합니다.

## 검증

검사 항목은 `issue_9748_tac_table_arrow_step`, `tac-table-arrow-step.test.ts`입니다.

- [실제 브라우저 키 입력·재저장](../assets/integration_20261214_unassigned/10322/verification/final-studio-review.log)

## Merge 후 contributor PR comment 계획

실제 Studio 키 입력으로 본문 표 앞뒤와 중첩 표 안팎을 오가는 경로를 확인했습니다.

## 조판 원칙 준수 검토

**비해당.** 이미 조판된 인라인 표의 캐럿 경계를 읽고 키 입력을 전달합니다. 실제 키 입력·저장·재열기를 검증 절에 기록했습니다.
