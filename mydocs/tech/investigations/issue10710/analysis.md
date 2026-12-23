# #10710 OLE WMF의 목적 크기별 최소 펜 폭

[이슈 #10710](https://github.com/edwardkim/rhwp/issues/10710)은 [#10709 실물 81쪽 원본](../issue10709/analysis.md)의 25·28쪽 OLE 그림에서 재현했다. 독립 한컴 2020 Print의 WMF 선과 비교했다. WMF의 약 32,000 단위 창에서 1단위 펜을 목적 프레임에 그대로 축소하면 화면에 수백분의 1픽셀인 선으로 출력된다. 한컴 인쇄에서는 해당 선이 보인다. 실제 목적 그림 크기에서 최소 장치 픽셀 폭을 계산해 WMF의 SVG pen 폭으로 전달한다. 서로 다른 크기로 동일 원본을 쓰는 경우 변환 캐시도 목적 크기를 구분한다.

| 쪽 | 체리픽 직후 Native | Native 후보 | fresh WASM 후보 |
| ---: | ---: | ---: | ---: |
| 25 | 54.69% | 100.00% | 100.00% |
| 28 | 63.37% | 99.97% | 99.97% |

실제 문서의 Native 및 fresh WASM 전 81쪽 최저는 99.74%이며 98% 미만은 0쪽이다. [25쪽 Native 보정 전](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/native-before/review/review_025.png) · [25쪽 Native 보정 후](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/native-after/review/review_025.png) · [28쪽 WASM 보정 후](../../../pr/assets/issues-oldest-batch26-20261224/10709-10710/wasm-after/review/review_028.png). 기존 OLE WMF 회귀를 포함한 집중 회귀 11건이 통과했다. 새 실물 회귀는 25·28쪽의 WMF SVG를 읽고 원본 창과 목적 프레임에서 계산한 최소 두께 이상인지 확인한다.
