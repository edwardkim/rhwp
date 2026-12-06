# PR #9529 검토

**판정 — 승인.** 검토 대상은 툴바 정렬과 창 메뉴의 RHWP 로고입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9529) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `005c21c7ffa45a02dc7f079fbc2ff83dd7623fbf`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 63 | `005c21c7ffa45a02dc7f079fbc2ff83dd7623fbf` | `4c9afa8773a9ac302d802b30ffa672200991f3a6` | — |

## 실제 검증

- 실제 WinUI 창에서 HWP와 HWPX 열기 및 Windows UI Automation을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
