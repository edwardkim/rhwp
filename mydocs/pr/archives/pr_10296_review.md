# PR #10296 리뷰 — 수정: 칸 첫 빈 문단의 저장 앞 띠와 쪽을 채운 표 다음 쪽 첫 표의 앞 간격 (#10292)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10296) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `cd6ba75505ba2e2f28eaf7695b1b38e95b8b4aa9`, 체리픽 순서 13/16, 적용 전 `1dc17c3d5c127a76c63ee387ee7f0de2c35a68af`, 적용 후 `effa73adcd48d0813d5780190c4553ec333083cf`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10296/applied-commits.txt)

## 변경과 검토 범위

세로 가운데 칸의 빈 문단 전진을 실제 줄 위끝부터 계산하고, 쪽을 채운 표 다음의 vpos 0 재시작을 쪽 원점 증거로 받습니다. 원 제출 비교의 2쪽은 Native 94.37%, fresh WASM 94.24%이며, 작성자는 한컴 2020 Print의 ASCII 글꼴 프로그램 차이로 설명했습니다.

## 메인터너 보정

곱셈 기호의 자리를 굴림 글리프로 그릴 때도 원본이 지정한 한양신명조의 전진 폭을 유지하도록 보정했습니다. 기호 슬롯에 한컴바탕을 명시한 경우 U+25E6을 그 슬롯에 남겼습니다. 보정 커밋 `8ba31ba269`, `7634202727`입니다.

## 검증

검사 항목은 `issue_10292_cell_lead_page_top_table`입니다.

- [인쇄 글꼴과 전진 원인](../assets/integration_20261214_unassigned/10296/verification/maintainer-correction.md)

- [최소 글꼴 환경 집중 회귀](../assets/integration_20261214_unassigned/10296/verification/final-ukraine-regression-actual-suite.log)

- [10쪽 작은 빈 원의 공급 대조](../assets/integration_20261214_unassigned/10296/verification/p10-symbol-supplier-comparison.json)

### service_design_ukraine

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/issue10292/service_design_ukraine.hwp) · [한컴 Print PDF](../../../pdf/issue10292/service_design_ukraine-hancom2020.pdf)

#### Native

전 18쪽의 최저 점수는 99.87%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10296/ukraine/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10292/native/service_design_ukraine_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-001.png)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-002.png)

- 10쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-010.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-010.png)

- 14쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-014.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-014.png)

- 16쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-016.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-016.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-016.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-016.png)

- 17쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-017.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-017.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-017.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-017.png)

- 18쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-018.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-018.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-018.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-018.png)

#### fresh WASM

전 18쪽의 최저 점수는 99.77%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10296/ukraine/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10292/wasm/service_design_ukraine_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-001.png)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-002.png)

- 10쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-010.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-010.png)

- 14쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-014.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-014.png)

- 16쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-016.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-016.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-016.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-016.png)

- 17쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-017.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-017.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-017.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-017.png)

- 18쪽 [RHWP raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-018.png) · [PDF raster](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-018.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-018.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-018.png)

![10쪽 native overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-010.png)

![10쪽 wasm overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-010.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
