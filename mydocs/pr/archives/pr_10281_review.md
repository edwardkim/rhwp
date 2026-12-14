# PR #10281 리뷰 — fix(layout): 한 문단에서 떠 있는 표와 인라인 표 사이의 간격 보존

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10281) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `bdb6e862202d56944d65877d92bd67526a3682a7`, 체리픽 순서 6/16, 적용 전 `01b44e5282417458da3bb162e9fcf2b68f1c0656`, 적용 후 `23e31737b7feef2754c346178a5441a89595f72e`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10281/applied-commits.txt)

## 변경과 검토 범위

한 문단의 떠 있는 선행 표와 인라인 표 줄을 따로 점유시키며, 선행 표의 양의 오프셋 위에 줄이 들어가는지는 공통 경로가 확인합니다.

## 메인터너 보정

체리픽 충돌에서 #10233의 설명과 선행 부동 표의 독립 배치 함수를 함께 보존했습니다.

## 검증

검사 항목은 `mixed_float_inline_table_flow`입니다.

### moe-grading-standards-2026

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../tests/fixtures/institution-rendering/moe-grading-standards-2026.hwpx) · [한컴 Print PDF](../../../pdf/institution-rendering/moe-grading-standards-2026-hwpx-2020.pdf)

#### Native

전 5쪽의 최저 점수는 99.99%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10281/institution/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/institution-091/native.tsv)

- 4쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/native/raw-004.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/native/pdf-004.png) · [review](../assets/integration_20261214_unassigned/10281/institution/native/review-004.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/native/overlay-004.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/native/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10281/institution/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/native/overlay-005.png)

#### fresh WASM

전 5쪽의 최저 점수는 99.99%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10281/institution/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/institution-091/wasm.tsv)

- 4쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/wasm/raw-004.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/wasm/pdf-004.png) · [review](../assets/integration_20261214_unassigned/10281/institution/wasm/review-004.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/wasm/overlay-004.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10281/institution/wasm/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10281/institution/wasm/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10281/institution/wasm/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10281/institution/wasm/overlay-005.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
