# #6805 쪽 제한 자리차지 그림 검증

기여자가 공개한 익명화 [재현 원본](https://github.com/edwardkim/rhwp/issues/6805)을 저장소에 보존하고 독립 [한컴 2020 Print](../../../../pdf/issue6805/repro_floating_pic-2020.pdf)를 비교했다. [MCP 영수증](print-receipt.json). 입력과 PDF 해시는 영수증에 기록했다.

기준 SHA `24b460ac686e2a589c2578eca3c636b857eeba3b`, 보정 코드 `4fb8ca16d9`. 96 DPI raw 실루엣 판정. 두 backend 모두 6쪽이며 1·2쪽의 그림 소속을 복구했다. 3~6쪽은 기존 수준을 유지했다.

- Native [기준 전쪽 TSV](native/base/silhouette.tsv) · [후보 전쪽 TSV](native/fixed/silhouette.tsv) · [2쪽 review](native/fixed/review-002.png) · [2쪽 overlay](native/fixed/overlay-002.png).
- fresh WASM [기준 전쪽 TSV](wasm/base/silhouette.tsv) · [후보 전쪽 TSV](wasm/fixed/silhouette.tsv) · [2쪽 review](wasm/fixed/review-002.png) · [2쪽 overlay](wasm/fixed/overlay-002.png).

1·2·5쪽에서 Native와 fresh WASM이 각각 100.00%로 확인되어, 독립 PDF의 그림 bbox를 96 DPI로 환산한 좌표를 회귀 검사의 ±1px 기대값으로 사용했다.
