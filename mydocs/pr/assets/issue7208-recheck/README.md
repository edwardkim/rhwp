# #7208 미병합 작업본의 표 하단 초과 재검증

최신 `devel` 7f3e46a7a5 및 원래 입력을 기준으로 2.0px 공차에서 `layout-anomaly`를 재실행했다. 5쪽, overflow·off-canvas·overlap·text-overlap 0건. 이전 제보의 물리 3쪽 +12.48px 하단 초과가 없다.

기존 독립 한컴 2020 Print PDF 5쪽과 비교했다. Native 전쪽 최저 99.55%, WASM 전쪽 최저 99.54%. 물리 3쪽 Native 99.68%, WASM 99.69%. [Native TSV](native/silhouette.tsv) · [WASM TSV](wasm/silhouette.tsv) · [검증 기록](validation.json).

- 3쪽 Native [raw](native/raw-003.png) · [review](native/review-003.png) · [overlay](native/overlay-003.png)
- 3쪽 WASM [raw](wasm/raw-003.png) · [review](wasm/review-003.png) · [overlay](wasm/overlay-003.png)

기존 기준과 공차를 수정하지 않고 현재 동작을 확인했다.
