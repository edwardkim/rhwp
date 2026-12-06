# PR #9546 검토

**판정 — 승인.** 검토 대상은 Windows 도구 모음의 글꼴 검색·색 적용과 저장입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9546) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `bc8de3ef3bb31343a3f6d125113399b63c424a71`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 86 | `bc8de3ef3bb31343a3f6d125113399b63c424a71` | `250a9de5ad315ea63f5a41e513a9c4935fb4f6ca` | — |

## 실제 검증

- Windows에서 글꼴·색상을 바꿔 저장한 뒤 재열기 값을 확인했습니다. Skia의 설치 글꼴 773개가 열거됐고 붉은 픽셀은 적용 후 443개, 실행 취소 후 0개였습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
