# PR #9581 통합 검토

[통합 PR #9581](https://github.com/edwardkim/rhwp/pull/9581)은 seo-rii의 WinUI·Native 편집 원 PR 39건과 승인된 테스트 보정을 담았습니다. #9557의 새 글자 서식 생성자와 #9532의 보호 셀 선택·편집 차단 기대값은 각각 해당 원 PR 검토 기록에 연결했습니다.

- 로컬 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`에서 Nextest 14,312건, Native Skia 4,228건, Windows Native ABI 13건과 실제 WinUI 10건이 통과했습니다. [로컬 검증](../assets/issue8701-winui-native-remaining/README.md)
- 보호 문서 조건별 4,046쪽과 #9575 보존 비교의 448쪽을 확인했습니다. 같은 기준에서 보호 점수 하락이 없었고 #9575의 Native·WASM PNG는 서로 일치했습니다. [쪽별 증적](../assets/issue8701-winui-native-remaining/visual/verification.json)
- 제출 head `c93e017defbea4f91454f13218d8b4d736aa2dfd`에서 필수 Build & Test와 코드 범위에 해당하는 Actions가 성공했습니다. [CI](https://github.com/edwardkim/rhwp/actions/runs/46220752714) · [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/46220752590) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46220752707) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46220752702) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46220752717) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46220752711)

이 기록을 추가한 head에서는 GitHub의 필수 검사와 병합 가능 상태를 다시 확인합니다.
