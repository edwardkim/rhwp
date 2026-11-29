# PR #9527 검토

**판정 — 승인.** 검토 대상은 내용 없는 제목 없는 문서의 닫기 및 복구 처리입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9527) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `2e0c9582ab73fa267a8d3c25bfe46101b03153b2`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 62 | `72b551a2d704b719ab9e26f10fedc526fcf97eb1` | `44decdd5d307b842eb7ed53fc1be8ad4f892b7d9` | — |

## 실제 검증

- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 포인터로 보이는 쪽을 스크롤하고 같은 셀의 두 문단을 가로질러 선택했습니다. 삭제와 실행 취소도 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
