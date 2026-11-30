# PR #9671 검토 — 직선과 그룹 전체의 외곽 좌표 조회

**최종 판정 · 승인**

[원 PR #9671](https://github.com/edwardkim/rhwp/pull/9671)의 작성자는 `turbobit`이며 원 PR 리뷰어는 `jangster77`입니다.
원격 `devel` `2a507e9b823c01585782ec2a3433ffa3ec189a38` 위에서 원본 커밋을 적용했습니다. 최종 메인터너 보정은 `8210959df9`에 있으며, 로컬 검증 head는 `06657984e1533076787c7e08cc0c08196f7a3d8b`입니다.

| 원본 커밋 | 리베이스 후 적용 커밋 |
| --- | --- |
| `3d01dc3e9a4cf03d966c89210c927733734122e0` | `9e6dcca6168c61da5e36f42848638850e9c5ecb9` |

원 PR의 검증 · [CodeQL preflight SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46374511613/job/141703160425) · [Build & Test SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46374511772/job/141714484513) · [CodeQL NEUTRAL](https://github.com/edwardkim/rhwp/runs/141713839921)

## 검토

getShapeBBox가 직선과 그룹을 그린 노드의 외곽을 쪽 배치와 같은 좌표로 반환합니다. 사각형 대조군, 직선과 사각형을 함께 담는 그룹, HWP/HWPX 반복 저장 및 재열기를 확인했습니다.

[집중 회귀](../../../tests/cases/issue_9659_shape_bbox.rs) · 관련 이슈 #9659

첫 기여자 절차를 적용해 원본 head와 기여자 브랜치의 SHA를 대조했습니다. 통합 뒤 원 PR에 직선과 그룹의 검증 결과와 감사 인사를 남깁니다.

[리베이스 뒤 검증한 head와 재실행 결과](../assets/issue_9593/maintainer/rebase-verification.json) · [정본 보호 페이지별 검증 증거](../assets/issue_9593/maintainer/protection/validation.json)

## Merge 후 contributor PR comment 계획

rhwp 첫 기여에 감사드리고, 직선·그룹의 실제 페이지 외곽과 사각형 대조군, HWP/HWPX 반복 저장 결과를 함께 전합니다. #9672·#9657이 반영된 기반에서 다른 쪽 또는 중복 도형 묶기의 기존 거절 동작도 확인했습니다.

[통합 PR #9680](https://github.com/edwardkim/rhwp/pull/9680) · [통합 검토와 제출 head의 CI](pr_9680_review.md)
