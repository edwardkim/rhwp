# PR #9534 검토

**판정 — 승인.** 검토 대상은 Native 구역 페이지 설정과 한 단계 실행 취소입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9534) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `4ee81865dc70429a61f3075a805c8220de366204`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 69 | `90d1d38f037e63afa4914da9199826fea0a1d280` | `0dc89efe86740cf81b9d8dd1bad65e59d6922fe3` | — |
| 70 | `4ee81865dc70429a61f3075a805c8220de366204` | `b0a25277bd8877179f0f9fa60fe0b102be3128db` | — |

## 실제 검증

- Windows 관리 코드에서 편집·접근성·한글 IME, HWP/HWPX 저장·재열기 및 현재 쪽 PDF를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 별도 소유 창에서 쪽과 표 속성을 바꾼 뒤 HWPX 저장·재열기로 유지되는 것을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
