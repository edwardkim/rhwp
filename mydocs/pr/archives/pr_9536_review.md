# PR #9536 검토

**판정 — 승인.** 검토 대상은 Windows PDF 미리보기의 디코딩된 비트맵 크기 계약입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9536) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `0c517adab6362b1db835755e34439b0cd487f454`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 72 | `0c517adab6362b1db835755e34439b0cd487f454` | `a97f8e930ba1a3eede89d008c73da0c19ea3b0fb` | — |

## 실제 검증

- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
