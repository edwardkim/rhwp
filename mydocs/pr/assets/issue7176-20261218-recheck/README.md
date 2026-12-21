# 이슈 #7176 최신 devel 재검증

검증 기준 커밋 `d425b567b0326003fe6d78a168202b15476b395a`. 독립 데스크톱 한컴 Print PDF에 대한 Visual Sweep raw 판정이다. 실제로 검사한 각 쪽만 아래에 기록한다.

302쪽, 원래 주장 42·43·89·90의 Native/fresh WASM 각각100.00, 89쪽 그림 소속 및 다음 문단 89쪽3줄/90쪽1줄 동일. 이전 기준 PDF 실제 2020.

| 사례 | 출력 | 쪽 | raw | 증적 |
| --- | --- | ---: | ---: | --- |
| roadmap | native | 42 | 100.00% | [raw](roadmap/native/raw-042.png) · [review](roadmap/native/review-042.png) · [overlay](roadmap/native/overlay-042.png) |
| roadmap | native | 43 | 100.00% | [raw](roadmap/native/raw-043.png) · [review](roadmap/native/review-043.png) · [overlay](roadmap/native/overlay-043.png) |
| roadmap | native | 89 | 100.00% | [raw](roadmap/native/raw-089.png) · [review](roadmap/native/review-089.png) · [overlay](roadmap/native/overlay-089.png) |
| roadmap | native | 90 | 100.00% | [raw](roadmap/native/raw-090.png) · [review](roadmap/native/review-090.png) · [overlay](roadmap/native/overlay-090.png) |
| roadmap | wasm | 42 | 100.00% | [raw](roadmap/wasm/raw-042.png) · [review](roadmap/wasm/review-042.png) · [overlay](roadmap/wasm/overlay-042.png) |
| roadmap | wasm | 43 | 100.00% | [raw](roadmap/wasm/raw-043.png) · [review](roadmap/wasm/review-043.png) · [overlay](roadmap/wasm/overlay-043.png) |
| roadmap | wasm | 89 | 100.00% | [raw](roadmap/wasm/raw-089.png) · [review](roadmap/wasm/review-089.png) · [overlay](roadmap/wasm/overlay-089.png) |
| roadmap | wasm | 90 | 100.00% | [raw](roadmap/wasm/raw-090.png) · [review](roadmap/wasm/review-090.png) · [overlay](roadmap/wasm/overlay-090.png) |

## 입력 및 기준
- roadmap — `samples/issue5941/1490000-201600081_roadmap_research.hwp`, `pdf/issue7382-regression-review/1490000-201600081_roadmap_research-2020.pdf`. [Native](roadmap/native/validation.json) · [fresh WASM](roadmap/wasm/validation.json).
