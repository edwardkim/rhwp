# PR #9635 검토 — 문단 끝 링크의 종료 위치

**최종 판정 · 승인**

[원 PR #9635](https://github.com/edwardkim/rhwp/pull/9635)의 작성자는 `Rero0124`이며 원 PR 리뷰어는 `jangster77`입니다.
원격 `devel` `2a507e9b823c01585782ec2a3433ffa3ec189a38` 위에서 원본 커밋을 적용했습니다. 최종 메인터너 보정은 `8210959df9`에 있으며, 로컬 검증 head는 `06657984e1533076787c7e08cc0c08196f7a3d8b`입니다.

| 원본 커밋 | 리베이스 후 적용 커밋 |
| --- | --- |
| `e69a004110e68d7dfd44ccc70828d894006f78ac` | `683046e07f12d9202437aa9422cdb0b8774dd487` |

원 PR의 검증 · [CodeQL preflight SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46343079961/job/141599062920) · [Build & Test SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46343079987/job/141632011392) · [CodeQL NEUTRAL](https://github.com/edwardkim/rhwp/runs/141604542021)

## 검토

문단 끝 링크 뒤에 친 문자와 인접 개체의 원시 종료 위치를 검사했습니다. HWP와 HWPX에서 각각 두 번 저장하고 열어 링크 범위가 유지됐습니다. #9630의 ①을 해결했습니다.

[집중 회귀](../../../tests/cases/issue_9630_hyperlink_end_typing.rs) · 관련 이슈 #9630 ①

[리베이스 뒤 검증한 head와 재실행 결과](../assets/issue_9593/maintainer/rebase-verification.json) · [정본 보호 페이지별 검증 증거](../assets/issue_9593/maintainer/protection/validation.json)

## Merge 후 contributor PR comment 계획

문단 끝에서 링크 밖에 삽입한 글자가 저장·재열기 뒤에도 링크 범위에 들어가지 않는 결과를 설명합니다. #9630의 항목 ①을 반영했다고 적습니다.

[통합 PR #9680](https://github.com/edwardkim/rhwp/pull/9680) · [통합 검토와 제출 head의 CI](pr_9680_review.md)
