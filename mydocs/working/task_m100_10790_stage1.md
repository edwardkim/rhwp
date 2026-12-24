# #10790 글자처럼 취급한 도형 뒤의 첫 글자

[재현 절차](https://github.com/edwardkim/rhwp/issues/10790)의 10pt 글과 폭 41800 HU 사각형을 사용했다. `d687ae289f`의 fresh WASM에서 편집 직후와 HWP·HWPX 재열기 모두 첫 글자의 끝이 683.7px다. 본문 끝은 680.3px다. [한컴 2024 인쇄본](https://raw.githubusercontent.com/turbobit/rhwp/8d3085afa8655b7d9674474d91513750a40c99c6/mydocs/pr/assets/wide-inline-shape/wide-inline-shape-before-2024.pdf) 기준 첫 줄은 도형만 차지하고, 다음 줄에서 글이 시작한다. 원본 HWPX의 1쪽 raw는 Native와 WASM 모두 97.70%다.

편집 중 `try_reflow_line_segs_impl`은 인라인 그림과 양식만 개별 슬롯을 갖는 프레임으로 다시 채운다. 도형을 다음 글자에 합쳐 측정하면 줄 시작에서 둘을 나눌 수 없다. 저장 줄 없는 도형이 이미 사용하는 프레임의 대상 판정을 편집에도 적용한다. 41800·42300 HU에서 도형만 첫 줄에 놓고 41000 HU에서는 한 글자를 남기는 경계를 함께 검증한다. 기존 캡션과 별도 배치 개체는 전용 흐름에 둔다.
