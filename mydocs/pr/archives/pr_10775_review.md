# PR #10775 검토 — 수정: 표 둘레의 쪽 경계 다섯 원인을 한/글과 맞춤 (#10737~#10741)

## 최종 판정

**메인터너 보정 후 수용 가능.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

다섯 문서에서 앵커와 표의 쪽 이동이 인쇄본과 일치했다. 원 PR과 같은 Mac에서 다시 출력한 86쪽의 PNG와 수치가 일치했다.


검토한 원 head `71d471139d274ffcb250f87fd0db05eb70828dfc` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10775](https://github.com/edwardkim/rhwp/pull/10775) · planet6897 · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `71d471139d274ffcb250f87fd0db05eb70828dfc`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `71d471139d274ffcb250f87fd0db05eb70828dfc` | `b12260706a3ec4641cb71432a7382f9376f45be8` |


통합 순서 8번째로 고유 커밋 26개 중 20번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 6건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51600799117)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

빈 문단, 표 앵커, 쪽 전체를 차지한 행, 개행 뒤 개체, 칸 안의 겹친 표에 대해 다섯 문서의 쪽 경계를 비교한다.

## 원 head와 동일 환경에서 재검증

원 제출 환경보다 낮은 쪽을 확인해 동일 Mac에서 원 head와 누적 후보를 다시 출력했다. 다섯 문서 43쪽의 Native와 fresh WASM PNG 및 페이지별 일치율이 모두 같았다. 383쪽 편람의 Native 원 제출값도 보호문서 검사에서 전쪽 일치했다. 제출한 TSV 16개의 줄 끝을 `4ee292adcd`에서 LF로 정리하고 512개 측정값은 그대로 보존했다.


## 메인터너 보정과 별도 원본 확인

공개 파생본의 단색 그림으로는 원본 #10739의 사진 압축 차이가 드러나지 않았다. [원본 4개 및 합성본의 해시와 전쪽 수치](../assets/oldest-batch34-20261225/10775/independent-inputs.json)를 비교했다. 사진이 포함된 원본은 로컬에서만 대조했다. #10737·#10738·#10740 원본은 두 경로에서 모두 99.12% 이상이다.

#10739 원본 5쪽은 Native 75.00%와 WASM 75.04%였다. 그림의 왼쪽 545열이 용지 밖에 있고 한컴은 3295열을 네 띠로 나누어 전송했다. `843d469b30`에서 전송 폭을 수정했다. `d7496800ca`에서 압축 품질을 조정한 뒤 합성본에서 색 수가 다른 띠가 같은 품질로 저장되는 반례를 확인했다. `f078eea72b`에서 띠마다 전송할 열의 색을 세도록 고쳤다. 원본 5쪽은 Native 99.75%, WASM 99.74%로 개선됐다.

[합성 HWPX](../../../tests/fixtures/issue10739/10739-device-edge.hwpx)와 [한컴 2020 인쇄본](../../../pdf/issue10739/10739-device-edge-2020.pdf)을 [회귀 검사](../../../tests/cases/issue_10298_cropped_bmp_print_bands.rs)로 대조했다. 합성본 5쪽은 양쪽 모두 100.00%다. 원 PR의 공개 비교 자료에서는 PNG가 그대로 유지됐다.

## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

## 시각 대조

96dpi, 인쇄 프로필, 2px 이웃 raw 실루엣을 소수 둘째 자리까지 비교했다. 기준판에 추가 쪽이 있으면 PDF에 대응하는 쪽을 비교하고 추가 쪽 수를 별도 기록했다.

