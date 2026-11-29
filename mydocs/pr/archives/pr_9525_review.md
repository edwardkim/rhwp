# PR #9525 검토

**판정 — 승인.** 검토 대상은 빈 문서의 찾기·바꾸기 가용 상태입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9525) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `5a6f4ad7d66592a5ba4a328858f15642a2b5900b`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 61 | `3196dc99959b7f4ae6bc5404dcc16c77790913a4` | `00c96038355c63de9ab785b6a6786bbb8cfbb5d9` | — |

## 실제 검증

- 본문과 중첩 셀의 찾기·바꾸기, 문서 유효성 및 모두 바꾸기·Undo 계약을 Native ABI에서 통과했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 포인터로 보이는 쪽을 스크롤하고 같은 셀의 두 문단을 가로질러 선택했습니다. 삭제와 실행 취소도 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
