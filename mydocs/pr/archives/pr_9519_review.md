# PR #9519 검토

**판정 — 승인.** 검토 대상은 Native workerPoll 대기 상한과 즉시 응답·취소 계약입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9519) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `8fea48eeeae0e47274189e51ac066f52f4703697`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 56 | `c49aa6c98356434b1cebbfde9f8cb3dcac406f35` | `17ab6b447d640ab69d0be4a8d727275bd378d9ef` | — |

## 실제 검증

- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Native worker에서 대기, 큐 용량, 스레드 소유권, revision, 저장 버퍼와 중첩 셀 편집을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
