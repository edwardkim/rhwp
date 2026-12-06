# PR #9542 검토

**판정 — 승인.** 검토 대상은 WinUI 수식 대화상자 전달과 Native 개체 삽입입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9542) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `e8722f81413d4d2bd53c3c3afca41f844376d82f`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Draft

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 79 | `e8722f81413d4d2bd53c3c3afca41f844376d82f` | `30b81fdb01fb207ae072231f17cca9ac97e19c25` | — |

## 실제 검증

- Native ABI에서 편집 가능한 수식 삽입, 인접 본문·캐럿 보존 및 실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- WinUI에서 수식, 도형, 문단 스타일을 적용하고 저장한 HWPX의 실제 내용을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
