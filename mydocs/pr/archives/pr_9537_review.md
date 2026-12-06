# PR #9537 검토

**판정 — 승인.** 검토 대상은 문서 우클릭 명령과 기존 범위 선택의 보존입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9537) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `c51d396cde43198d67aafce5be82b9b057673cbe`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 73 | `c51d396cde43198d67aafce5be82b9b057673cbe` | `d0e1bdda58edd69b89a278a28b0f7f3abe5ac833` | — |

## 실제 검증

- 실제 포인터로 보이는 쪽을 스크롤하고 같은 셀의 두 문단을 가로질러 선택했습니다. 삭제와 실행 취소도 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Native 편집기의 본문·셀 클립보드 계약과 HWP 및 HWPX 저장·재열기 두 차례를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
