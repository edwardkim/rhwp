# PR #10275 리뷰 — fix(wmf, layout): 일자리행정통계 차트의 대체 물음표와 표의 행 경계·위 여백 수정

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10275) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `2efe51ff49026300e5fbb73cda3e08190dda37bf`, 체리픽 순서 3/16, 적용 전 `45e677c162b92ebd7814da3ea4597891f3e7642b`, 적용 후 `dd7e5965b33f4123f6a4b8e4a1cc1b665019f6a2`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10275/applied-commits.txt)

## 변경과 검토 범위

WMF 대체 물음표는 전진량 0만으로 일괄 제거하지 않고 원문·장치 위치가 대응하는 내장 EMF를 확인합니다. 표의 닫는 행과 첫 저장 줄 뒤 위 여백을 함께 검토합니다.

## 검증

검사 항목은 `wmf_zero_advance_replacement_char`, `jobs_admin_stats_table_frames`입니다.

### 156793334-jobs-admin-stats-chart

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx) · [한컴 Print PDF](../../../pdf/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart-2020.pdf)

#### Native

전 66쪽의 최저 점수는 98.34%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10275/jobs/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 16개를 기록했습니다. [원 PR 제출 TSV](../assets/wmf-zero-advance-replacement-char/head/native/334_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10275/jobs/native/source-declines.json)

- 13쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-013.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-013.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-013.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-013.png)

- 14쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-014.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-014.png)

- 21쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-021.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-021.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-021.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-021.png)

- 48쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-048.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-048.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-048.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-048.png)

#### fresh WASM

전 66쪽의 최저 점수는 98.31%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10275/jobs/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 42개를 기록했습니다. [원 PR 제출 TSV](../assets/wmf-zero-advance-replacement-char/head/wasm/334_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10275/jobs/wasm/source-declines.json)

- 14쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-014.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-014.png)

- 21쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-021.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-021.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-021.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-021.png)

- 39쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-039.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-039.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-039.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-039.png)

- 48쪽 [RHWP raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-048.png) · [PDF raster](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-048.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-048.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-048.png)

## 원 PR head의 동일 조건 재출력

제출 표에 비해 낮았던 쪽은 원 PR head와 통합 후보를 같은 PDF·글꼴 공급·출력 경로로 다시 대조했습니다.
대조한 모든 쪽에서 후보의 두 자리 raw 실루엣 점수가 원 head와 같거나 높았습니다.

| 문서 | 경로 | 환경 | 동일 PNG | 대조 |
| --- | --- | --- | ---: | --- |
| jobs | Native | macOS | 66/66 | [원 head](../assets/integration_20261214_unassigned/10275/jobs/native/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10275/jobs/native/author-comparison/candidate.tsv) |
| jobs | fresh WASM | macOS | 66/66 | [원 head](../assets/integration_20261214_unassigned/10275/jobs/wasm/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10275/jobs/wasm/author-comparison/candidate.tsv) |

[쪽별 입력·출력 해시 및 조건](../assets/integration_20261214_unassigned/author-paired-audit.json)

## Merge 후 contributor PR comment 계획

WMF의 대체 물음표가 붙던 11쪽과, 14·21쪽의 행 높이 및 48쪽의 첫 조각 위 여백을 검증했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 일자리행정통계 차트와 표 11쪽 | Native | 99.73% | [raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-011.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-011.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-011.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-011.png) |
| 일자리행정통계 차트와 표 14쪽 | Native | 99.82% | [raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-014.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-014.png) |
| 일자리행정통계 차트와 표 21쪽 | Native | 99.81% | [raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-021.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-021.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-021.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-021.png) |
| 일자리행정통계 차트와 표 48쪽 | Native | 99.94% | [raw](../assets/integration_20261214_unassigned/10275/jobs/native/raw-048.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/native/pdf-048.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/native/review-048.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/native/overlay-048.png) |
| 일자리행정통계 차트와 표 11쪽 | fresh WASM | 99.72% | [raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-011.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-011.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-011.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-011.png) |
| 일자리행정통계 차트와 표 14쪽 | fresh WASM | 99.82% | [raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-014.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-014.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-014.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-014.png) |
| 일자리행정통계 차트와 표 21쪽 | fresh WASM | 99.74% | [raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-021.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-021.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-021.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-021.png) |
| 일자리행정통계 차트와 표 48쪽 | fresh WASM | 99.92% | [raw](../assets/integration_20261214_unassigned/10275/jobs/wasm/raw-048.png) · [pdf](../assets/integration_20261214_unassigned/10275/jobs/wasm/pdf-048.png) · [review](../assets/integration_20261214_unassigned/10275/jobs/wasm/review-048.png) · [overlay](../assets/integration_20261214_unassigned/10275/jobs/wasm/overlay-048.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 원문 물음표와 대응 EMF 위치·전진 0이 같이 확인된 WMF 대체 셀을 처리합니다. 행 경계와 그림 여백은 저장값을 사용합니다. |
| 측정·배치 일관성 | 충족 | WMF text_advances에서 SVG 구성을 거치는 경로와 stored_row_picture_frame에서 표 블록의 배치 준비까지 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 14·21·48쪽의 행 닫힘, 뒤따르는 내용과 전쪽 소속을 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 행 프레임에서 첫 유효 저장줄과 그 앞 여백을 확인했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
