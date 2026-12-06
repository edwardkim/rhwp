# PR #9539 검토

**판정 — 승인.** 검토 대상은 스칼라 편집 위치로 표현할 수 없는 개체 경계의 상태 복구입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9539) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `7ace9d52a20ee70f8eb463222f8b9797ab77de13`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Draft

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 76 | `7ace9d52a20ee70f8eb463222f8b9797ab77de13` | `188151ed3cab3a07f8a2438b1585531847f5dcd3` | — |

## 실제 검증

- Native ABI에서 글꼴·글자색·글자 장식과 표 명령, 저장 및 실행 취소 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
