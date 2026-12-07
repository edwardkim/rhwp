# #8311 조판 대조

표 세 개가 각각 한 쪽을 사용하며, 각 표의 10행이 순서대로 들어간다. 2·3쪽에서는 원본의 바깥 위 여백 141 HWPUNIT만 단의 시작점에 더한다. 제목을 편집해도 이 위치와 세 쪽의 행 순서를 유지한다. 기준 devel은 세 번째 표를 7행과 3행으로 나눠 네 번째 쪽까지 만들었다.

[이슈의 공개 재현 문서](https://gist.github.com/Ai-Saknb/1b57e39165d3d81374ded303882eb42b)를 한글 2020 (11.0.0.2130)에서 전체 쪽, 100%, A4, 한 장에 한 쪽으로 인쇄했다. 96 DPI PDFium 래스터와 인쇄 모드(호환 2022) Native Skia·fresh WASM Canvas2D 출력을 색상 경계 보정 전 2px 실루엣으로 대조했다.

기준 devel은 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`이다. 렌더러 소스는 Native `111b196625eb037b533b994664f918cc96d05a15`, fresh WASM `dd3df5a510358d8bac5fb21665d7b1f3e072b4fb`다.

- [stack.hwp](../../../../samples/issue8311/stack.hwp)와 [한컴 Print PDF](../../../../pdf/issue8311/stack-hwp-2020.pdf)는 3쪽이다. [Native TSV](stack-hwp-native.tsv)와 [fresh WASM TSV](stack-hwp-wasm.tsv)의 전쪽 최저값은 각각 100.00%, 100.00%다.
  원본 SHA-256 `55bf5ec3eef6430b8de0067a8b37c460213db0db1488f8d48192ffcd4981a55e`, PDF SHA-256 `15ab36290eb7dde0ba9bf2027e6b3f822e025d3875d52ba9e276471ab842794f`.
- [stack.hwpx](../../../../samples/issue8311/stack.hwpx)와 [한컴 Print PDF](../../../../pdf/issue8311/stack-hwpx-2020.pdf)는 3쪽이다. [Native TSV](stack-hwpx-native.tsv)와 [fresh WASM TSV](stack-hwpx-wasm.tsv)의 전쪽 최저값은 각각 100.00%, 100.00%다.
  원본 SHA-256 `89834cb6406717d68218729adb2b397eeab3a359ebab1f7fe56d5e662cf153b3`, PDF SHA-256 `ecae9316b069c2fcba7bb5e73cfe19ff6b6595264d5ab80057c851a849e82a5b`.

[Native 비교](native-review.png) · [Native 겹침 그림](native-overlay.png) · [fresh WASM 비교](wasm-review.png) · [fresh WASM 겹침 그림](wasm-overlay.png)