| 문서 | 경로 | 기준 → 후보 쪽수 | 기준 → 후보 최저 | 제출본 | 원 head 재실행 | 기준 TSV | 후보 TSV | 대표 이미지 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| approval-heading-before-table | native | 5 → 4 | 94.99 → 99.95% | [approval-heading-before-table_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/native/approval-heading-before-table_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/overlay_003.png) · [review](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/review_003.png) |
| approval-page-break-tail | native | 6 → 5 | 0.00 → 100.00% | [approval-page-break-tail_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/native/approval-page-break-tail_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/review_001.png) |
| county-tax-forms | native | 20 → 19 | 0.08 → 99.70% | [county-tax-forms_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/native/county-tax-forms_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/overlay_002.png) · [review](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/review_002.png) |
| press-line-break-before-shape | native | 10 → 9 | 4.91 → 99.92% | [press-line-break-before-shape_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/native/press-line-break-before-shape_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/overlay_002.png) · [review](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/review_002.png) |
| press-single-row-rowbreak | native | 8 → 6 | 0.74 → 99.44% | [press-single-row-rowbreak_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/native/press-single-row-rowbreak_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/review_001.png) |
| approval-heading-before-table | wasm | 5 → 4 | 95.13 → 99.87% | [approval-heading-before-table_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/wasm/approval-heading-before-table_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/overlay_003.png) · [review](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/review_003.png) |
| approval-page-break-tail | wasm | 6 → 5 | 0.00 → 100.00% | [approval-page-break-tail_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/wasm/approval-page-break-tail_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/review_001.png) |
| county-tax-forms | wasm | 20 → 19 | 0.08 → 99.70% | [county-tax-forms_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/wasm/county-tax-forms_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/overlay_002.png) · [review](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/review_002.png) |
| press-line-break-before-shape | wasm | 10 → 9 | 5.04 → 99.92% | [press-line-break-before-shape_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/wasm/press-line-break-before-shape_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/overlay_002.png) · [review](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/review_002.png) |
| press-single-row-rowbreak | wasm | 8 → 6 | 0.74 → 99.39% | [press-single-row-rowbreak_silhouette.tsv](../../../mydocs/pr/assets/issue_10737/wasm/press-single-row-rowbreak_silhouette.tsv) | [original](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/original.tsv) | [base](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/review_001.png) |

