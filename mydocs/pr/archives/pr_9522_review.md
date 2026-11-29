# PR #9522 검토

**판정 — 승인.** 검토 대상은 WinUI 표 삽입 대화상자의 행·열과 Native 편집입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9522) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `80d63ce48aee0e1666c3dad3583e3d8a2ae98403`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 59 | `becc422d898575bf7e807f3403f10da9e48b3c90` | `faef347742311f9f014b69987eb059930b2246cb` | — |

## 실제 검증

- Windows 관리 코드에서 표 식별·경계·속성, 편집 이후 오래된 선택 거부 및 실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 별도 소유 창에서 쪽과 표 속성을 바꾼 뒤 HWPX 저장·재열기로 유지되는 것을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
