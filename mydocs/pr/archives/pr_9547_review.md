# PR #9547 검토

**판정 — 승인.** 검토 대상은 Native Unicode 단어·문장 범위와 revision·Undo 보존입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9547) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `cadfe12f3bdc54e0d017372acecc861d1c0d732d`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 87 | `48cf731d6d9ca7f5e6bab5082853d44c30863c88` | `7a53d5ca16e4e8c5690187d89828182fe175fa13` | — |
| 88 | `cadfe12f3bdc54e0d017372acecc861d1c0d732d` | `f884e3ff6d9eaa8c437806dc7f71df53112deaac` | — |

## 실제 검증

- Native ABI에서 중첩 셀의 Unicode 선택·클립보드·편집 가드·Undo/Redo 및 저장 재열기를 통과했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 마우스의 두 번·세 번 클릭에서 단어·문장 선택과 삭제·실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
