# PR #9557 검토

**판정 — 메인터너 보정 후 수용 가능.** 검토 대상은 기울임·밑줄·취소선·형광펜의 선택·혼합·거절 계약입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9557) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `64b74ceadf8fce022bff27b2ce565f9ccf3c25dd`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 100 | `354a47b683c4ef11e196b8b1d6acd80457ed2c72` | `a3e70c1f1709f1db05b62fcf0ebfc07f604f96f0` | — |
| 101 | `64b74ceadf8fce022bff27b2ce565f9ccf3c25dd` | `2ea7a8fd0ceff9022bde8bd06a38e7c2912cbb7e` | 원 merge 해소 `3aac46d629425b83f0fbd646a702d7b63f3a8982` |

## 메인터너 보정

새 글자 서식 타입을 쓰도록 기존 회귀 테스트의 생성자 네 곳을 갱신했습니다. 보정 커밋은 `85a8ab6e3d7810b3b526676296ffc7b69fa635de`입니다.

## 실제 검증

- Native ABI에서 글꼴·글자색·글자 장식과 표 명령, 저장 및 실행 취소 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Native ABI에서 Unicode scalar, 오래된 revision 거부, 조합 취소와 실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
