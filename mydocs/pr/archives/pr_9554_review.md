# PR #9554 검토

**판정 — 승인.** 검토 대상은 WinUI 도형 종류·밀리미터 입력과 Native 삽입입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9554) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `a7b891d6fc376078bae594381a3d25135386793b`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Draft

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 96 | `a7b891d6fc376078bae594381a3d25135386793b` | `23a19f67009b65cf5c978aea386877b022ff141b` | 원 merge 해소 `d8984068b89b00231441b2aefff534cdb9d1defc` |

## 실제 검증

- Native ABI에서 직사각형·타원·선 삽입과 편집 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- WinUI에서 수식, 도형, 문단 스타일을 적용하고 저장한 HWPX의 실제 내용을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
