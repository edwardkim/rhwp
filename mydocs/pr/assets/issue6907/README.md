# #6907 바탕쪽 소속과 반복 저장 검증

[원인](cause.md) · [독립 한컴 인쇄 영수증](print-receipt.json) · [전쪽 비교 TSV](comparison.tsv) · [실행 및 입력 기록](visual-validation.json)

공개 예제 `master-page-section-carry.hwpx`의 매니페스트에서 바탕쪽을 모든 구역 뒤에 배치했다. 명시 참조가 있는 둘째 구역에만 바탕쪽을 둔 [반례](../../../../samples/issue6907/grouped-later-master.hwpx)와 [명시 참조가 없는 반례](../../../../samples/issue6907/grouped-without-refs.hwpx)를 한컴 2024 13.0.0.4225의 Hancom PDF 1.3.0.550 Print로 독립 출력했다(각 2쪽). 두 문서에서 Native와 fresh WASM의 원래 구역과 바탕쪽을 비교했다.

| 입력 | 물리 쪽 | devel Native | 후보 Native | devel WASM | 후보 fresh WASM |
| --- | ---: | ---: | ---: | ---: | ---: |
| 둘째 구역만 명시 참조 | 1 | 31.57% | 100.00% | 31.38% | 100.00% |
| 둘째 구역만 명시 참조 | 2 | 100.00% | 100.00% | 100.00% | 100.00% |
| 명시 참조 없음 | 1 | 31.57% | 100.00% | 31.38% | 100.00% |
| 명시 참조 없음 | 2 | 31.32% | 100.00% | 31.28% | 100.00% |

실제 WASM `exportHwpx` 두 번 재저장 뒤 두 문서 전쪽의 바탕쪽 소속과 Native/fresh WASM 100.00%를 확인했다. [반복 저장 기록](wasm-roundtrip.json). `exam_kor`, 편람 HWPX, 기존 바탕쪽 carry 및 이전 통합 저장본의 구역 소속은 기준과 같고 재저장으로도 유지됐다.

## 직접 시각 증적

- 둘째 구역만 명시 참조 1쪽. 기준 [review](base/native/grouped-later-master/review-001.png) · [overlay](base/native/grouped-later-master/overlay-001.png), 후보 Native [raw](candidate/native/grouped-later-master/raw-001.png) · [review](candidate/native/grouped-later-master/review-001.png) · [overlay](candidate/native/grouped-later-master/overlay-001.png), 후보 WASM [raw](candidate/wasm/grouped-later-master/raw-001.png) · [review](candidate/wasm/grouped-later-master/review-001.png) · [overlay](candidate/wasm/grouped-later-master/overlay-001.png).
- 정상 둘째 쪽. Native [review](candidate/native/grouped-later-master/review-002.png) · [overlay](candidate/native/grouped-later-master/overlay-002.png), WASM [review](candidate/wasm/grouped-later-master/review-002.png) · [overlay](candidate/wasm/grouped-later-master/overlay-002.png).
- 명시 참조 없음. Native [1쪽 review](candidate/native/grouped-without-refs/review-001.png) · [1쪽 overlay](candidate/native/grouped-without-refs/overlay-001.png) · [2쪽 review](candidate/native/grouped-without-refs/review-002.png) · [2쪽 overlay](candidate/native/grouped-without-refs/overlay-002.png), WASM [1쪽 review](candidate/wasm/grouped-without-refs/review-001.png) · [1쪽 overlay](candidate/wasm/grouped-without-refs/overlay-001.png) · [2쪽 review](candidate/wasm/grouped-without-refs/review-002.png) · [2쪽 overlay](candidate/wasm/grouped-without-refs/overlay-002.png).
