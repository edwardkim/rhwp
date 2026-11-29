# PR #9559 검토

**판정 — 승인.** 검토 대상은 PNG/JPEG 개체 삽입·크기 조절·Undo와 HWP/HWPX 유지입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9559) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `25d3272712573166eab3f5fdf42808577a660509`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 104 | `25d3272712573166eab3f5fdf42808577a660509` | `7b7d4a38e2fafd7254f956316383b22e73893d7f` | — |

## 실제 검증

- Native ABI에서 PNG/JPEG 삽입·그림 경계·크기 변경·Undo·HWP/HWPX 보존 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Windows 셸 그림 삽입, 그림 속성 변경과 저장을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
