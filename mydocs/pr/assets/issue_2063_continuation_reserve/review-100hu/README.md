# CellBreak 표 조각의 100 HU 끝 여유 검증

2026-12-10 KST에 두 표본을 한컴 2020 Print와 직접 대조했다.
검증 소스는 `devel` `1bba20e990bd61033342b83a9357049de132aec4`에 #10134와 #10135 `169f37404943259367bc2cabcd1cbcd34f1a0eb7`를 합친 `bbd7bf55303caf1ee8f5383e8f36f05e0693e1fa`이다.
병합 시뮬레이션의 표 측정 단계는 `83a36659cd4e12fff0a11bdaca419699d5b2205c`이다.
Native는 Skia가 포함된 release-test 빌드다. WASM은 release의 cdylib을 wasm-opt로 최적화하고 Chrome Canvas에서 실행했다.
두 출력은 96dpi에서 pypdfium2로 래스터화한 독립 Print와 같은 쪽을 대조했다.
`silhouette_raw_match_percent`는 색상 경계 보정 전 2px 실루엣 일치율이다.

| 표본 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| 회귀 표본 | 12 | [99.85%](reg-native.tsv) | [99.96%](reg-wasm.tsv) |
| 103·93 HU 경계 표본 | 6 | [99.88%](reserve-boundary-native.tsv) | [99.95%](reserve-boundary-wasm.tsv) |

103 HU가 남는 표는 Print와 후보에서 2쪽에 27행·3쪽에 10행을 배치한다.
93 HU가 남는 표는 5쪽에 26행·6쪽에 8행을 배치한다.
130 HU 후보는 첫 표 2쪽의 마지막 행을 넘기고, 기존 devel은 둘째 표 5쪽에 한 행을 더 넣는다.
첫 표와 둘째 표의 행 이월을 각각 대조해 두 오차를 구분했다.

| 입력·독립 Print 경로 | SHA-256 |
| --- | --- |
| [`samples/issue2063_continuation_bottom_reserve.hwpx`](../../../../../samples/issue2063_continuation_bottom_reserve.hwpx) | `122ecec418fcac8380f73321066efe9b78ecfc167bacd83d542ab405a8fd826a` |
| [`pdf/issue2063_continuation_bottom_reserve-2020.pdf`](../../../../../pdf/issue2063_continuation_bottom_reserve-2020.pdf) | `8b76da0f8634b6946c772a6536700e6ecfcf230c4f354cdbbc937d125bdb08d4` |
| [`samples/issue2063_continuation_reserve_boundary.hwpx`](../../../../../samples/issue2063_continuation_reserve_boundary.hwpx) | `d3a4c7b6e1fd5e8dd783a05c956984e8ad8575fce3af1c08363ae6f746a8b216` |
| [`mydocs/pr/assets/issue_2063_continuation_reserve/pdf/issue2063_continuation_reserve_boundary-2020.pdf`](../../../../../mydocs/pr/assets/issue_2063_continuation_reserve/pdf/issue2063_continuation_reserve_boundary-2020.pdf) | `43a6afe934e66dc5484886fd746d437102447d6d590e707ca9e3f4a9c8c4ca28` |
