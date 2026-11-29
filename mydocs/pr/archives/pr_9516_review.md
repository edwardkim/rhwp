# PR #9516 검토

**판정 — 승인.** 검토 대상은 WinUI 찾기 패널의 모두 바꾸기 전달입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9516) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `7a004061fea5f2794612e8e71ac3a3f2bee7e7ea`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 55 | `c34b7a74f631e351bce99050a17a8db66d0416b7` | `87a3a373bb9abd84a645e29319fa09cbff37474b` | — |

## 실제 검증

- 본문과 중첩 셀의 찾기·바꾸기, 문서 유효성 및 모두 바꾸기·Undo 계약을 Native ABI에서 통과했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
