# #7288 현행 2행 1열의 CellBreak 유효 반례

같은 60줄 첫 행 모형의 2020 Hancom PDF 진단 인쇄와 현재 제품을 직접 비교했다. 값 0과 2는 전쪽 100.00%이고 값 1의 실제 원인은 첫 행의 새 쪽 이월 후 분할 여부다. 1쪽은 한컴의 빈 쪽에 RHWP가 첫 12줄을 배치한다. 2쪽 한컴은 1줄부터 첫 행을 통째로 얹고 용지 경계에서 그리기를 자르는 반면 RHWP는 13줄부터 이어진다. 3쪽 한컴은 두 번째 빈 행만 배치하고 RHWP는 53~60줄과 두 번째 행을 배치한다. 원본의 나머지 글자는 저장본에 유지된다.

`src/renderer/typeset/table/block/prepare.rs`의 `keep_oversized_cell` 조건은 `row_count == 1 && table.col_count == 1 && table.cells.len() == 1`에만 실제 fresh-page 높이를 검사한다. 2×1이고 첫 행이 새 쪽 자체보다 큰 유효 반례는 이 조건을 통과하지 않아 `can_intra_split` 경로로 돌아간다. 원자 셀 경계의 실제 의미에 맞는 일반화 검토가 필요하다. 저장 내부 분할 증거를 존중하는 계약과 복잡한 병합 셀/다단/각주 조건을 유지하므로 단순 전체 can_intra_split off는 검증 없이 적용할 수 없다.

기존 `70bda3b898e9c9b48edccb2a8f57db13130b77ab`에서 1×1의 새 쪽을 넘는 셀을 원자적으로 취급했음을 확인했다. 값 0/2의 전쪽 및 20줄의 정상 3가지 모드를 독립 양성 대조군으로 유지한다.

## 후속 수정 경계 (2026-12-18 11:19 KST)

현재 `prepare.rs` 1157행의 새 쪽 초과 셀 예외는 1×1 표 전체에만 적용된다. 2행1열 반례의 첫 행 이월은 기존 준비 단계에서 같은 원자 초과 단위로 처리할 수 있지만 `can_intra_split`을 전체 표에서 끄면 이후 정상 행의 저장 컷·독립 child 예외까지 바뀔 수 있다. `scan/runner/row_step.rs`의 `RowEntryQuery::split_gate`가 실제 행의 `intra_row_cut_here`를 소비하는 지점에서 저장 cut 또는 독립 child flow 여부와 물리 fresh-page 단위의 초과를 분리하여 검사한다. 1×1 예외의 기존 분기와 2×1 oversized row0를 동일한 원자 행 조건으로 연결하는 방법을 우선 검증한다. `None`과 `RowBreak` 모드, 20줄이 통째로 들어가는 경우, 저장 split, 후속 행 소유가 대조군이다. 현재는 다른 회귀 검증 실행 중이라 제품 소스를 변경하지 않았다.

## 보정 결과

첫 행의 실제 fresh-page 예산보다 큰 단일 셀 원자 단위만 이월하고, 후속 행이 각각 새 쪽에 들어가는 단순 1열 셀 구조로 기존 1×1 예외를 확장했다. 기존 저장 내부 분할, 독립 child flow 및 병합 셀 조건은 보존했다. 60줄 CellBreak는 한컴 2020의 물리 1쪽 빈 쪽, 2쪽 첫 행, 3쪽 둘째 행과 일치했다. 20줄 3모드, 60줄 다른 두 모드를 같은 원본·PDF로 대조했다.

- 수정 전 CellBreak 60줄 Native 0.00/82.04/16.07%, fresh WASM 0.00/82.06/16.08%.
- 보정 후 Native/fresh WASM 각각 6종 전14쪽 모두 100.00%.
- 실제 원점은 PDF x117.217, y136.011px에 대응하는 RHWP x117.2, y136.0px이며 둘째 행 하단 PDF 160.944px, RHWP 161.0px이다. 첫 과대 행의 용지 밖 잘림은 독립 Print와 같은 동작으로 저장 내용과 구분한다.
- [Native 전쪽 판정](native-validation.json) · [WASM 전쪽 판정](wasm-validation.json). 대표 물리 2쪽 [Native review](native/oversize-mode1/review-002.png) · [overlay](native/oversize-mode1/overlay-002.png) · [WASM review](wasm/oversize-mode1/review-002.png) · [overlay](wasm/oversize-mode1/overlay-002.png).

진단 Print는 Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550을 실제 사용했다. 영수증 전처리 표식이 있어 정본 보호 기준을 바꾸지 않았다.

과대 CellBreak 첫 행의 실제 원본 영역은 용지보다 높으므로, 제품 진단은 해당 절단 의도를 포함해 overflow 1, offCanvas 1을 보고한다. 실제 인쇄의 물리 2쪽도 용지 끝에서 잘리며 그 다음 쪽에는 둘째 빈 행만 그려진다. 겹침, 글줄 이탈, 텍스트 겹침은 각각 0건이다. 기존 문서의 진단 기준을 변경하지 않았으며 저장된 60줄은 모두 유지하는 회귀를 추가했다.
