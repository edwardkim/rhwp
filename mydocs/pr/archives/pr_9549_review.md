# PR #9549 검토

**판정 — 승인.** 검토 대상은 기본 Windows 인쇄 대화상자와 현재·전체·범위 및 스풀입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9549) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `8e75e715223602e981b37561041d4364d1f07916`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 91 | `8e75e715223602e981b37561041d4364d1f07916` | `ffc5f995da2547f25be9c37ae956922999188ad7` | — |

## 실제 검증

- 파일 메뉴와 Ctrl+P에서 Windows 인쇄 창을 열었습니다. Microsoft Print to PDF로 둘째 쪽만 골라 출력했습니다. 한 쪽짜리 PDF에서 둘째 쪽 표식 731을 직접 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
