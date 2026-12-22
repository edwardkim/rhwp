# #7639 대형 표 행 탐색의 남은 반복 비용

최초 제보는 `samples/issue2063_huge_cellbreak_table.hwp` 5,277행, 52,694셀의 열기 및 셀 편집 지연이다. #7877·#7897에서 반복 검사 단일 순회, 행 색인과 화면 셀 조회를 개선했다. 이전 #7897의 161쪽 대 한컴 162쪽 차이도 현재 후보에서는 162쪽으로 일치한다. 2026-12-22 후보 `9c37a2db57`의 실제 Native `info`는 4.80초, local fresh WASM의 열기는 5.26초였다. `insertTextInCell(0,3,0,0,0,1,"가")` 세 번은 4.01/4.01/4.07초이며 모두 162쪽과 세 번의 글자 삽입을 보존했다.

Node CPU profile에서 편집 전체 30.77초 중 조판 30.71초, 분할 표 scan 17.73초, table height mapping 6.20초였다. 이 프로파일은 다른 빌드와 겹쳐서 시간은 절대 성능 비교에 사용하지 않는다. 반복 비용의 주요 함수는 `native_stored_row_has_text_frame_boundary`, `reflow_row_physical_minimum`, `ordinary_rowbreak_fragment_heights`, `scan_ordinary_row_step`, `stored_plain_restart_cut`, `row_has_continuing_reflow_minimum`, `stored_span_fragment_minimum`이다. #7897 이후 추가된 행 조회가 다시 전체 `table.cells`를 스캔한다.

기존 `table_rows_scope`, `cells_starting_on_row`, `indexed_row_cut_cell_order`와 `spanning_cells`를 사용하는 방식으로, 행 소속·정렬·rowspan 필터·측정 조건은 그대로 두고 조회에 필요한 후보만 탐색한다. 정렬 순서가 필요한 컷은 기존 stable column 순서를 사용한다. 원본 표의 변경 전후 쪽 수와 전쪽 출력, 편집 결과, 대표 셀 경계, 동일 환경 입력 시간을 검증한다.
