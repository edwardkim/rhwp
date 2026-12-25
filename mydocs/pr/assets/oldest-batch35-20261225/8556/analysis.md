# #8556 저장본과 #10788 조판의 경계

[분석](../../../../working/task_m100_8556_stage2.md) · [기존 PR](../../../archives/pr_8595_review.md) · [통합 PR](../../../archives/pr_8725_review.md) · [저장본](../../../../../samples/issue8556/21868765_cell_picture_insert.hwp) · [한컴 2020 인쇄본](../../../../../pdf/issue8556/21868765_cell_picture_insert-2020.pdf)

같은 저장본을 최신 devel과 통합 후보에서 열었다. 그림 양쪽 글을 두 줄로 계산한 중간 후보의 4쪽과 본문 초과 1건은 보정 후 5쪽과 0건으로 돌아왔다. 원래의 33번과 34번 경계도 유지했다. 3행의 예약 높이와 실제 배치 높이는 모두 41.1px다. [쪽수·행 높이·MCP 영수증](result.json) · [회귀 검사](../../../../../tests/cases/issue_8556_insert_picture_in_cell.rs)

| 경로 | 최저 | 전쪽 TSV | 대표 이미지 |
| --- | ---: | --- | --- |
| native | 98.81% | [devel](native/8556/base.tsv) · [후보](native/8556/candidate.tsv) | 1쪽 [review](native/8556/review_001.png) · [overlay](native/8556/overlay_001.png) / 2쪽 [review](native/8556/review_002.png) · [overlay](native/8556/overlay_002.png) / 4쪽 [review](native/8556/review_004.png) · [overlay](native/8556/overlay_004.png) |
| wasm | 98.97% | [devel](wasm/8556/base.tsv) · [후보](wasm/8556/candidate.tsv) | 1쪽 [review](wasm/8556/review_001.png) · [overlay](wasm/8556/overlay_001.png) / 2쪽 [review](wasm/8556/review_002.png) · [overlay](wasm/8556/overlay_002.png) / 4쪽 [review](wasm/8556/review_004.png) · [overlay](wasm/8556/overlay_004.png) |
