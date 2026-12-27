# [PR #10947](https://github.com/edwardkim/rhwp/pull/10947)의 평가 절차 화살표

원 PR에서 함께 바뀌었다고 보고한 17쪽을 두 파일명으로 각각 열었다. 각 경로의 22쪽 중 17쪽만 비교했다. 두 HWP의 바이트는 같고 두 인쇄본은 파일 해시가 다르지만, 17쪽을 96 DPI로 출력한 기준 PNG는 동일했다. 같은 내용을 별개 문서 두 종의 개선으로 세지 않았다.

| 입력과 한글 2020 인쇄본 | 경로 | devel | 원 PR | 통합 후보 | 후보 비교 | 후보 겹침 |
|---|---|---:|---:|---:|---|---|
| [pic-in-head-01.hwp](../../../../../samples/pic-in-head-01.hwp) · [PDF](../../../../../pdf/pic-in-head-01-review-20261009-2020.pdf) | Native Skia | 99.99% | 100.00% | 100.00% | [비교](pic-in-head-01-native-p017-review.png) | [겹침](pic-in-head-01-native-p017-overlay.png) |
| pic-in-head-01.hwp | WASM Canvas2D | 99.99% | 100.00% | 100.00% | [비교](pic-in-head-01-wasm-p017-review.png) | [겹침](pic-in-head-01-wasm-p017-overlay.png) |
| [pic-in-table-01.hwp](../../../../../samples/pic-in-table-01.hwp) · [PDF](../../../../../pdf/pic-in-table-01-review-20261009-2020.pdf) | Native Skia | 99.99% | 100.00% | 100.00% | [비교](pic-in-table-01-native-p017-review.png) | [겹침](pic-in-table-01-native-p017-overlay.png) |
| pic-in-table-01.hwp | WASM Canvas2D | 99.99% | 100.00% | 100.00% | [비교](pic-in-table-01-wasm-p017-review.png) | [겹침](pic-in-table-01-wasm-p017-overlay.png) |

## 판정

원 PR과 통합 후보는 같은 경로에서 렌더링한 17쪽 PNG의 SHA-256이 일치했다. 평가 절차의 네 화살표 안쪽에서 짙은 회색으로 덮이던 부분이 밝아졌다. 일정 상자와 아래 평가 항목 표, 본문의 줄 배치는 유지됐다. 화살표 윤곽과 글자 가장자리에는 인쇄본과 색·굵기 차이가 남아 있다.

표는 [Visual Sweep](../../../../manual/verification/visual_sweep_guide.md#github-merge-comment)의 2px 이웃 raw 실루엣을 소수 둘째 자리까지 표시한다. 두 경로 모두 미일치가 11픽셀에서 1픽셀로 줄었다. 후보의 반올림 전 기록은 Native 99.99940%, WASM 99.99941%다. 실루엣만 측정해 별도 기하 분석의 후보 수는 집계하지 않았다. [결과표](pages.tsv)의 pixel match와 proxy는 자동 비교 보조값으로, 사람이 확인한 배치와 도형 판정을 대신하지 않는다.

## 대조 조건

- 기준 [459b81bd16](https://github.com/edwardkim/rhwp/commit/459b81bd16e189cff2e0bf623b572d94583b47c7), 원 PR [703f350541](https://github.com/edwardkim/rhwp/commit/703f3505418a4b4dc9f1ed99e4c79c8d04e3d22b), 후보 [de57376f03](https://github.com/edwardkim/rhwp/commit/de57376f03a5334741283321bf12b5bebf47db56)를 같은 글꼴과 인쇄본으로 다시 비교했다. 원 PR에 적힌 Native 99.51% → 99.64%는 작성자 환경의 수치다.
- 원본의 마지막 저장 제품은 한글 2022다. 저장소의 `*-review-20261009-2020.pdf` 두 건은 `pdfinfo`에서 Creator가 Hwp 2020, Producer가 Hancom PDF다. 이름이 `*-hwp-2020.pdf`인 인쇄본 두 건은 Creator가 Hwp 2022여서 제외했다.
- `scripts/visual_sweep.py`에 `--pages 17 --silhouette-only --rasterizer png --compat 2022 --dpi 96 --page-workers 1 --embed-fonts full`을 지정했다. 코드별 `--rhwp-bin`과 같은 15개 글꼴을 담은 `--font-path`를 사용하고, WASM은 해당 코드의 새 빌드를 `--wasm-pkg`로 지정했다. 로컬 WASM은 `wasm-pack --target web --no-opt`로 빌드했다.
- [실행 기록](checks.json)에 각 입력, PDF, 렌더러, WASM, 글꼴, 출력과 비교 이미지의 SHA-256을 남겼다. Native의 자동 웹 글꼴 대체 자원도 별도로 기록했다.
