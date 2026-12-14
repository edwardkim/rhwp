# PR #10276 리뷰 — fix(renderer): 홀로 놓인 이체자 선택자의 전진 폭과 표 다음 줄의 그림 위치 수정

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10276) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `16848b70c4972a4a03d66e2a6b19b32187e09171`, 체리픽 순서 4/16, 적용 전 `dd7e5965b33f4123f6a4b8e4a1cc1b665019f6a2`, 적용 후 `3e21afd7416813dbeaf30194d0769d67aec2e5c8`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10276/applied-commits.txt)

## 변경과 검토 범위

기저 한자 없이 홀로 놓인 IVS의 전각 전진을 적용하고, 기저와 선택자가 서식 경계로 나뉜 경우에는 결합 측정합니다. 같은 문단에서 표 뒤에 오는 그림은 앞 표의 저장 첫 줄 원점을 사용합니다.

## 검증

검사 항목은 `orphan_ivs_fullwidth_advance`입니다.

### 156793376-orphan-ivs-bullet

Hwp 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 · compat 2022 · 96 DPI. [원본](../../../samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx) · [한컴 Print PDF](../../../pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet-2020.pdf)

#### Native

전 5쪽의 최저 점수는 99.35%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10276/ivs/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 2개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-orphan-ivs-advance/head/native/376_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10276/ivs/native/source-declines.json)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/native/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/native/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/native/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/native/overlay-002.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/native/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/native/overlay-005.png)

#### fresh WASM

전 5쪽의 최저 점수는 99.36%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10276/ivs/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 2개를 기록했습니다. [원 PR 제출 TSV](../assets/rda-orphan-ivs-advance/head/wasm/376_silhouette.tsv)
동일 조건 재측정 대상으로 추적합니다. [하락한 쪽](../assets/integration_20261214_unassigned/10276/ivs/wasm/source-declines.json)

- 2쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/wasm/raw-002.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/wasm/pdf-002.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/wasm/review-002.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/wasm/overlay-002.png)

- 5쪽 [RHWP raw](../assets/integration_20261214_unassigned/10276/ivs/wasm/raw-005.png) · [PDF raster](../assets/integration_20261214_unassigned/10276/ivs/wasm/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/wasm/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/wasm/overlay-005.png)

## 원 PR head의 동일 조건 재출력

제출 표에 비해 낮았던 쪽은 원 PR head와 통합 후보를 같은 PDF·글꼴 공급·출력 경로로 다시 대조했습니다.
대조한 모든 쪽에서 후보의 두 자리 raw 실루엣 점수가 원 head와 같거나 높았습니다.

| 문서 | 경로 | 환경 | 동일 PNG | 대조 |
| --- | --- | --- | ---: | --- |
| ivs | Native | macOS | 5/5 | [원 head](../assets/integration_20261214_unassigned/10276/ivs/native/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10276/ivs/native/author-comparison/candidate.tsv) |
| ivs | fresh WASM | macOS | 5/5 | [원 head](../assets/integration_20261214_unassigned/10276/ivs/wasm/author-comparison/source.tsv) · [후보](../assets/integration_20261214_unassigned/10276/ivs/wasm/author-comparison/candidate.tsv) |

[쪽별 입력·출력 해시 및 조건](../assets/integration_20261214_unassigned/author-paired-audit.json)

## Merge 후 contributor PR comment 계획

3쪽 첫 줄의 고립 IVS 전각 전진과 빈 네모, 5쪽 표 다음 그림의 위치를 확인했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 농촌진흥청 IVS 글머리와 그림 3쪽 | Native | 99.35% | [raw](../assets/integration_20261214_unassigned/10276/ivs/native/raw-003.png) · [pdf](../assets/integration_20261214_unassigned/10276/ivs/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/native/overlay-003.png) |
| 농촌진흥청 IVS 글머리와 그림 5쪽 | Native | 99.76% | [raw](../assets/integration_20261214_unassigned/10276/ivs/native/raw-005.png) · [pdf](../assets/integration_20261214_unassigned/10276/ivs/native/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/native/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/native/overlay-005.png) |
| 농촌진흥청 IVS 글머리와 그림 3쪽 | fresh WASM | 99.36% | [raw](../assets/integration_20261214_unassigned/10276/ivs/wasm/raw-003.png) · [pdf](../assets/integration_20261214_unassigned/10276/ivs/wasm/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/wasm/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/wasm/overlay-003.png) |
| 농촌진흥청 IVS 글머리와 그림 5쪽 | fresh WASM | 99.77% | [raw](../assets/integration_20261214_unassigned/10276/ivs/wasm/raw-005.png) · [pdf](../assets/integration_20261214_unassigned/10276/ivs/wasm/pdf-005.png) · [review](../assets/integration_20261214_unassigned/10276/ivs/wasm/review-005.png) · [overlay](../assets/integration_20261214_unassigned/10276/ivs/wasm/overlay-005.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 기저 한자가 없는 IVS에는 전각 전진을 적용합니다. 기저와 선택자가 서식 경계에서 나뉘어도 결합을 유지합니다. |
| 측정·배치 일관성 | 충족 | line_breaking·stored_lines_runs의 전진과 text_measurement, Native Skia·SVG·Canvas의 사용 지점을 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 표 다음 그림의 저장 원점과 쪽수를 대조했습니다. IVS 자체에는 분할 상태가 없습니다. |
| 줄 소속과 점유 높이 | 충족 | IVS의 저장줄 전진과 표 뒤 그림의 저장 첫 줄을 확인했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
