# PR #10274 리뷰 — fix(layout): 저장 세로 위치가 되감긴 글자처럼 취급 표의 쪽 경계 판정 수정

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10274) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `f73d8118fb3c021bd50bfc4d774eef2ac6fb0c75`, 체리픽 순서 2/16, 적용 전 `82ab6fed1b8141eb83c22be9812edaa9e2c84de0`, 적용 후 `45e677c162b92ebd7814da3ea4597891f3e7642b`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10274/applied-commits.txt)

## 변경과 검토 범위

바로 앞 유효 저장 줄보다 vpos가 되감긴 표의 단 영점 인증을 제한합니다. 앞 문단을 편집해 저장 위치가 무효화된 경우에는 해당 위치를 증거에서 제외합니다. 2쪽 제목과 3쪽 본문의 쪽 소속이 주요 대조입니다.

## 검증

검사 항목은 `rda_attachment_title_stored_tac_rewind`입니다.

### 156793348-attachment-title-rewind

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/rda-stored-tac-rewind/156793348-attachment-title-rewind.hwpx) · [한컴 Print PDF](../../../pdf/rda-stored-tac-rewind/156793348-attachment-title-rewind-2020.pdf)

#### Native

전 3쪽의 최저 점수는 99.98%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10274/rewind/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-stored-tac-rewind/head/native/348_silhouette.tsv)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/native/overlay-002.png)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/native/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/native/overlay-003.png)

#### fresh WASM

전 3쪽의 최저 점수는 99.98%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10274/rewind/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-stored-tac-rewind/head/wasm/348_silhouette.tsv)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/wasm/overlay-002.png)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10274/rewind/wasm/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10274/rewind/wasm/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10274/rewind/wasm/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10274/rewind/wasm/overlay-003.png)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
