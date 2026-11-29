# PR #9556 검토

**판정 — 승인.** 검토 대상은 WinUI 양식 메뉴의 선택 버전과 문서 문단 스타일입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9556) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `290839705c08e5c78463387f32935edef7aeb57e`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Draft

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 98 | `290839705c08e5c78463387f32935edef7aeb57e` | `2241ccd2a7e1c99d1b70dc6195ba53e8a3a148f2` | — |

## 실제 검증

- Native ABI에서 문단 양식 조회·본문 및 셀 적용·형식 재열기·실행 취소 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- WinUI에서 수식, 도형, 문단 스타일을 적용하고 저장한 HWPX의 실제 내용을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
