# #7349 WASM 증적 라벨 재검증

원 PR #7359는 통합 #7383에서 라벨 줄바꿈을 반영했다. 당시 WASM 증적이 생략되어 이슈가 열려 있었다. 최신 `devel` 7f3e46a7a5에서 기존 공개 화학물질 표시 기준 문서의 물리 14쪽을 같은 한컴 2020 PDF로 다시 비교했다. Native와 WASM 코드가 일치하는 고정 base 빌드를 사용했다.

WASM raw 100.00%. [raw](raw-014.png), [review](review-014.png), [overlay](overlay-014.png)의 제목과 하단 공식 판정값이 모두 잘림 없이 읽힌다. `LabelWrapTests`와 `OverlayLabelFitTests` 7건이 통과했다. [검증 기록](validation.json).
