# [#10790](https://github.com/edwardkim/rhwp/issues/10790) 인라인 도형 뒤의 줄바꿈

[선행 분석](../../../../working/task_m100_10790_stage1.md) · 분석 커밋 `2505fc25ff` · 수정 커밋 `38b05b2f3d · 29f95a59bd`

가용 폭이 부족하면 도형 뒤 첫 글자를 다음 줄에서 시작한다. 문단 중간에서 줄을 시작하는 도형도 같은 계약이다. 네 도형 옆의 글자 수 0·0·1·25를 인쇄본과 대조했다.

글자와 도형을 같은 줄에 배치할 여유가 있는 경우를 함께 검사했다.

[재현 기록과 원본 해시](../issue-proof.json) · [입력과 대표 이미지 해시](../inputs.json)

| 입력 | 경로 | 기준 → 후보 | 전쪽 TSV | 직접 확인 |
| --- | --- | ---: | --- | --- |
| 10790-hwpx | native | 97.70% → 100.00% | [기준](native/10790-hwpx/base.tsv) · [후보](native/10790-hwpx/candidate.tsv) | [review](native/10790-hwpx/review_001.png) · [overlay](native/10790-hwpx/overlay_001.png) |
| 10790-hwpx | wasm | 97.70% → 100.00% | [기준](wasm/10790-hwpx/base.tsv) · [후보](wasm/10790-hwpx/candidate.tsv) | [review](wasm/10790-hwpx/review_001.png) · [overlay](wasm/10790-hwpx/overlay_001.png) |
