# [#10788](https://github.com/edwardkim/rhwp/issues/10788) 칸 안 어울림 그림과 글

[선행 분석](../../../../working/task_m100_10788_stage1.md) · 분석 커밋 `2505fc25ff` · 수정 커밋 `cfb4dfc695 · 7dc3794c35`

최초 입력과 양 형식의 재열기에서 처음 두 줄은 그림 오른쪽, 나머지는 칸 왼쪽에서 시작한다. 원본의 왼쪽·오른쪽·문단 기준과 후속 문단의 글을 직접 확인했다.

동시에 여러 개체가 겹치는 경우는 이 검사에 포함하지 않았다.

[재현 기록과 원본 해시](../issue-proof.json) · [입력과 대표 이미지 해시](../inputs.json)

| 입력 | 경로 | 기준 → 후보 | 전쪽 TSV | 직접 확인 |
| --- | --- | ---: | --- | --- |
| 10788-hwp | native | 63.03% → 100.00% | [기준](native/10788-hwp/base.tsv) · [후보](native/10788-hwp/candidate.tsv) | [review](native/10788-hwp/review_001.png) · [overlay](native/10788-hwp/overlay_001.png) |
| 10788-hwp | wasm | 63.03% → 100.00% | [기준](wasm/10788-hwp/base.tsv) · [후보](wasm/10788-hwp/candidate.tsv) | [review](wasm/10788-hwp/review_001.png) · [overlay](wasm/10788-hwp/overlay_001.png) |
| 10788-hwpx | native | 86.68% → 100.00% | [기준](native/10788-hwpx/base.tsv) · [후보](native/10788-hwpx/candidate.tsv) | [review](native/10788-hwpx/review_001.png) · [overlay](native/10788-hwpx/overlay_001.png) |
| 10788-hwpx | wasm | 86.67% → 100.00% | [기준](wasm/10788-hwpx/base.tsv) · [후보](wasm/10788-hwpx/candidate.tsv) | [review](wasm/10788-hwpx/review_001.png) · [overlay](wasm/10788-hwpx/overlay_001.png) |

그림 양쪽의 글 조각을 한 줄로 예약하도록 [#8556의 실제 저장본과 인쇄본](../8556/analysis.md)도 대조했다. [선행 분석](../../../../working/task_m100_8556_stage2.md)과 [회귀 검사](../../../../../tests/cases/issue_8556_insert_picture_in_cell.rs)를 함께 기록했다.
