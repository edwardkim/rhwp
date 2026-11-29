# PR #9541 검토

**판정 — 승인.** 검토 대상은 본문 Native 수식 개체, 인접 텍스트와 실행 취소입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9541) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `dc12fbe6df31925f29b44819a87900121de92beb`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 78 | `dc12fbe6df31925f29b44819a87900121de92beb` | `43b896f803eb3a85cffd9b7486120921220500e8` | — |

## 실제 검증

- Native ABI에서 편집 가능한 수식 삽입, 인접 본문·캐럿 보존 및 실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
