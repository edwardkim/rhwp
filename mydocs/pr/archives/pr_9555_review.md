# PR #9555 검토

**판정 — 승인.** 검토 대상은 문서 문단 스타일 조회·적용 및 보존과 Undo입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9555) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `a0ef9b852f2a2e074d5512ced37aeac25348adc6`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 97 | `a0ef9b852f2a2e074d5512ced37aeac25348adc6` | `30e739bb9be3303279292bd70dea435ab66332d9` | 원 merge 해소 `91e2fa10d93e982374cb69f590ec47af2f98d1a4` |

## 실제 검증

- Native ABI에서 문단 양식 조회·본문 및 셀 적용·형식 재열기·실행 취소 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
