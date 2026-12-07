# #7492 조판 대조

1쪽 표 셀에는 질문이 남고, 2쪽의 같은 표 셀에 답 문장과 겹치지 않는 그림 두 개가 들어간다. 기준 devel의 1쪽과 2쪽에는 각각 그림 1개와 2개가 있었다.

[이슈에 첨부한 원본](https://github.com/edwardkim/rhwp/issues/7492)를 한글 2024 (13.0.0.4225)에서 전체 쪽, 100%, A4, 한 장에 한 쪽으로 인쇄했다. 96 DPI PDFium 래스터와 인쇄 모드(호환 2024) Native Skia·fresh WASM Canvas2D 출력을 색상 경계 보정 전 2px 실루엣으로 대조했다.

기준 devel은 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`이다. 렌더러 소스는 Native `c4d0514c06ebb77d244a4de9b37356e92c2739cf`, fresh WASM `8536a65281923f7274b939d903eaa2921efd7111`다.

- [split_tac_repro.hwpx](../../../../samples/issue7492/split_tac_repro.hwpx)와 [한컴 Print PDF](../../../../pdf/issue7492/split_tac_repro-hwpx-2024.pdf)는 2쪽이다. [Native TSV](split-tac-native.tsv)와 [fresh WASM TSV](split-tac-wasm.tsv)의 전쪽 최저값은 각각 100.00%, 100.00%다.
  원본 SHA-256 `0c591005261574734de9065bdaca1bdbd1b69c88f34015eefc2963dd0a609c17`, PDF SHA-256 `9976f2131e38412f254d43920524a4ce819a1965f1673b826d2effa4a47d1e3a`.

[Native 비교](native-review.png) · [Native 겹침 그림](native-overlay.png) · [fresh WASM 비교](wasm-review.png) · [fresh WASM 겹침 그림](wasm-overlay.png)
