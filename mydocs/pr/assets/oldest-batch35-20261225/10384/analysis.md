# [#10384](https://github.com/edwardkim/rhwp/issues/10384) 저장 줄 없는 단일 표에서의 그림 오프셋

[선행 분석](../../../../working/task_m100_10384_stage1.md) · 분석 커밋 `03b3f978c8` · 수정 커밋 `f7caf9748e · 1282f26a45`

공개 합성 HWPX의 그림 왼쪽과 칸 내용 시작을 비교했다. 18969 HU를 중복으로 더하던 계산이 사라졌다. 기존 어울림 그림 더미는 계속 문단 오프셋을 소비한다.

제보의 비공개 원본은 확보하지 못했다.

[재현 기록과 원본 해시](../issue-proof.json) · [입력과 대표 이미지 해시](../inputs.json)

| 입력 | 경로 | 기준 → 후보 | 전쪽 TSV | 직접 확인 |
| --- | --- | ---: | --- | --- |
| 10384 | native | 45.48% → 100.00% | [기준](native/10384/base.tsv) · [후보](native/10384/candidate.tsv) | [review](native/10384/review_001.png) · [overlay](native/10384/overlay_001.png) |
| 10384 | wasm | 45.36% → 100.00% | [기준](wasm/10384/base.tsv) · [후보](wasm/10384/candidate.tsv) | [review](wasm/10384/review_001.png) · [overlay](wasm/10384/overlay_001.png) |
