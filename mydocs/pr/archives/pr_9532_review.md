# PR #9532 검토

**판정 — 메인터너 보정 후 수용 가능.** 검토 대상은 같은 중첩 셀의 여러 문단에 걸친 선택·치환·Undo입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9532) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `cac60c7a400af83e618b2808c8e18470084d0053`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 66 | `b9caea4baa8b9165bb5da349e1c822d9d8fbf187` | `209175372bea1f63e3e788d8b6ca087f010b2412` | — |
| 67 | `cac60c7a400af83e618b2808c8e18470084d0053` | `d891d8d4a7236c90ff811591938b143b0a8d44c8` | — |

## 메인터너 보정

보호 셀의 같은 셀 내 다중 문단 선택·복사와 잘라내기·치환 차단을 기존 회귀에 반영했습니다. 보호 셀 두 문단과 이웃 셀의 내용도 다시 확인합니다. 보정 커밋은 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`입니다.

보정 전 후보 `85a8ab6e3d`의 Native 편집기 검사는 22건 통과·1건 실패였습니다. 보정 커밋의 집중 검사는 23건이 통과했습니다.

## 실제 검증

- Native ABI에서 중첩 셀의 Unicode 선택·클립보드·편집 가드·Undo/Redo 및 저장 재열기를 통과했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Native 편집기의 본문·셀 클립보드 계약과 HWP 및 HWPX 저장·재열기 두 차례를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
