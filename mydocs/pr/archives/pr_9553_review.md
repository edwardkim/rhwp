# PR #9553 검토

**판정 — 승인.** 검토 대상은 사각형·타원·선 Native 개체와 인접 텍스트·Undo입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9553) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `64ddeb91375274b471347f15617ebeb6ac90fc22`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 93 | `a0e58278cc2cdc64c71758f18b0b50b6a7f7d591` | `f884e3ff6d9eaa8c437806dc7f71df53112deaac` | 동일 패치 9547 |
| 94 | `46e707ca20431d843eceb48a7c4b23acc684d439` | `682f64e6604049d4c446e155892dd699aac8207b` | — |
| 95 | `64ddeb91375274b471347f15617ebeb6ac90fc22` | `5bf41e090f21d972060157353d975011ef4a49e2` | — |

## 실제 검증

- Native ABI에서 직사각형·타원·선 삽입과 편집 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
