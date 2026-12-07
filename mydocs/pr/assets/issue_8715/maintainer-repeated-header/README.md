# 반복 머리행을 여는 어울림 표의 이어받기

[기존 HWP 입력](../../../../../samples/task1700/myeonjeok_wrap_10page.hwp)은 한컴 2010 저장본이다.
[한/글 2020 Hancom Print](../../../../../pdf/myeonjeok_wrap_10page-2020.pdf)는 10쪽이다.
[파일 해시와 인쇄 조건](print.json)

| 검증 경로 | 쪽수 | 기준 devel 5쪽 | 기준 devel 6쪽 | 메인터너 보정 5쪽 | 메인터너 보정 6쪽 | 보정 후 전쪽 최저 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native Skia | 10 | 53.06% | 52.47% | 100.00% | 100.00% | 100.00% |
| fresh WASM Canvas | 10 | 52.90% | 52.54% | 100.00% | 100.00% | 100.00% |

같은 공급 글꼴, 96 DPI, 경계 보정 전 2px 실루엣을 적용했다.
별도로 macOS 로컬 글꼴 목록을 공급한 Native에서는 5·6쪽이 99.93%·99.95%였고 전쪽 최저가 99.93%였다.
[기준 Native](base-native/silhouette.tsv) · [기준 WASM](base-wasm/silhouette.tsv) ·
[보정 Native](candidate-native/silhouette.tsv) · [보정 WASM](candidate-wasm/silhouette.tsv)

본문 위에서 반복 머리행을 다시 여는 조각의 첫 괘선은 바깥 위 여백 141HU를 반영한다.
행 118은 4·5쪽에 걸쳐 선언 높이 6202HU를 두 조각에 나눠 사용한다.
행 146은 주소 칸의 첫 저장 줄을 5쪽에 두고 저장 좌표가 0으로 새로 시작하는 줄부터 6쪽에 둔다.
남은 네 줄은 이어받은 상자 안에 순서대로 놓이고 그 다음 정상 행은 이 상자 바로 아래에서 시작한다.

`native_multirow_rowbreak_reopens_outer_top`을 typeset 예산과 partial paint가 함께 사용한다.
`stored_ordinary_row_remainder`부터 cursor의 `start_row_height_override`까지 같은 높이를 전달하고
다음 조각의 scan과 partial paint가 소비한다. 수정은 `5c85ebaae99072a5aafaee2c3f2b862877b3323e`다.
