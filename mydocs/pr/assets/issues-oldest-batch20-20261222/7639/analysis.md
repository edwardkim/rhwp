# #7639 대형 표 행 탐색의 남은 반복 비용

최초 제보는 `samples/issue2063_huge_cellbreak_table.hwp` 5,277행, 52,694셀의 열기 및 셀 편집 지연이다. #7877·#7897에서 반복 검사 단일 순회, 행 색인과 화면 셀 조회를 개선했다. 이전 #7897의 161쪽 대 한컴 162쪽 차이도 현재 후보에서는 162쪽으로 일치한다. 2026-12-22 후보 `9c37a2db57`의 실제 Native `info`는 4.80초, local fresh WASM의 열기는 5.26초였다. `insertTextInCell(0,3,0,0,0,1,"가")` 세 번은 4.01/4.01/4.07초이며 모두 162쪽과 세 번의 글자 삽입을 보존했다.

Node CPU profile에서 편집 전체 30.77초 중 조판 30.71초, 분할 표 scan 17.73초, table height mapping 6.20초였다. 이 프로파일은 다른 빌드와 겹쳐서 시간은 절대 성능 비교에 사용하지 않는다. 반복 비용의 주요 함수는 `native_stored_row_has_text_frame_boundary`, `reflow_row_physical_minimum`, `ordinary_rowbreak_fragment_heights`, `scan_ordinary_row_step`, `stored_plain_restart_cut`, `row_has_continuing_reflow_minimum`, `stored_span_fragment_minimum`이다. #7897 이후 추가된 행 조회가 다시 전체 `table.cells`를 스캔한다.

기존 `table_rows_scope`, `cells_starting_on_row`, `indexed_row_cut_cell_order`와 `spanning_cells`를 사용하는 방식으로, 행 소속·정렬·rowspan 필터·측정 조건은 그대로 두고 조회에 필요한 후보만 탐색한다. 정렬 순서가 필요한 컷은 기존 stable column 순서를 사용한다. 원본 표의 변경 전후 쪽 수와 전쪽 출력, 편집 결과, 대표 셀 경계, 동일 환경 입력 시간을 검증한다.

첫 색인 전환 후 동일 호스트에서 다른 빌드를 멈춘 상태의 Native `info` 3회 wall time은 수정 전 4.42/4.44/4.27초, 수정 후 3.59/3.28/2.78초였다. 중앙값 4.42→3.28초. 수정 전 162쪽 전체 한컴 2020 Print Native 실루엣은 최저 99.59%이며 98% 미만 0쪽이다. 남은 프로파일 `measure_table_impl_with_storage`를 조사하니 저장 줄 없는 행 판정과 선언 높이 조회도 각 행에서 전체 셀을 다시 돌고 있었다. 동일한 원본 셀 순회에서 두 배열을 채우고 최종 선언 높이 원장까지 재사용한다.

두 번째 보정의 단독 Native 열기 실측(다른 빌드와 WASM 실행 종료 뒤)은 수정 전 4.49/4.37/4.26초, 수정 후 2.23/2.21/2.43초다. 중앙값 4.37→2.23초(약 49.0% 단축). 수정 전 fresh WASM 전 162쪽도 최저 99.59%, 154쪽 100.00%, 98% 미만 0쪽이다. 전체 설치 글꼴 자동 공급은 같은 패밀리의 full/small 중복으로 한도에 걸려, 실제 문서의 필요 패밀리에서 사용자 설치 34개 프로그램을 고정해 동일 조건으로 실행했다. 후보에서 같은 공급 목록을 사용한다.

최종 통합 SHA `e0ad4479da903dc4b66919b4acf0361c80f8230a`의 Native와 fresh WASM 모두 162쪽, 전쪽 최저 99.59%, 98% 미만 0쪽이다. 양쪽 모두 같은 환경의 개선 전 원본 출력과 픽셀 차이 0쪽 및 실루엣 하락 0쪽이다. [Native 일치](native-parity.json) · [WASM 일치](wasm-parity.json) · [Native 전쪽](native/huge-table/silhouette.tsv) · [WASM 전쪽](wasm/huge-table/silhouette.tsv).

최종 fresh WASM의 같은 Mac에서 수정 전/후를 교대로 각 3회 실행했고 매 실행에서 첫 셀 편집 3회를 확인했다. Native Skia 검사와 병행한 측정이며 단독 실행 시간으로 해석하지 않는다. 중앙값 열기 5.90→5.35초, 셀 편집 6.92→3.08초, 편집 전후 쪽수는 모두 162쪽이었다. 별도 조용한 호스트의 Native 열기 실측은 위의 4.37→2.23초를 사용한다. [WASM 교대 계측](wasm-performance.json).
