# PR #9545 검토

**판정 — 승인.** 검토 대상은 Skia 설치 글꼴과 언어 슬롯·글자색 명령입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9545) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `9ac8e847dc21e92bcacc47493dc02e112c71575b`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 84 | `73baccd21939b5f58ecc258ac99ac727aefcc694` | `579336c35f6c293d2c038116413ef74e788324ac` | 원 merge 해소 `d0d77a1bf7242b12a14c1a065aef23e0615aff34` |
| 85 | `9ac8e847dc21e92bcacc47493dc02e112c71575b` | `579336c35f6c293d2c038116413ef74e788324ac` | 원 merge 해소 `d0d77a1bf7242b12a14c1a065aef23e0615aff34` |

## 실제 검증

- Windows에서 글꼴·색상을 바꿔 저장한 뒤 재열기 값을 확인했습니다. Skia의 설치 글꼴 773개가 열거됐고 붉은 픽셀은 적용 후 443개, 실행 취소 후 0개였습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- Native ABI에서 글꼴·글자색·글자 장식과 표 명령, 저장 및 실행 취소 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
