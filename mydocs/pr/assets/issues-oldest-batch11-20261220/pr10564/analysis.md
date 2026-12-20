# PR #10564 저장 리셋 앞 줄의 자리차지 개체

원 PR [#10564](https://github.com/edwardkim/rhwp/pull/10564), 작성자 `planet6897`, 원 head `107be2c549dca7025fd29c020c774beb533b56e0`, 통합 기준 `25036b860d62d9ab1fa9a55805fe1931296e90f5`. 원 코드·증적 커밋을 순서대로 체리픽했다. 담당 검토자는 jangster77이다.

기준 devel의 3쪽 출력은 문단 10의 리셋 전 문단 기준 자리차지 도형(3163HU)을 문단 전체 높이 판정에 포함한 결과다. 리셋 앞 줄의 흐름 점유 개체가 실제 차지하는 아래끝을 사용하여 이전 쪽에 남길 조건을 판단하는 원 PR 코드가 문제를 해결한다. 쪽·종이 기준 개체와 표·수식·양식 개체는 기존 경계의 제외 조건을 유지한다.

원 PR의 공식 비교 PDF는 `Hwp 2024 13.0.0.564` / `Hancom PDF 1.3.0.404` A4 2쪽이다. 원 PR에 포함된 해당 Print PDF를 동일 입력으로 재활용했다. 통합 최종 Native는 2쪽, 1쪽 99.77%, 2쪽 raw 98.47%로 원 PR 99.76%·98.47% 이상이다. 두 번째 쪽의 래스터 이미지 농도 차이는 보정 전 raw를 공식 판정값으로 적용했다.

- [Native TSV](native/silhouette.tsv)
- 1쪽 [raw](native/raw-001.png) · [PDF](native/pdf-001.png) · [review](native/review_001.png) · [overlay](native/overlay_001.png)
- 2쪽 [raw](native/raw-002.png) · [PDF](native/pdf-002.png) · [review](native/review_002.png) · [overlay](native/overlay_002.png)

동일한 입력·PDF의 fresh WASM은 1쪽 99.78%, 2쪽 98.47%로 원 PR 99.69%·98.47% 이상이다. 두 쪽의 전체 raw 기준을 유지했다. [WASM TSV](wasm/silhouette.tsv).

- 1쪽 [raw](wasm/raw-001.png) · [PDF](wasm/pdf-001.png) · [review](wasm/review_001.png) · [overlay](wasm/overlay_001.png)
- 2쪽 [raw](wasm/raw-002.png) · [PDF](wasm/pdf-002.png) · [review](wasm/review_002.png) · [overlay](wasm/overlay_002.png)
