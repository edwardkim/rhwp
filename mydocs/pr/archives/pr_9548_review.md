# PR #9548 검토

**판정 — 승인.** 검토 대상은 Windows DPI와 클릭 간격을 반영한 단어·문장 선택입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9548) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `1e9572ef002dff6bed80bf2d6f0b9d8e9ee9d254`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 89 | `ea417c5455ef320246fcd2e76c1515a1a8dc9116` | `6f848236eede25b6fe72756e392a27c37e49bb63` | — |
| 90 | `1e9572ef002dff6bed80bf2d6f0b9d8e9ee9d254` | `b6790aecd62360c15b20a1dec10830caaeda31f2` | — |

## 실제 검증

- 실제 마우스의 두 번·세 번 클릭에서 단어·문장 선택과 삭제·실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
