# PR #9634 검토 — 실패한 메모 지우기의 원자성

**최종 판정 · 승인**

[원 PR #9634](https://github.com/edwardkim/rhwp/pull/9634)의 작성자는 `Rero0124`이며 원 PR 리뷰어는 `jangster77`입니다.
원격 `devel` `2a507e9b823c01585782ec2a3433ffa3ec189a38` 위에서 원본 커밋을 적용했습니다. 최종 메인터너 보정은 `8210959df9`에 있으며, 로컬 검증 head는 `06657984e1533076787c7e08cc0c08196f7a3d8b`입니다.

| 원본 커밋 | 리베이스 후 적용 커밋 |
| --- | --- |
| `192ae76a0507a8440ad97bd80db1af202b082476` | `b6d798ce06b009ffa567fbc6d8d47f8b5cd1a0b3` |

원 PR의 검증 · [CodeQL preflight SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46341871766/job/141595213468) · [Build & Test SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46341871868/job/141614582433) · [CodeQL NEUTRAL](https://github.com/edwardkim/rhwp/runs/141600917483)

## 검토

덧말 때문에 메모 삭제가 실패해도 부모와 답글의 관계와 앞서 지운 답글을 복원합니다. 실패 전후의 HWP 바이트와 HWP·HWPX 반복 저장 뒤 참조 관계를 확인했습니다.

[집중 회귀](../../../tests/cases/issue_9624_failed_memo_removal_keeps_document.rs) · 관련 이슈 #9624

[리베이스 뒤 검증한 head와 재실행 결과](../assets/issue_9593/maintainer/rebase-verification.json) · [정본 보호 페이지별 검증 증거](../assets/issue_9593/maintainer/protection/validation.json)

## Merge 후 contributor PR comment 계획

여러 답글 삭제 도중 오류가 날 때 앞서 지운 답글과 관계가 복원되는 것을 확인한 회귀 검사를 함께 전합니다.

[통합 PR #9680](https://github.com/edwardkim/rhwp/pull/9680) · [통합 검토와 제출 head의 CI](pr_9680_review.md)
