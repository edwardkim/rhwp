# [#10789](https://github.com/edwardkim/rhwp/issues/10789) 칸 그림 인라인 전환과 저장 줄

[선행 분석](../../../../working/task_m100_10789_stage1.md) · 분석 커밋 `2505fc25ff` · 수정 커밋 `cbdd732bc8 · e4f0daa4f8 · b40b64e590 · 6d8abc6eb3`

속성 전환 직후와 HWP·HWPX 재열기에서 그림은 표 안에 남고 첫 줄 끝은 483.9px에서 377.0px로 바뀌었다. 기존 HWP에 남은 1,000 HU 합성 줄을 다시 계산하고 문단 끝의 그림은 같은 폭의 앞줄을 유지한다.

2024 인쇄본에서 세 번째 그림은 마지막 글자 하나 뒤에 있다. 같은 HWP의 2020 인쇄에서는 그림이 칸 맨 왼쪽에 있어 인쇄본을 혼용하지 않았다.

[재현 기록과 원본 해시](../issue-proof.json) · [입력과 대표 이미지 해시](../inputs.json)

| 입력 | 경로 | 기준 → 후보 | 전쪽 TSV | 직접 확인 |
| --- | --- | ---: | --- | --- |
| 10789-hwp | native | 44.59% → 100.00% | [기준](native/10789-hwp/base.tsv) · [후보](native/10789-hwp/candidate.tsv) | [review](native/10789-hwp/review_001.png) · [overlay](native/10789-hwp/overlay_001.png) |
| 10789-hwp | wasm | 44.32% → 100.00% | [기준](wasm/10789-hwp/base.tsv) · [후보](wasm/10789-hwp/candidate.tsv) | [review](wasm/10789-hwp/review_001.png) · [overlay](wasm/10789-hwp/overlay_001.png) |

[원본 줄 배치](line-storage.json)에서 그림이 있는 네 문단의 높이는 모두 1,000 HU다. 첫 세 그림은 3,000 HU이고 네 번째는 5,000 HU다. 한컴 2024의 세 번째 그림 시작은 136.9px이며 한컴 2020에서는 123.9px다. 한컴 2020 재출력은 차이 확인용이며 기준 PDF는 제보의 한컴 2024 Print다.
