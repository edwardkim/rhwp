# PR #9560 검토

**판정 — 승인.** 검토 대상은 WinUI 이미지 파일 삽입·끌어놓기와 소유 속성 창입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9560) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `c34f486e994d5807ba75fa219588f421f14bdc02`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 105 | `f1e876e38460d510bbbaec1d1bc2888c5eb6f881` | `3ea0468ac42a3dd547b5f9a8b2de746fd57ff71e` | — |
| 106 | `746c0444b01729c71272943c2e2323096a1a984b` | `9fcc3d7dcfced8999588ee1600b980c1399d1029` | — |
| 107 | `dfe63d7bd594333558dbc07f33710469aa909e51` | `1d8f76b5f058c5756d37437e545ea4686c8fc993` | — |
| 108 | `c34f486e994d5807ba75fa219588f421f14bdc02` | `f9dce3f18b197a5b336f9356e51484170ea7d3b4` | — |

## 실제 검증

- Windows 셸 그림 삽입, 그림 속성 변경과 저장을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