입력 및 인쇄본의 경로·SHA-256·출력 도구와 검토 커밋은 [입력 확인](../assets/oldest-batch34-20261225/inputs.json)에, 경로별 글꼴 공급 목록의 해시와 쪽별 PNG 해시는 [전쪽 비교](../assets/oldest-batch34-20261225/page-comparison.json)에 기록했다.
- [approval-heading-before-table.hwpx](../../../samples/issue10738/approval-heading-before-table.hwpx) · [approval-heading-before-table-2020.pdf](../../../pdf/issue10738/approval-heading-before-table-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022
- [approval-page-break-tail.hwpx](../../../samples/issue10737/approval-page-break-tail.hwpx) · [approval-page-break-tail-2020.pdf](../../../pdf/issue10737/approval-page-break-tail-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022
- [county-tax-forms.hwp](../../../samples/issue10741/county-tax-forms.hwp) · [county-tax-forms-2020.pdf](../../../pdf/issue10741/county-tax-forms-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022
- [press-line-break-before-shape.hwpx](../../../samples/issue10740/press-line-break-before-shape.hwpx) · [press-line-break-before-shape-2020.pdf](../../../pdf/issue10740/press-line-break-before-shape-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022
- [press-single-row-rowbreak.hwpx](../../../samples/issue10739/press-single-row-rowbreak.hwpx) · [press-single-row-rowbreak-2020.pdf](../../../pdf/issue10739/press-single-row-rowbreak-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022

## 제출값과 차이가 난 쪽

같은 Mac에서 원 head와 후보의 입력, PDF, 출력 경로, 글꼴 공급, DPI를 고정했다. 두 빌드의 전쪽 PNG와 TSV 바이트가 같았다. 제출 당시의 개별 글꼴 선택 기록이 없어 특정 글꼴을 원인으로 단정할 수 없다.

| 문서 | 경로 | 쪽 | 제출 % | 원 head 재실행 % | 후보 % | 대조 |
| --- | --- | --- | --- | --- | --- | --- |
| approval-heading-before-table | native | 3 | 99.96 | 99.95 | 99.95 | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/overlay_003.png) |
| approval-heading-before-table | native | 4 | 100.00 | 99.95 | 99.95 | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/overlay_004.png) |
| county-tax-forms | native | 9 | 99.83 | 99.81 | 99.81 | [overlay](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/overlay_009.png) |
| press-line-break-before-shape | native | 1 | 99.95 | 99.94 | 99.94 | [overlay](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/overlay_001.png) |
| press-line-break-before-shape | native | 3 | 99.97 | 99.92 | 99.92 | [overlay](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/overlay_003.png) |
| approval-heading-before-table | wasm | 4 | 100.00 | 99.98 | 99.98 | [overlay](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/overlay_004.png) |
| county-tax-forms | wasm | 9 | 99.97 | 99.81 | 99.81 | [overlay](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/overlay_009.png) |
| press-single-row-rowbreak | wasm | 1 | 99.47 | 99.39 | 99.39 | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/overlay_001.png) |

편람 Native 383쪽을 보호문서의 HWP·HWPX 결과와 대조했다. 원 PR 제출값과 전쪽이 같았다.

[TSV 16개 줄 끝 통일 내역](../assets/oldest-batch34-20261225/10775-tsv-normalization.json) · [기준 표 바깥 인쇄 증거](../assets/issue_10737/body-overflow-print-proof.json)

[원본 수치 통일 전후](../assets/oldest-batch34-20261225/10775-tsv-normalization.json)에서 줄 끝을 제외한 차이가 없음을 확인했다.


## 조판 원칙 준수 검토

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증 | 충족 | 통합 후보에서 전체 회귀, Native Skia와 호스트 WASM 빌드를 확인했다. 일반 Open PR을 사용한다. |
| 선행 분석 | 충족 | 한컴 2020 인쇄에서 원본과 파생본의 표·제목·도장·개행 위치와 마지막 쪽을 대조했다. |
| 구현 근거와 일반성 | 충족 | 저장 줄의 끝, 다음 문단의 원점과 겹친 개체의 점유 경계를 검사한다. 표를 이동시키는 경우와 같은 쪽에 놓이는 경우를 나눴다. |
| 측정과 배치 | 충족 | 줄 소유와 높이를 저장 줄 및 뒷 문단의 원점에서 확인했다. 문단 글 추가와 쪽 나누기 삭제의 변형본도 확인했다. |
| 리베이스로 들어온 PR | 비해당 | 최신 devel에서 원 커밋을 순서대로 적용했다. 별도 리베이스는 없었다. |
| 최종 출력 | 충족 | 위 전쪽 비교는 Native와 fresh WASM을 개별 실행했다. 글꼴 공급 해시와 PNG를 확인했다. |
| 분할과 이어받기 | 충족 | 단일 행 표와 제목의 쪽 소속, 표 앞 빈 줄, 뒤 문단과 마지막 행의 위치를 비교했다. |
| 줄 소속과 점유 높이 | 충족 | 줄 소유와 높이를 저장 줄 및 뒷 문단의 원점에서 확인했다. 문단 글 추가와 쪽 나누기 삭제의 변형본도 확인했다. |
| 사례와 독립성 | 충족 | 파생본 4개와 원본 1개, 변형 3개에서 원점과 뒷 내용을 검사했다. |
| 기준값 변경 | 충족 | 본문 하단 초과 2건은 기준·후보가 동일하고 인쇄에도 남는다. 위 한컴 인쇄 증거를 확인했다. |
| 회귀 선행 조건 | 충족 | 한컴 인쇄와 두 경로에서 대상 쪽은 모두 98% 이상이다. [관계와 경계 검사](../../../tests/cases/issue_10737_table_page_boundaries.rs) 8건을 실행했다. |
| 확대 판독 | 충족 | 표의 시작과 마지막 줄, 글자 획과 바깥 경계를 양쪽 출력에서 확인했다. 아래 대표 쪽별 판독에 차이를 기록했다. |
| 주장과 검증 범위 | 충족 | 실제 문서와 합성 입력, 원 head와 보정 결과는 위 표와 검증 기록에 분리해 표시했다. |

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 아래의 대표 쪽을 원 PR의 검토 결과와 함께 게시한다. 통합 후보 1개를 두 경로에서 비교했다. 위치와 남은 차이는 [대표 쪽별 판독](../assets/oldest-batch34-20261225/representative-pages.json)에서 확인했다. 수치는 자동 비교의 보조값이다.

| 입력 | 쪽 | 출력 | raw | pixel match | visual accuracy proxy | 검토 | 오버레이 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| approval-heading-before-table | 3 | native | 99.95% | 93.25% | 65.76% | [review](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/review_003.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/overlay_003.png) |
| approval-heading-before-table | 4 | native | 99.95% | 96.78% | 60.66% | [review](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/review_004.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-heading-before-table/overlay_004.png) |
| approval-page-break-tail | 1 | native | 100.00% | 97.84% | 54.87% | [review](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/overlay_001.png) |
| county-tax-forms | 2 | native | 99.70% | 95.13% | 10.75% | [review](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/overlay_002.png) |
| county-tax-forms | 9 | native | 99.81% | 94.66% | 13.58% | [review](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/review_009.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/overlay_009.png) |
| press-line-break-before-shape | 1 | native | 99.94% | 92.75% | 32.69% | [review](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/overlay_001.png) |
| press-line-break-before-shape | 2 | native | 99.92% | 99.20% | 58.19% | [review](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/overlay_002.png) |
| press-line-break-before-shape | 3 | native | 99.92% | 97.34% | 48.06% | [review](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/review_003.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/press-line-break-before-shape/overlay_003.png) |
| press-single-row-rowbreak | 1 | native | 99.44% | 91.17% | 26.79% | [review](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/overlay_001.png) |
| approval-heading-before-table | 3 | wasm | 99.87% | 92.20% | 61.36% | [review](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/review_003.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/overlay_003.png) |
| approval-heading-before-table | 4 | wasm | 99.98% | 96.42% | 57.68% | [review](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/review_004.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/approval-heading-before-table/overlay_004.png) |
| approval-page-break-tail | 1 | wasm | 100.00% | 97.87% | 55.65% | [review](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/overlay_001.png) |
| county-tax-forms | 2 | wasm | 99.70% | 94.97% | 9.18% | [review](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/overlay_002.png) |
| county-tax-forms | 9 | wasm | 99.81% | 94.60% | 13.41% | [review](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/review_009.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/overlay_009.png) |
| press-line-break-before-shape | 1 | wasm | 99.94% | 92.64% | 32.21% | [review](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/overlay_001.png) |
| press-line-break-before-shape | 2 | wasm | 99.92% | 99.23% | 59.55% | [review](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/overlay_002.png) |
| press-line-break-before-shape | 3 | wasm | 99.92% | 97.30% | 47.46% | [review](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/review_003.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-line-break-before-shape/overlay_003.png) |
| press-single-row-rowbreak | 1 | wasm | 99.39% | 91.00% | 25.01% | [review](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/overlay_001.png) |

각 이미지의 경로를 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch34-20261225/<상대경로>`에 연결한다. 응답과 SHA-256을 대조한 뒤 원 PR에 전쪽 TSV와 함께 게시한다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
| approval-page-break-tail | 2 | native | 100.00% | 93.83% | 58.14% | [review](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/approval-page-break-tail/overlay_002.png) |
| approval-page-break-tail | 2 | wasm | 100.00% | 93.10% | 53.56% | [review](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/approval-page-break-tail/overlay_002.png) |
| county-tax-forms | 18 | native | 100.00% | 95.65% | 29.50% | [review](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/review_018.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/county-tax-forms/overlay_018.png) |
| county-tax-forms | 18 | wasm | 100.00% | 95.66% | 29.81% | [review](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/review_018.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/county-tax-forms/overlay_018.png) |
| press-single-row-rowbreak | 4 | native | 100.00% | 98.89% | 98.31% | [review](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/review_004.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/press-single-row-rowbreak/overlay_004.png) |
| press-single-row-rowbreak | 4 | wasm | 100.00% | 98.87% | 98.28% | [review](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/review_004.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/press-single-row-rowbreak/overlay_004.png) |
| 10739-device-edge | 5 | native | 100.00% | 98.03% | 96.66% | [review](../assets/oldest-batch34-20261225/10775/native/10739-device-edge/review_005.png) | [overlay](../assets/oldest-batch34-20261225/10775/native/10739-device-edge/overlay_005.png) |
| 10739-device-edge | 5 | wasm | 100.00% | 97.96% | 96.51% | [review](../assets/oldest-batch34-20261225/10775/wasm/10739-device-edge/review_005.png) | [overlay](../assets/oldest-batch34-20261225/10775/wasm/10739-device-edge/overlay_005.png) |
