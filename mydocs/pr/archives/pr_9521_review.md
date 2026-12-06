# PR #9521 검토

**판정 — 승인.** 검토 대상은 본문에서 Native 표 생성과 실제 첫 셀 반환입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9521) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `8a8f87808e078d62e7fac1c05f1605172c017000`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 58 | `20e19dbb75e8fa2c4beda1fcb75fffae80570c1e` | `9c0d3811a81d246fdc384ee0a67a25a601e3d273` | — |

## 실제 검증

- Native ABI에서 글꼴·글자색·글자 장식과 표 명령, 저장 및 실행 취소 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Windows 관리 코드에서 표 식별·경계·속성, 편집 이후 오래된 선택 거부 및 실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
