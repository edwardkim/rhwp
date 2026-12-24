# [#10426](https://github.com/edwardkim/rhwp/issues/10426) Studio 표·그림 끌어 놓기

## 원인과 수정

글자처럼 취급한 표와 그림을 다른 칸이나 본문으로 옮길 때 주변 줄과 칸 높이를 다시 계산하고 이동 한 건을 한 번의 실행 취소로 기록한다.

[선행 분석](../../../../../mydocs/working/task_m100_10426_stage1.md) · 분석 커밋 `da1b148b15` · 수정 커밋 `4b3e766fad`, `eec67c9db6`, `3d8cfc768a`

## 검증

합성 견본 여섯 건의 이동·저장·재열기를 확인했다. 자기 안으로의 이동은 거절했다. Chrome에서 받는 표의 높이가 11052에서 14916 HU로 늘고 Esc와 실행 취소로 원래 상태를 회복했다.

[재현 경로](../../../../../tests/cases/inline_control_move.rs) · [입력과 SHA-256](../inputs.json)

| 입력 | Native 최저 | WASM 최저 |
| --- | --- | --- |
| C_in_to_after | [100.00%](native/C_in_to_after/silhouette.tsv) | [100.00%](wasm/C_in_to_after/silhouette.tsv) |
| C_in_to_after 확대 | [Native](native/C_in_to_after/overlay_001.png) | [WASM](wasm/C_in_to_after/overlay_001.png) |
| C_in_to_before | [100.00%](native/C_in_to_before/silhouette.tsv) | [100.00%](wasm/C_in_to_before/silhouette.tsv) |
| C_in_to_before 확대 | [Native](native/C_in_to_before/overlay_001.png) | [WASM](wasm/C_in_to_before/overlay_001.png) |
| C_in_to_cell23 | [100.00%](native/C_in_to_cell23/silhouette.tsv) | [100.00%](wasm/C_in_to_cell23/silhouette.tsv) |
| C_in_to_cell23 확대 | [Native](native/C_in_to_cell23/overlay_001.png) | [WASM](wasm/C_in_to_cell23/overlay_001.png) |
| E_body_to_cell | [100.00%](native/E_body_to_cell/silhouette.tsv) | [100.00%](wasm/E_body_to_cell/silhouette.tsv) |
| E_body_to_cell 확대 | [Native](native/E_body_to_cell/overlay_001.png) | [WASM](wasm/E_body_to_cell/overlay_001.png) |
| F_pic_tac_out | [100.00%](native/F_pic_tac_out/silhouette.tsv) | [100.00%](wasm/F_pic_tac_out/silhouette.tsv) |
| F_pic_tac_out 확대 | [Native](native/F_pic_tac_out/overlay_001.png) | [WASM](wasm/F_pic_tac_out/overlay_001.png) |
| H_pic_tac_in | [100.00%](native/H_pic_tac_in/silhouette.tsv) | [100.00%](wasm/H_pic_tac_in/silhouette.tsv) |
| H_pic_tac_in 확대 | [Native](native/H_pic_tac_in/overlay_001.png) | [WASM](wasm/H_pic_tac_in/overlay_001.png) |

[이동·저장](../10426-clean.txt) · [Chrome](../studio-new-drag.txt)
