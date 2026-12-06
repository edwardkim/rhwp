# PR #9533 검토

**판정 — 승인.** 검토 대상은 같은 셀의 여러 문단을 잇는 실제 드래그 선택입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9533) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `5132a1a522f746475b6981bd7d514fe8aa8075a7`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 68 | `5132a1a522f746475b6981bd7d514fe8aa8075a7` | `78894d923c509f97a0132ffee0dcb89e3c16e4dd` | — |

## 실제 검증

- 실제 포인터로 보이는 쪽을 스크롤하고 같은 셀의 두 문단을 가로질러 선택했습니다. 삭제와 실행 취소도 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Native ABI에서 중첩 셀의 Unicode 선택·클립보드·편집 가드·Undo/Redo 및 저장 재열기를 통과했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
