# PR #10960 리뷰 — 칸 안 차트와 이월된 표의 쪽 배치를 한글 인쇄본에 맞춤 (문서 #897)

## 최종 판정

**메인터너 보정 후 승인**

제출한 103쪽의 발행일·발행인 앞 독립 기호가 전각으로 전진해 뒤 본문이 어긋났다. 한글 2007 저장본에서 음수 자간이 있고 U+2219 뒤가 공백인 경우의 한컴 2020 폭을 보정했다. 공백 없는 본문 경계와 구분하고, 표지 폭과 두 본문 시작 좌표를 회귀 검사에 추가했다.

명시적 CanvasKit 선택에서 30쪽 칸 안 차트가 빠졌다. 해당 그림을 직접 그릴 수 없을 때 Canvas2D로 전환해 누락을 막았다. [화면 비교](../assets/integration_10947_10960_20261227/README.md#studio에서-확인한-실제-렌더러)

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR | [#10960](https://github.com/edwardkim/rhwp/pull/10960) · @planet6897 · `task/897-cell-chart-and-lost-table` |
| 접수 | 일반 PR, MERGEABLE, 리뷰어 미지정 확인 후 jangster77 지정 |
| 원 head | `a5208880fa217be2664c91d8bcc57e88453cd2af` |
| 원 base · 통합 devel | `63b45df711f4c6dd42805ca0a313eba2854337f6` · `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 인쇄 조판 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 최종 코드 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 관련 이슈 | Refs planet6897/rhwp-issue-docs#897 |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52084969886) | 성공 32, 생략 8, 중립 1 |

체리픽 대응은 [a5208880fa](https://github.com/edwardkim/rhwp/commit/a5208880fa217be2664c91d8bcc57e88453cd2af) → `b54b567fc2`이다.

## 변경과 검토 범위

칸 안 차트와 표 조각이 차지하는 영역, 이월된 표의 소유 쪽을 대조했다. 10쪽 차트 다음 본문과 30·31, 61·62, 72·73, 97·98쪽 양쪽을 확인해 표가 한 쪽에 포개지거나 빠지지 않는지 검사했다.

## 검증 입력과 결과

- [docs_897_cell_chart_and_carried_table](../../../tests/cases/docs_897_cell_chart_and_carried_table.rs)

[#10981 반영 후 교차 검증](../assets/integration_10947_10960_20261227/overlap.md) · [로컬 검증 결과](../assets/integration_10947_10960_20261227/local.md) · [보호 기준 대조](../assets/integration_10947_10960_20261227/protected.tsv) · [통합 검증과 미검증 범위](../assets/integration_10947_10960_20261227/README.md).
검증 중 로그 위치는 `output/pr-review/integration-20261227-1848/logs/`다.

## 시각 증적과 남은 차이

[Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md) · [원 PR 제출표·동일 환경·기준판·후보 전쪽](../assets/integration_10947_10960_20261227/pages.tsv) · [해시와 페이지별 판정](../assets/integration_10947_10960_20261227/evidence.json) · [보정 분석](../assets/integration_10947_10960_20261227/analysis.md).
96 DPI, print, 2px 이웃의 raw 표시값을 사용했다. 전쪽에서 98% 미만과 누락은 0쪽이다. 전체 TSV 생성과 대표 쪽 직접 판독을 구분했다.

- [samples/docs897/self-evaluation-index.hwp](../../../samples/docs897/self-evaluation-index.hwp) · `6ba5e5a01c182ce245bad6895b677d3dfd6134db06c8efd044b7b8e9ba1c6b7c`
- [pdf/docs897/self-evaluation-index-2020.pdf](../../../pdf/docs897/self-evaluation-index-2020.pdf) · `fca9cf891ad2a1f11a9e59caee410ca8cae400f2db3a2206a31c7510f03e3955`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 103 | 96.54% | 96.59% | 99.62% | [TSV](../assets/integration_10947_10960_20261227/self-evaluation-index/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/self-evaluation-index/native/silhouette_manifest.json) |
| wasm | 103 | 96.48% | 96.46% | 99.34% | [TSV](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 10 | 98.26 | 82.03 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_010.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_010.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_010.png) |
| native 30 | 94.92 | 65.10 | 99.99 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_030.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_030.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_030.png) |
| native 31 | 96.15 | 63.68 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_031.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_031.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_031.png) |
| native 61 | 95.21 | 66.51 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_061.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_061.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_061.png) |
| native 62 | 95.92 | 61.34 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_062.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_062.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_062.png) |
| native 72 | 94.73 | 63.66 | 99.99 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_072.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_072.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_072.png) |
| native 73 | 95.47 | 57.52 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_073.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_073.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_073.png) |
| native 97 | 96.92 | 73.28 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_097.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_097.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_097.png) |
| native 98 | 97.48 | 71.33 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_098.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_098.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_098.png) |
| native 103 | 98.50 | 35.47 | 99.97 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/native/before/review_103.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_103.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/native/after/overlay_103.png) |
| wasm 10 | 98.21 | 81.53 | 100.00 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_010.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_010.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_010.png) |
| wasm 30 | 93.98 | 58.99 | 99.98 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_030.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_030.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_030.png) |
| wasm 31 | 95.16 | 56.85 | 99.84 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_031.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_031.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_031.png) |
| wasm 61 | 94.28 | 60.48 | 99.98 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_061.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_061.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_061.png) |
| wasm 62 | 94.71 | 53.17 | 99.89 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_062.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_062.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_062.png) |
| wasm 72 | 93.86 | 58.18 | 99.98 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_072.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_072.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_072.png) |
| wasm 73 | 94.42 | 50.68 | 99.91 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_073.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_073.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_073.png) |
| wasm 97 | 92.38 | 42.32 | 99.76 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_097.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_097.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_097.png) |
| wasm 98 | 95.16 | 49.49 | 99.88 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_098.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_098.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_098.png) |
| wasm 103 | 98.47 | 34.56 | 99.92 | [기준](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/before/review_103.png) · [후보](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/review_103.png) · [겹침](../assets/integration_10947_10960_20261227/self-evaluation-index/wasm/after/overlay_103.png) |

주장한 경계의 내용과 쪽을 기준으로 판단했다. 글자 가장자리의 색상 차이가 남아 있어 픽셀 일치와 실루엣 판정을 구분한다.

## 후속 처리

통합 PR의 최종 CI와 병합 커밋을 확인한 뒤 원 PR에 위 판정과 근거를 남기고 리뷰 요청을 정리한다.

## 조판 원칙 준수 검토와 검증 입력 커밋 확인

원본과 인쇄본은 위 경로와 해시로 검토 커밋에 포함했다. 저장 줄과 개체 소유 범위를 확인하고 문서명·쪽 번호에 따른 분기가 없는지 검토했다. [전쪽 수치와 동일 환경의 원 PR 비교](../assets/integration_10947_10960_20261227/README.md#전쪽-대조)를 함께 확인했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 위 표의 쪽을 확인했다. 인쇄본과 대조한 대표 쪽에서 98% 미달은 0건이다. 실루엣 전용 실행은 별도의 기하 분석 flagged 후보 수를 집계하지 않는다. pixel_match와 visual_accuracy_proxy_percent는 위 표의 pixel과 proxy로 기록했다. 그림·행·글자 배치는 직접 확인했으며 두 지표를 글꼴과 픽셀 전체의 일치로 해석하지 않는다.

- [self-evaluation-index 30쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_030.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_030.png`
- [self-evaluation-index 103쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_103.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/self-evaluation-index/native/after/review_103.png`

최종 head 병합과 devel에서의 파일 확인 뒤 고정 URL을 포함해 `--body-file`로 게시한다. API로 다시 읽어 본문과 이미지 표시를 확인한다.
