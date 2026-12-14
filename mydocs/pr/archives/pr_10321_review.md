# PR #10321 리뷰 — perf(typeset): 미주 재생의 수식 캐시 해시와 어울림 기준 비교 비용을 줄인다 (#10177)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10321) · 작성자 `turbobit` · reviewer `jangster77`
- 원 head `b636f47f41df13b20ee3d784182cf9b33baede7e`, 체리픽 순서 14/16, 적용 전 `effa73adcd48d0813d5780190c4553ec333083cf`, 적용 후 `a4d1d07c278fa650ec10bfc62cd7b75010332fef`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10321/applied-commits.txt)

## 변경과 검토 범위

수식 캐시가 해시 적중 뒤 저장 키와 판별값을 대조하는 계약을 확인했습니다. 어울림 기준 비교는 기준 문단·글 시작·글 너비·줄 밴드에 대응합니다. 성능 범위는 미주 재생이며 원 PR 벤치 수치는 통합 후보에서 별도로 검증합니다.

## 검증

검사 항목은 `issue_10177_extent_resume_verdict`, `endnote_remeasure_work`입니다.

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
