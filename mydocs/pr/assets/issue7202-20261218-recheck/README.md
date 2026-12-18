# 이슈 #7202 최신 devel 재검증

검증 기준 커밋 `d425b567b0326003fe6d78a168202b15476b395a`. 독립 데스크톱 한컴 Print PDF에 대한 Visual Sweep raw 판정이다. 실제로 검사한 각 쪽만 아래에 기록한다.

Native/fresh WASM p81 98.94/98.95. 실제 nested cell path 0:831,13:0,1:0:6에서 최초 및 13→14pt 적용 후 render tree 끝 의견 존재, 원본 텍스트 보존 및 82쪽 유지. 재저장 결과 추적 가능.

| 사례 | 출력 | 쪽 | raw | 증적 |
| --- | --- | ---: | ---: | --- |
| regulatory | native | 81 | 98.94% | [raw](regulatory/native/raw-081.png) · [review](regulatory/native/review-081.png) · [overlay](regulatory/native/overlay-081.png) |
| regulatory | wasm | 81 | 98.95% | [raw](regulatory/wasm/raw-081.png) · [review](regulatory/wasm/review-081.png) · [overlay](regulatory/wasm/overlay-081.png) |

## 입력 및 기준
- regulatory — `samples/76076_regulatory_analysis.hwp`, `pdf/issue1891/76076-original-hwp-exact-2024-20261005.pdf`. [Native](regulatory/native/validation.json) · [fresh WASM](regulatory/wasm/validation.json).

[현재 WASM 글자 크기 재적용 결과](edit-size-validation.json)에서 최초·13pt·14pt 모두 끝의 의견과 원문을 보존한 것을 확인할 수 있다.
