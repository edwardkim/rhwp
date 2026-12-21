# #7204 물리 25쪽 PartialTable 하단 초과 재검증

원 제보와 같은 SHA-256의 교체 입력으로 최신 `devel`을 검사했다. 64쪽,물리 25쪽의 `pi=161` 표 상자는 y240.4~1028.9px이며 본문 하단 1046.9px보다 18px 위에서 끝난다. 25쪽의 overflow/off-canvas/text-overlap은 모두 0이다. 전쪽 진단에 남은 6건은 별도 쪽(1·2·29·30·48·49)의 오른쪽 15.4px 초과이며 원 제보의 하단 초과와 구별한다.

#7765의 전쪽 검증에서 채택한 같은 SHA 원본의 글꼴 공급 한컴 2024 Print PDF를 사용했다. Native 24·25·26쪽 99.75%, 98.08%, 100.00%, WASM 99.83%, 98.11%, 100.00%. [Native TSV](native/silhouette.tsv) · [WASM TSV](wasm/silhouette.tsv) · [좌표와 진단](validation.json).

- 25쪽 Native [raw](native/raw-025.png) · [review](native/review-025.png) · [overlay](native/overlay-025.png)
- 25쪽 WASM [raw](wasm/raw-025.png) · [review](wasm/review-025.png) · [overlay](wasm/overlay-025.png)
