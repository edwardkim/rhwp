# PR #9633 검토 — 새 메모의 답글 연결

**최종 판정 · 승인**

[원 PR #9633](https://github.com/edwardkim/rhwp/pull/9633)의 작성자는 `Rero0124`이며 원 PR 리뷰어는 `jangster77`입니다.
원격 `devel` `2a507e9b823c01585782ec2a3433ffa3ec189a38` 위에서 원본 커밋을 적용했습니다. 최종 메인터너 보정은 `8210959df9`에 있으며, 로컬 검증 head는 `06657984e1533076787c7e08cc0c08196f7a3d8b`입니다.

| 원본 커밋 | 리베이스 후 적용 커밋 |
| --- | --- |
| `952ea4ad465875f7e100ff494a5f273593f703ff` | `7d61f6ce27b4d2d6553ca0b4b6f6da7ddafef2fb` |

원 PR의 검증 · [CodeQL preflight SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46341862730/job/141595181752) · [Build & Test SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46341862616/job/141624825540) · [CodeQL NEUTRAL](https://github.com/edwardkim/rhwp/runs/141602826814)

## 검토

삭제한 메모의 ID가 재사용되어도 고아가 된 답글 정보를 새 메모가 이어받지 않습니다. 공개 API에서 새 메모와 참조 관계를 확인하고 HWP와 HWPX에서 각각 두 번 저장하고 열었습니다.

[집중 회귀](../../../tests/cases/issue_9623_new_memo_stale_reply_link.rs) · 관련 이슈 #9623

[리베이스 뒤 검증한 head와 재실행 결과](../assets/issue_9593/maintainer/rebase-verification.json) · [정본 보호 페이지별 검증 증거](../assets/issue_9593/maintainer/protection/validation.json)

## Merge 후 contributor PR comment 계획

삭제한 메모 ID를 다시 할당할 때 이전 답글 관계가 복원되지 않는 점과 저장 후 재열기 결과를 집중 회귀와 함께 전합니다.

[통합 PR #9680](https://github.com/edwardkim/rhwp/pull/9680) · [통합 검토와 제출 head의 CI](pr_9680_review.md)
