# #9803 평면 표의 셀 분할·전체 병합 뒤 저장 구조와 후속 문단

원 작성자의 첨부 `pr_flat_table_edit_repro.zip`의 `nested.hwpx`는 저장소 `tests/fixtures/issue_9803/nested.hwpx`와 동일하다. 원본은 바깥 2×2 표(41954×9176HU), 왼쪽 위 칸 내부 3×3 표, 모든 바깥 셀의 저장 높이 282HU다. 원 작성자가 기록한 한컴 2022(12.0.0.3747) 저장 실측값을 독립 구조 기대값으로 사용한다.

최신 기준 `25036b860d62d9ab1fa9a55805fe1931296e90f5` WASM 실제 원 함수 6개를 재실행했다. #10536에서 줄 삽입·삭제와 후속 문단 위치 보존을 보정한 앞의 4개는 이미 맞는다. B1을 두 줄로 나누면 저장 높이가 564HU, 새 두 칸은 각각 141HU로 줄어든다. 한컴은 전체 높이 9176HU, 새 칸 1282/6612HU를 적는다. 전체 병합은 하나의 셀이지만 열 수가 2(합친 셀 colSpan=2)로 남는다. 한컴은 1×1이다. 병합 후 표 높이는 둘 다 12694HU이고 한컴 후속 문단은 14860HU다.

원인은 셀 분할이 실제 7894HU의 행 프레임과 1282HU의 자기 내용 요구량을 고려하지 않고 저장된 빈 셀의 282HU 여백 합을 반으로 분배한 데 있으며, 전체 병합은 사용하지 않는 열 경계를 유지한다. 구조 보정은 편집 API의 정상 진입점과 기존 행·표 측정 및 후속 문단 이동 계약을 사용한다.

최소 글꼴 Native Skia 집중 회귀에서 원문 분할의 1282/6612HU 및 9176HU, 전체 병합의 1×1·12694HU·14860HU를 확인했다. HWP와 HWPX를 각각 두 차례 저장하고 재열어 표·셀의 구조 및 후속 위치를 다시 확인했다. #9146, #10462, #7515, #9767 등 기존 표 편집 대조를 포함한 집중 38건 전부 통과했다.

실제 Native CLI `edit split-cell-into` 및 `edit merge-cells`를 원본에 실행하여 `samples/issue9803/{split,merge}.hwpx`를 얻었다. 두 산출물의 구조를 원 작성자 한컴 2022 기록과 대조했다. 편집된 실제 산출물을 MCP 한컴 2020(11.0.0.9172) Hancom PDF Print로 각각 출력하여, 저장 결과가 한컴과 rhwp에서 동일하게 보이는지도 확인했다. 분할과 병합 모두 1쪽이고 Native raw 100.00%다. 구조의 독립 기대값은 원 작성자의 기록이며, 이 Print는 검증된 편집 산출물의 재열기·인쇄 대조다.

- [분할 Native TSV](native/split/silhouette.tsv) · [review](native/split/review_001.png) · [overlay](native/split/overlay_001.png)
- [병합 Native TSV](native/merge/silhouette.tsv) · [review](native/merge/review_001.png) · [overlay](native/merge/overlay_001.png)

최종 fresh WASM에서 위·아래 행 삽입, 2회 삽입, 삭제, 분할, 전체 병합 6종의 행·열 수 및 표 높이가 독립 한컴 실측값과 일치했다. [API 재생](fresh-wasm-replay.json) · [저장 XML 대조](fresh-wasm-saved-xml.json).

## 공개 모델 API 호환성

전체 최소 글꼴 회귀에서 `model::table::tests::test_merge_cells_2x2_full`은 기존 2×2 span을 기대했고, `test_split_cell_2x2_full`은 기존 병합 영역을 다시 4개 셀로 복구하는 모델 역연산을 검증했다. `Table::split_cell`의 공개 문서에도 `merge_cells`의 역연산임이 명시돼 있다. 원 이슈의 요구는 문서 편집 API인 `mergeTableCells`의 한컴 저장 격자 1×1이다. 따라서 모델 함수의 기존 계약은 유효하며, 전체 격자 정규화는 평면과 중첩 경로가 함께 호출하는 `DocumentCore::merge_table_cells_edit`에 위치시켜야 한다. 기존 두 검사 기대값은 그대로 유지한다.

기존 #7536의 실제 그림 칸 재현도 `mergeTableCells(0,12,0,0,0,1,0)` 뒤 인자 없는 `splitTableCell(0,12,0,0,0)`을 호출한다. #10543의 독립 한컴 2024 편집 인쇄 6쪽과 Native/WASM 100.00% 증거가 이 경로를 보호한다. 따라서 한 방향으로 병합한 단일 열·행의 span은 기존 역연산에 필요하므로 유지한다. #9803에서 독립적으로 확인된 다중 행·다중 열 전체 병합만 1×1로 정규화한다. [#7536 기존 검증](../../issues-oldest-batch06-20261219/issues/issue_7536_review.md).
