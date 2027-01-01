# PR #11109 검토 — 표를 붙이고 문단을 옮긴 뒤의 행 높이

[원 PR](https://github.com/edwardkim/rhwp/pull/11109) · [이슈 #11073](https://github.com/edwardkim/rhwp/issues/11073) · [두 건의 통합 검증](../assets/table-pair-20270101/README.md)

## 반영 범위

turbobit의 `17fde2f0b5190c5d752ac03b4175d36d7ab45856`을 먼저 반영했다.
`edf99d495816490330344e90a1c3076bffb9af44` 기준에서 이 세 커밋에 충돌은 없었다.

| 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 1 | `bd6ddcc650f6e1707047f9668261272ffa0b69a5` | `f8e668ebc8` |
| 2 | `5fa8c5e58766e936402a35442fe05f78d14c2beb` | `ab7387a2da` |
| 3 | `17fde2f0b5190c5d752ac03b4175d36d7ab45856` | `738e9566c4` |

[선행 표 조판 수정 #11224](pr_11224_review.md)와 #11107의 재열기 수정이 반영된 기준판에서 재검토했다.
붙인 문단의 높이 400인 임시 줄을 보존하는 실험은 제외했다. 새 표와 같은 방식으로 줄을 다시 구성한다.
빈 문단의 행 분할과 그 뒤의 그림은 [#11114 검토](pr_11114_review.md)에서 함께 검증했다.

## 주장별 검증

- `clipboard.rs`에서 붙이기로 문단 수가 바뀌면 뒤 표의 측정값도 이동한다. `table_ops.rs`, `text_editing.rs`, `hwpctrl_sets.rs`의 삽입·제거·이동을 확인했다. `MeasuredSection::shift_for_move`는 옮길 문단의 표를 보존하고 나머지 인덱스를 조정한 뒤 새 위치에서 문단과 컨트롤 순으로 정렬한다. 이전 행 높이의 하한이 다른 표에 적용되던 원인이다.
- [회귀 검사](../../../tests/cases/issue_11073_pasted_table_row_heights.rs) 4건은 기준판에서 실패하고 코드 후보 `f9b515af07`에서 모두 통과했다. 높이가 커지는 표와 작아지는 표 양쪽에서 붙이기, 쪽·단 나누기, 표 나누기·합치기와 양방향 이동을 실행해 편집 중의 표와 HWP로 다시 연 표의 높이를 대조했다.
- [13개 문서의 편집 경로](../assets/table-pair-20270101/edits.tsv)에서 붙이기와 새 표 넣기의 여섯 경로별 쪽수가 모두 같았다. 붙인 직후 `kps-ai.hwp`는 81쪽에서 한글 인쇄와 같은 78쪽으로, #5699는 52쪽에서 50쪽으로 바뀌었다. 워드 호환 #8582는 1쪽을 유지했다.
- Studio HWP와 HWPX 재열기는 각각 13건 모두 인쇄 쪽수와 일치했다. 편집 중 3건과 어댑터 없는 HWP 2건은 기준판에서도 다른 사례다. 원 작성자의 2,831개 열기 전수 비교는 원 PR의 기록이다. 이번 독립 검증 범위는 공통 기록에 명시했다.

## 시각 검토

[공개 HWP](../../../samples/pasted-table-heights/pasted-table-heights.hwp)와 [한글 2024 인쇄본](../../../pdf/pasted-table-heights/pasted-table-heights-2024.pdf)의 1·2쪽을 대조했다.
[Native](../assets/table-pair-20270101/paste-native-p1.png)와 [fresh WASM](../assets/table-pair-20270101/paste-wasm-p1.png) 모두 2px raw가 쪽마다 100.00%다.
첫 두 표와 뒤 표의 행 간격, 2쪽의 이어지는 행과 끝 문장을 확인했다. [제출값 대비 하락은 0행](../assets/table-pair-20270101/scores.tsv)이다.

로컬 검토 결과는 두 건을 함께 제출하는 범위에 적용한다. 승인과 병합은 통합 PR의 별도 절차다.

## 통합 검토 결과

[통합 PR #11312 검토](pr_11312_review.md)에서 보정본을 승인했다. 제출 커밋의 필수 CI가 통과했다.
