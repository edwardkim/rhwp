# #9749 글 앞으로 띄운 셀 그림의 높이 소유권

기준 `25036b860d62d9ab1fa9a55805fe1931296e90f5`의 fresh WASM에서 원문 첨부 `repro.mjs`를 실행했다. B2 셀의 저장 높이는 원래 282HU였는데 `insertPictureInCell`과 `setCellPicturePropertiesByPath`로 그림을 글 앞으로 배치하면 HWPX에서 1899HU가 된다. 한컴의 `hc_front.hwpx` 및 재저장본은 모두 282HU였다. 한컴은 `flowWithText=1`도 보존하므로 이를 임의로 끄지 않는다.

셀 내부 그림 속성 변경 경로의 `sync_direct_owner_cell_for_picture`가 글 앞으로 배치한 그림도 `flowWithText`만으로 셀의 높이 요구로 간주한다. 글 앞·뒤의 비점유 그림은 셀 및 표 선언 높이를 바꾸지 않도록 한다. 자리차지·어울림 그림의 기존 높이 갱신은 유지한다. 기존 두 단계 API의 실제 저장 결과 B2의 282HU 및 flowWithText=1을 유지했다. 전체 선언 높이는 3846HU이며, 독립 한컴 저장본의 4263HU와 다르지만 한컴 Print PDF와의 출력 비교는 Native 100.00%였다. 표 선언 높이 규칙과 원자적 삽입 API는 원 이슈에서도 별도 논의 대상으로 제시되었다. [Native 검토](native/review_001.png) · [overlay](native/overlay_001.png) · [TSV](native/silhouette.tsv).

최종 fresh WASM의 HWP/HWPX 재열기 및 2회 재저장에서 B2 선언 높이 282HU, 글 앞으로 배치와 flowWithText=1을 유지했다. [저장 XML 대조](fresh-wasm-saved-xml.json).
