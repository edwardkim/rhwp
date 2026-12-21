# #10425 병합 셀만 걸치는 행의 편집 높이

제보자가 공개한 `span_only_row_repro.zip`의 원본 `s29-merged-big.hwpx`를 기준 fresh WASM에 넣고 C4 셀에서 `splitParagraphInCell`을 1회·5회 실행한 뒤 `exportHwpx`를 호출했다. 원본 표 높이 3946 HU, 기준 재저장 높이는 각각 5446·11846 HU이다. 제보자의 한/글 2022 실측 5546·11946 HU와 100 HU씩 다르다. 처음 쪽수 및 재열기 결과는 모두 1쪽이다.

`unresolved_row_default_hu`의 현재 0 HU 규약은 #8755 등 실제 저장 문서의 조판 근거와 연결돼 있다. `samples/issue8755/46551_road_traffic_rule_amendment.hwp`가 저장소에 있으므로 기존 저장 조판과 편집 후 재측정의 계약을 비교한다. 100 HU 규칙을 기존 저장 배치에 무조건 적용하는 변경은 피하고, 한/글 공식 인쇄 결과와 편집·재저장 높이에 의해 적용 범위를 확인한다. 한컴 2020 인쇄 요청은 진행 중이다.

기준: `upstream/devel` `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`. 현재 검증 브랜치 `review/integration-20261222-batch15`의 원 PR 적용 head는 `ab98d865872e2602cbb58fa0212fe36231a43fbb`이다.

회귀의 미편집 비교값은 표시 높이와 저장 선언 높이를 구별한다. `s29-emptyrow-two.hwpx`의 선언 높이는 9999 HU이며 기준판의 무편집 HWPX 저장 후에도 9999 HU이다. 표시 높이 4046 HU를 저장 검사 기준으로 잘못 쓴 단언을 9999 HU로 정정한다.
