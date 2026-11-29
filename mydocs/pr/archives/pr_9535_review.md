# PR #9535 검토

**판정 — 승인.** 검토 대상은 용지 방향·크기·여백 적용과 파일 재열기입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9535) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `2339919429e3d2a899e69b7f406e459119d23958`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 71 | `2339919429e3d2a899e69b7f406e459119d23958` | `8ce37f0821358ead6e4711aa46fd9c1aa0a7bc54` | — |

## 실제 검증

- 별도 소유 창에서 쪽과 표 속성을 바꾼 뒤 HWPX 저장·재열기로 유지되는 것을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
