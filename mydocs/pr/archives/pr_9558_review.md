# PR #9558 검토

**판정 — 승인.** 검토 대상은 WinUI 툴바의 형광펜과 글자 장식 및 키보드 연결입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9558) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `0fa2b54ca65c3dff2df1ec52b0e3ce8025e4e85b`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Draft

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 102 | `f08697106effdd59d94fbe0146817fbd6ce9688d` | `7e4d72e9ce2f20a275ca64f670f2b45ce252e4d9` | 원 merge 해소 `fda48c02be5fc87232e3718f33bf86961f111200` |
| 103 | `0fa2b54ca65c3dff2df1ec52b0e3ce8025e4e85b` | `f8934c45d5fce7a5ffc0d096a5f6aa7b7e2c7fd1` | 원 merge 해소 `fda48c02be5fc87232e3718f33bf86961f111200` |

## 실제 검증

- Native ABI에서 글꼴·글자색·글자 장식과 표 명령, 저장 및 실행 취소 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 실제 WinUI 창에서 HWP와 HWPX 열기 및 Windows UI Automation을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
