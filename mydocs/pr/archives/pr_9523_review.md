# PR #9523 검토

**판정 — 승인.** 검토 대상은 배율 및 창 좌표와 일치하는 UI Automation 경계입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9523) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `95d5db6cc8e6586775d1337a37f72202b25c79e0`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 60 | `95d5db6cc8e6586775d1337a37f72202b25c79e0` | `6fe05ca61a58c39dfac55ce46db744ae72d2460f` | — |

## 실제 검증

- Native 접근성 계약 검사에서 범위·문서 스냅샷과 UI Automation 변환 전 데이터를 검증했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 WinUI 창에서 HWP와 HWPX 열기 및 Windows UI Automation을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 포인터로 보이는 쪽을 스크롤하고 같은 셀의 두 문단을 가로질러 선택했습니다. 삭제와 실행 취소도 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
