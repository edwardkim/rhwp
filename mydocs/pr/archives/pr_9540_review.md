# PR #9540 검토

**판정 — 승인.** 검토 대상은 파일을 연 뒤 가시 쪽 먼저 표시와 후속 스크롤입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9540) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `fdebdf693a5f50fbc5856bc5a256e5b406001d51`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 77 | `fdebdf693a5f50fbc5856bc5a256e5b406001d51` | `f6ca8f3264f39286079387ea7a13bdffda9dfd1a` | — |

## 실제 검증

- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 포인터로 보이는 쪽을 스크롤하고 같은 셀의 두 문단을 가로질러 선택했습니다. 삭제와 실행 취소도 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
