# #10041 최종 제출본의 인쇄 대조

9개 목표 문서의 Native Skia와 최적화 WASM 출력을 같은 원본의 한컴 인쇄 PDF와 96 DPI에서 비교했다. 각 출력에서 647쪽을 확인했다. 기준 `devel`은 `3e53eba9f0`이다. 최종 실행 파일·글꼴과 31종 전체의 결과는 [검증 원장](../README.md)에 있다.

[TSV 목록](tsv-index.tsv)은 입력 문서·인쇄 PDF·쪽수·실행 경로별 원본 TSV 36개와 바이트 수, SHA-256을 연결한다. TSV는 측정 도구가 기록한 바이트 그대로다. 함께 보관한 gzip JSON은 로컬 절대 경로를 파일명으로 바꾼 측정 매니페스트다. 색인에서 원 매니페스트와 공개 파일의 해시를 각각 확인할 수 있다. 편람 HWPX와 구역 머리말 대조 문서의 기준 WASM은 동일한 렌더러·입력·글꼴 순서·인쇄 PDF로 생산한 기존 출력에서 쪽별 PNG 해시까지 대조해 사용했다.

| 독립 인쇄와 차이가 있는 쪽 | Native 비교 | 브라우저 WASM 비교 | 확인한 위치 |
| --- | --- | --- | --- |
| 그림 문서 2쪽 | [97.90%](figures/flow11/native/review.png) | [97.89%](figures/flow11/wasm/review.png) | 그림 아래 점선과 캡션의 세로 위치 |
| 표 각주 문서 1쪽 | [97.35%](figures/cell-footnotes/native/review.png) | [97.31%](figures/cell-footnotes/wasm/review.png) | 마지막 행의 하단 괘선이 Native에서 인쇄보다 11px 위에 있음 |

이 두 쪽 모두 최종 후보의 점수와 PNG가 같은 환경에서 확인한 기준과 일치했다. 이번 PR에서는 이 두 쪽의 기존 인쇄 차이를 수용했다. [그림별 정량 비교](figure-metrics.tsv) · [공통 보호 검사 4종](contributor/README.md)
