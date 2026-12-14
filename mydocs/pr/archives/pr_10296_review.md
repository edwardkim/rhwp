# PR #10296 리뷰 — 수정: 칸 첫 빈 문단의 저장 앞 띠와 쪽을 채운 표 다음 쪽 첫 표의 앞 간격 (#10292)

## 최종 판정

**메인터너 보정 후 수용 가능 — #10292 해결 범위의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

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

## Merge 후 contributor PR comment 계획

1·14쪽 배치 개선을 반영했습니다. 2쪽과 뒤쪽 금액 계산에서 곱셈 기호의 원본 전진 폭을 보존하고, 명시된 기호 슬롯이 10쪽의 작은 빈 원을 공급하도록 메인터너 보정을 추가했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 용역설계서의 원래 대상과 기호 보정 1쪽 | Native | 100.00% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-001.png) |
| 용역설계서의 원래 대상과 기호 보정 2쪽 | Native | 99.98% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-002.png) |
| 용역설계서의 원래 대상과 기호 보정 10쪽 | Native | 99.96% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-010.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-010.png) |
| 용역설계서의 원래 대상과 기호 보정 14쪽 | Native | 99.97% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-014.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-014.png) |
| 용역설계서의 원래 대상과 기호 보정 17쪽 | Native | 99.87% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/native/raw-017.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/native/pdf-017.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/native/review-017.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/native/overlay-017.png) |
| 용역설계서의 원래 대상과 기호 보정 1쪽 | fresh WASM | 100.00% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-001.png) |
| 용역설계서의 원래 대상과 기호 보정 2쪽 | fresh WASM | 99.96% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-002.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-002.png) |
| 용역설계서의 원래 대상과 기호 보정 10쪽 | fresh WASM | 99.95% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-010.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-010.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-010.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-010.png) |
| 용역설계서의 원래 대상과 기호 보정 14쪽 | fresh WASM | 99.97% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-014.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-014.png) |
| 용역설계서의 원래 대상과 기호 보정 17쪽 | fresh WASM | 99.86% | [raw](../assets/integration_20261214_unassigned/10296/ukraine/wasm/raw-017.png) · [pdf](../assets/integration_20261214_unassigned/10296/ukraine/wasm/pdf-017.png) · [review](../assets/integration_20261214_unassigned/10296/ukraine/wasm/review-017.png) · [overlay](../assets/integration_20261214_unassigned/10296/ukraine/wasm/overlay-017.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 칸의 빈 줄 위끝과 꽉 찬 표 뒤 쪽 영점을 구별합니다. 기호 슬롯 전진 보정은 독립 Print에 근거합니다. |
| 측정·배치 일관성 | 충족 | table_layout·stored_page_origin에서 실제 쪽 배치까지, 원본 전진을 소비하는 text_measurement를 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 꽉 찬 표 다음 쪽 첫 표의 영점과 본문 점유를 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 세로 가운데 칸의 빈 줄, 곱셈 기호, 작은 빈 원을 각각 지면과 대조했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
