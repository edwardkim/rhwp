# 이슈 #7147 최신 devel 재검증

검증 기준 커밋 `d425b567b0326003fe6d78a168202b15476b395a`. 독립 데스크톱 한컴 Print PDF에 대한 Visual Sweep raw 판정이다. 실제로 검사한 각 쪽만 아래에 기록한다.

315쪽, 원본 표 pi934 물리94/95 두 조각, 기존 원본 행 높이/본문행 소속 회귀 실제 PASS, 두 쪽 Native/WASM 각각 100.00%, 이전 #7765 독립 2024 Print 동일 원본.

| 사례 | 출력 | 쪽 | raw | 증적 |
| --- | --- | ---: | ---: | --- |
| market | native | 94 | 100.00% | [raw](market/native/raw-094.png) · [review](market/native/review-094.png) · [overlay](market/native/overlay-094.png) |
| market | native | 95 | 100.00% | [raw](market/native/raw-095.png) · [review](market/native/review-095.png) · [overlay](market/native/overlay-095.png) |
| market | wasm | 94 | 100.00% | [raw](market/wasm/raw-094.png) · [review](market/wasm/review-094.png) · [overlay](market/wasm/overlay-094.png) |
| market | wasm | 95 | 100.00% | [raw](market/wasm/raw-095.png) · [review](market/wasm/review-095.png) · [overlay](market/wasm/overlay-095.png) |

## 입력 및 기준
- market — `samples/task2070/1130000-201900011_D0150004-1-002_2017년기준 시장구조조사.hwp`, `pdf/issue7755/market-2017-manual-print-2024.pdf`. [Native](market/native/validation.json) · [fresh WASM](market/wasm/validation.json).
