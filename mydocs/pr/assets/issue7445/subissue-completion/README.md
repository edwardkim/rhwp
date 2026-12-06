# #7445 하위 이슈의 검증 자료

렌더링 소스 `5e1a5bfb713306d2bbc0ff1a9d0ee167e5bd1ec9`와 기준 `80d3dc3d3aea10b402c917de73eb306bee9fda6d`를 대조했습니다.
독립 한컴 Print PDF와 Native Skia 및 최적화 WASM Canvas의 96 DPI·2px raw 실루엣을 전쪽에서 비교했습니다.

| 이슈 | 원본 또는 대조군 | 쪽수 | Native 최저 | WASM 최저 |
| --- | --- | ---: | ---: | ---: |
| #8044 | chart-prep | 140 | 96.30% | 96.19% |
| #8044 | legend-width | 2 | 97.96% | 97.41% |
| #8044 | legend-font-size | 2 | 97.92% | 98.00% |
| #8044 | legend-font-face | 2 | 98.89% | 97.10% |
| #8046 | equations | 66 | 98.49% | 97.74% |
| #8047 | metafile | 1 | 100.00% | 100.00% |
| #8048 | stored-wide | 1 | 100.00% | 100.00% |
| #8048 | stored-narrow | 1 | 100.00% | 100.00% |
| #8230 | field-original | 3 | 100.00% | 100.00% |
| #8230 | field-center | 2 | 100.00% | 100.00% |
| #8230 | field-top | 2 | 100.00% | 100.00% |
| #8230 | field-bottom | 2 | 100.00% | 100.00% |

## 독립 기준

- #8044는 PrEP 원본과 기존 폭·글자 크기·글꼴 인쇄본을 사용했습니다. 원본의 변경 쪽은 26·27쪽입니다.
- #8046은 한컴에서 저장하고 인쇄한 259건의 수식 카탈로그를 사용했습니다. 수식 제목과 원본 컨트롤의 순서·쪽 소속을 검사합니다.
- #8047·#8048은 실제로 인쇄한 WMF·EMF와 중첩 셀 도형 원본을 사용했습니다. 같은 크기의 도형 두 개를 담은 넓은 셀과 좁은 셀을 비교했습니다.
- #8230의 2024 Print 대조군은 바깥 표 안에서 셀 단위로 분할합니다. 첫 셀 텍스트가 앞쪽에 남고 마지막 셀의 텍스트와 누름틀이 다음 쪽에 남는지 확인했습니다.

| #8230 입력 | 입력 SHA-256 | Print PDF SHA-256 |
| --- | --- | --- |
| [clickhere-split-wrapper-bottom-saved.hwpx](8230/clickhere-split-wrapper-bottom-saved.hwpx) | `604d827b0d907ddaf73da32936b5db1cafbb233e16e19b72ff1b241a5ea4b011` | `7b570f55877e5c6eab7cecf333d3ebb6adc76d4f25afcbff5de3bc4d8748e118` |
| [clickhere-split-wrapper-cell-break-saved.hwpx](8230/clickhere-split-wrapper-cell-break-saved.hwpx) | `d7ee07bd0f173ba842a623cf9d438d111d8c1e70688213491a5a04fd93557852` | `a41060f9093cb6e2a063305edfdf4b1d26bb38c2bf2eb8d42445ad957445437c` |
| [clickhere-split-wrapper-top-saved.hwpx](8230/clickhere-split-wrapper-top-saved.hwpx) | `ca2e4495bc3e3f82fae06f6bc3bd2818f7925c292010841055489f1e482e368b` | `790340979c6531aae645a22ef3bfbc98b1c8c7b46cc6f97f254d6447e8e330da` |

## 변경 영역 판독과 보호 검사

PrEP의 26·27쪽 raw 값은 Native에서 98.57%·99.47%에서 98.63%·99.52%로, WASM에서 98.40%·99.01%에서 98.45%·99.04%로 개선됐습니다. 전쪽 최저인 14쪽의 후보 PNG는 각 경로의 기준 PNG와 바이트가 일치했습니다. 폭·크기·글꼴 대조군의 확대 비교에서 범례 줄, 색상표, 막대 하단과 제목 위치를 확인했습니다. 각 경로의 글자 굵기와 윤곽에 작은 차이가 남았습니다.

기존 #6624의 묶은 세로 막대형은 이전 `-hwp-2020.pdf`와 `-2022.pdf` 파일로도 비교했습니다. 두 파일의 Creator는 `Hwp 2022`였으므로 기존 측정은 참고 자료로 보존했습니다. HWP와 HWPX의 차트 XML이 바이트 단위로 같음을 확인했고, 기본 스크립트 파일 두 개와 해당 참조만 제거한 HWPX 대조군을 Windows 한컴 2024 `13.0.0.4225`로 인쇄했습니다. 전처리 없이 1-up으로 인쇄된 새 기준에서 Native 99.57% → 99.69%, WASM 98.71% → 99.00%였습니다. 제목 잉크 범위는 Print 148–166px, 후보 Native와 WASM 150–166px였습니다. [새 기준 PDF, 영수증과 확대 비교](8044/6624/print-2024/) · [이전 비교](8044/6624/)

수식의 WASM 최저 56쪽은 벤젠 뒤 글자 배치이며 기준과 후보 PNG가 바이트 단위로 일치했습니다. 원본의 소수점, 근호, 관계 화살표, 행렬 정렬을 각각 확대해 확인했습니다.

기여자 공통 보호 문서 네 개의 Native/WASM 8건을 [전쪽 TSV와 비교 이미지](contributor-guard/)에서 확인할 수 있습니다. [편람 HWPX Native 383쪽](handbook-hwpx-native.tsv)은 정본 대비 하락 없이 통과했으며 최저값은 99.97%입니다.

등록 정본의 Native·fresh WASM 46개 조건에서 원본·Print PDF SHA-256, 출력 경로, 호환 모드, DPI 및 쪽을 대조했습니다. 페이지 비교 4,046건 중 174건이 개선되고 3,872건이 유지됐습니다. `sample10`의 연결 그림 세 개는 공급 기록의 해시와 일치하는 원본을 사용했습니다. [정본 보호 전쪽 대조 TSV](protected-comparison.tsv)

고정한 `upstream/devel`의 Native·WASM과 후보를 같은 원본·Print·글꼴 공급·호환 모드로 전쪽 대조했습니다. 448쪽 중 90쪽이 개선되고 358쪽이 유지됐으며, 기준에서 90% 미만인 25쪽은 모두 하한을 충족했습니다. [페이지별 변화](devel-comparison/comparison.tsv) · [기준 TSV](devel-comparison/base/) · [입력과 실행 파일의 해시](devel-comparison/manifest.json)
