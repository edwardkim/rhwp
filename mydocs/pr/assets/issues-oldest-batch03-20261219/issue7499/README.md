# #7499 현행 독립 재검증

원 이슈의 공개 합성 파일 생성 스크립트를 그대로 실행하고 `devel@11078aa600ff34219c5c9b3894cec379f3f91f62`에서 확인했다. 0.8.6 제보 당시의 다섯 항목을 각각 분리했다.

| 항목 | 현행 결과 |
| --- | --- |
| C1a·C1b 변경 추적 | 한컴 2024 Hancom PDF Print에서도 그림 2장이 출력되고 삭제 표식 속 글자가 검은색 일반 글자로 인쇄된다. 같은 원본의 Native raw C1a/C1b 모두 100.00%. 이 합성 입력에서 주장한 한컴과 rhwp의 차이는 확인되지 않는다. |
| C2a~e 자르기 | `imgDim`이 없는 경우까지 각 80×100 또는 160×50의 올바른 축별 crop이 생성된다. |
| C3 도형 채움 투명도 | alpha 1/64/128/255에서 각각 0.996/0.749/0.498/0.000 `fill-opacity`로 출력하며 선은 독립적으로 유지된다. |
| C4 쪽 끝 글자처럼 취급 그림 | 2쪽에 그림 한 장, overflow·overlap·offCanvas·textOverlap 모두 0. |
| C5 WebP PDF | 실제 CLI PDF 내보내기 성공, 두 이미지 포함. PNG 대조군도 성공. |

[기기 독립 인쇄 영수증 C1a](print-receipts/C1a.json) · [C1b](print-receipts/C1b.json) · [기하·SVG·PDF 결과 및 원본 해시](results.json).

- C1a [raw](tracked-picture/raw-001.png) · [PDF](tracked-picture/pdf-001.png) · [review](tracked-picture/review-001.png) · [overlay](tracked-picture/overlay-001.png).
- C1b [raw](tracked-text/raw-001.png) · [PDF](tracked-text/pdf-001.png) · [review](tracked-text/review-001.png) · [overlay](tracked-text/overlay-001.png).

C1은 제공된 합성 원본의 default Print에 한정한 판정이며 변경추적 편집 기능 전체를 검증한 것으로 표현하지 않는다.

최종 제품의 fresh WASM C1a/C1b 실제 Canvas Print도 각각 100.00%다. [C1a TSV](wasm/tracked-picture/silhouette.tsv) · [raw](wasm/tracked-picture/raw-001.png) · [review](wasm/tracked-picture/review-001.png) · [overlay](wasm/tracked-picture/overlay-001.png). [C1b TSV](wasm/tracked-text/silhouette.tsv) · [raw](wasm/tracked-text/raw-001.png) · [review](wasm/tracked-text/review-001.png) · [overlay](wasm/tracked-text/overlay-001.png).
