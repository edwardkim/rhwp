# PR #9538 검토

**판정 — 승인.** 검토 대상은 제스처 줌과 선택 중 서식 상태·앱 정보입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9538) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `ca3084f0d7f89a4373dc24189fd8b862f17ac9e9`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 74 | `b003711f1e5578b3d67fc45ed7811d17f995cf3a` | `901b72d6ae6cbfa7c208305decf6c02e267850e5` | — |
| 75 | `ca3084f0d7f89a4373dc24189fd8b862f17ac9e9` | `844f7d3bc0bd78fc99823b4c8a13ce78b5bfc046` | — |

## 실제 검증

- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 포인터로 보이는 쪽을 스크롤하고 같은 셀의 두 문단을 가로질러 선택했습니다. 삭제와 실행 취소도 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
