# #8312 조판 대조

같은 문단에 고정된 표가 원본 순서대로 1·2·3쪽에 놓이며 각 표의 10행이 보존된다. #8311의 수정까지만 적용한 출력에서는 세 표가 3→1→2 순서였다.

[이슈의 공개 재현 문서](https://gist.github.com/Ai-Saknb/1b57e39165d3d81374ded303882eb42b)를 한글 2020 (11.0.0.2130)에서 전체 쪽, 100%, A4, 한 장에 한 쪽으로 인쇄했다. 96 DPI PDFium 래스터와 인쇄 모드(호환 2022) Native Skia·fresh WASM Canvas2D 출력을 색상 경계 보정 전 2px 실루엣으로 대조했다.

기준 devel은 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`이다. 렌더러 소스는 Native `5758559480ce8795f450844fe40a3e4b516b4ad0`, fresh WASM `e0c25f22fb32333401cf9a32905a723aba3aeeaa`다.

- [order.hwp](../../../../samples/issue8312/order.hwp)와 [한컴 Print PDF](../../../../pdf/issue8312/order-hwp-2020.pdf)는 3쪽이다. [Native TSV](order-hwp-native.tsv)와 [fresh WASM TSV](order-hwp-wasm.tsv)의 전쪽 최저값은 각각 100.00%, 100.00%다.
  원본 SHA-256 `c613bcc5080231ac56b9797e44f35720e109682c823d0d491bdcee387f4db442`, PDF SHA-256 `b650c64eebab88ef4371ac4617ad19bfc68e3e046a49ee66fd8bdef802934ce1`.
- [order.hwpx](../../../../samples/issue8312/order.hwpx)와 [한컴 Print PDF](../../../../pdf/issue8312/order-hwpx-2020.pdf)는 3쪽이다. [Native TSV](order-hwpx-native.tsv)와 [fresh WASM TSV](order-hwpx-wasm.tsv)의 전쪽 최저값은 각각 100.00%, 100.00%다.
  원본 SHA-256 `cc5ae777ad1cb05844fcbd81c96cb2e2cb8f0aa18eebab5afdd4c9dedaeb9629`, PDF SHA-256 `770875bb07df9ef94179690fe9809daaba219f94cda5341d20aae7b1b473ebb1`.

[#8311의 두 원본](../issue8311/README.md)도 세 쪽씩 유지된다. 각 출력 경로의 전쪽 PNG 픽셀과 TSV가 #8311과 일치한다.

[Native 비교](native-review.png) · [Native 겹침 그림](native-overlay.png) · [fresh WASM 비교](wasm-review.png) · [fresh WASM 겹침 그림](wasm-overlay.png)
