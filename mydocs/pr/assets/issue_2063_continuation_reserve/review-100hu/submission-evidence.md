## CellBreak 통합 후보의 추가 검증

2026-12-10 KST에 최신 devel `1bba20e990bd61033342b83a9357049de132aec4`과 두 기여의 병합 트리를 대조했다. Native Skia와 브라우저 WASM의 제품 소스는 `bbd7bf55303caf1ee8f5383e8f36f05e0693e1fa`이다. `2b1c0978b1`은 회귀 측정 근거를 주석과 증적으로 추가했다.

Native는 release-test Skia의 직접 PNG 출력이며, WASM은 release cargo cdylib에 wasm-opt를 적용한 뒤 Chrome Canvas에서 출력했다. 조판 세대 2022, 96 dpi에서 pypdfium2로 래스터화한 독립 한컴 Print와 색상 경계 보정 전 2 px 실루엣을 비교했다. 문서별 공급 매니페스트를 따랐다. 농업직업교육 보고서는 지정된 `MG.TTF` 대신 `MunhwaGothicStd-Regular.otf`를 같은 순서로 두 비교 대상에 공급했다.

- 공개 대형 표는 한컴 2020 11.0.0.9172의 Hancom PDF Print, 인쇄 방법 0, 한 장씩 인쇄 경로로 다시 출력했다. 변환 작업 식별자는 `62ee1620-d366-4591-a7fa-2d983a2efdf1`이다. 기준과 후보 모두 162쪽이고, 40쪽의 마지막 행과 41쪽의 이어지는 첫 행이 같다. 후보는 5,277행을 순서대로 한 번씩 배치했다. [Print PDF](../../../../../pdf/issue2063/huge-cellbreak-hancom2020-print.pdf) · [Native 전쪽](huge-native.tsv) · [WASM 전쪽](huge-wasm.tsv)
- 회귀 표본 12쪽과 신규 103·93 HU 경계 표본 6쪽의 검사 대상 쪽과 전쪽 수치는 앞선 기록에 있다. 2쪽과 5쪽의 괘선, 마지막 행, 이어지는 머리행과 본문을 같은 배율에서 대조했다. [회귀 표본 기록](README.md) · [2쪽 Native 단독 겹침](visual/reserve-boundary-p002-native-overlay.png) · [2쪽 WASM 단독 겹침](visual/reserve-boundary-p002-wasm-overlay.png) · [5쪽 Native 검토](visual/reserve-boundary-p005-native-review.png) · [5쪽 WASM 검토](visual/reserve-boundary-p005-wasm-review.png)
- 종료 경계 대조군은 Native 99.85%·WASM 99.96% 이상, 뒤 본문 대조군은 Native 99.85%·WASM 99.88% 이상이며 각각 12쪽이다. 마지막 행과 뒤 문장이 12쪽에 유지됐다. 이 대조군은 공개 원본에서 만든 합성 검토 자료다. [종료 경계 입력](controls/terminal-boundary.hwpx) · [독립 Print](controls/terminal-boundary-2020.pdf) · [Native](controls/terminal-boundary-native.tsv) · [WASM](controls/terminal-boundary-wasm.tsv) · [뒤 본문 입력](controls/terminal-following-text.hwpx) · [독립 Print](controls/terminal-following-text-2020.pdf) · [Native](controls/terminal-following-text-native.tsv) · [WASM](controls/terminal-following-text-wasm.tsv)
- 보호 Native와 WASM 2,632쪽씩 점수와 PNG가 모두 devel과 같다. 기존 정본 하한 미달은 각각 420쪽·201쪽이다. 사용자는 이번 작업에서 같은 미달과 대체 글꼴 진단을 수용했다. 실제 출력이 달라진 쪽·점수 하락·누락은 각각 0쪽이다. [전쪽 대조](protected-comparison.tsv)
- 같은 호스트의 Node에서 wasm-opt를 적용한 두 cdylib 패키지를 차례대로 직접 호출했다. `HwpDocument` 생성과 쪽수 조회는 기준 322.54초·161쪽, 후보 21.01초·162쪽이었다. 각 패키지의 공개 API를 한 번씩 계측했고 다른 검증 작업도 병행됐다.

### 빌드와 주요 입력의 SHA-256

| 대상 | SHA-256 |
| --- | --- |
| Native Skia CLI | `79aa8df59c4c54d9635e74b276b48ee03d98e3d3df370197ceda9fc377344d77` |
| 최적화 WASM | `79bcd6f6e444f46a667953aff521c03aa0060b44268077e7f3a002ad5d803950` |
| 52,694셀 HWP | `47de1ce82472050a4c5f33ccab2a3eac2c7e55d0e2a688febd085f0b4c8320ca` |
| 한컴 2020 Print PDF | `7eaea5514ca19e1a74bca55597da7f4f24ecb8c3309659ed54ce1f9555818580` |
| [huge-native.tsv](huge-native.tsv) | `7c9287f9b680e2f0cf4ad19c5424e8ff95f4c7451d50f5c632af1bedd5b2a512` |
| [huge-wasm.tsv](huge-wasm.tsv) | `053ab24ad1f9456488150739cfa7822da7ac86a667466d2126181a81f46fb6e2` |
| [protected-comparison.tsv](protected-comparison.tsv) | `a21d550dc7c44cba69251091f60dee21c005d8c27303d0658db22b22b3272ef7` |
