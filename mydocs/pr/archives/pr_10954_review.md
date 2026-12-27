# PR #10954 리뷰 — 감춘 빈 줄 뒤 문단과 캡션 있는 연속 표를 한/글과 같은 쪽에 놓음 (#10924, #10945)

## 최종 판정

**승인**

별도 메인터너 코드 보정은 없다. 비공개 원문 두 건은 CLI로 쪽수만 보조 확인했다(104→103, 235→234). 원 작성자가 보고한 이 두 원문 일부의 98% 미만은 공개 재현본과 구분한다. 원문 전체에 대한 인쇄 일치율이나 비공개 말뭉치 검증을 주장하지 않는다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR | [#10954](https://github.com/edwardkim/rhwp/pull/10954) · @planet6897 · `task/10924-hidden-blank-rewind` |
| 접수 | 일반 PR, MERGEABLE, 리뷰어 미지정 확인 후 jangster77 지정 |
| 원 head | `d331063543c72ec760ca0bc28295061dc211bb25` |
| 원 base · 통합 devel | `5b180ce8d7772227a3bf285ff3c542149c748371` · `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 인쇄 조판 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 최종 코드 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 관련 이슈 | Closes [#10924](https://github.com/edwardkim/rhwp/issues/10924) · Closes [#10945](https://github.com/edwardkim/rhwp/issues/10945) |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52078917127) | 성공 34, 생략 7, 중립 0 |

체리픽 대응은 [2adfd56bbe](https://github.com/edwardkim/rhwp/commit/2adfd56bbee928e96ea795f59461586fab64810d) → `79e885d793` · [610123cf52](https://github.com/edwardkim/rhwp/commit/610123cf52c082559cfe36b47271a28fbd306ed5) → `52b7521061` · [d331063543](https://github.com/edwardkim/rhwp/commit/d331063543c72ec760ca0bc28295061dc211bb25) → `9b5b2f5166`이다.

## 변경과 검토 범위

감춘 빈 문단 뒤의 저장 위치가 겹쳐도 실제 점유가 없는 구간에서 불필요하게 쪽을 넘기지 않는다. 음수 위치에 놓인 캡션 표의 외곽 하단을 계산할 때 캡션·여백을 포함해 줄 간격과 문단 간격이 중복되지 않는지 확인했다. 공개 견본은 각각 4→3쪽, 3→2쪽이다. 기준판에서 늘어난 마지막 한 쪽씩은 PDF 짝이 없어 공통 순번만 비교했다.

## 검증 입력과 결과

- [issue_10924_hidden_blank_rewind](../../../tests/cases/issue_10924_hidden_blank_rewind.rs)
- [issue_10945_captioned_table_stack](../../../tests/cases/issue_10945_captioned_table_stack.rs)

[#10981 반영 후 교차 검증](../assets/integration_10947_10960_20261227/overlap.md) · [로컬 검증 결과](../assets/integration_10947_10960_20261227/local.md) · [보호 기준 대조](../assets/integration_10947_10960_20261227/protected.tsv) · [통합 검증과 미검증 범위](../assets/integration_10947_10960_20261227/README.md).
검증 중 로그 위치는 `output/pr-review/integration-20261227-1848/logs/`다.

## 시각 증적과 남은 차이

[Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md) · [원 PR 제출표·동일 환경·기준판·후보 전쪽](../assets/integration_10947_10960_20261227/pages.tsv) · [해시와 페이지별 판정](../assets/integration_10947_10960_20261227/evidence.json) · [보정 분석](../assets/integration_10947_10960_20261227/analysis.md).
96 DPI, print, 2px 이웃의 raw 표시값을 사용했다. 전쪽에서 98% 미만과 누락은 0쪽이다. 전체 TSV 생성과 대표 쪽 직접 판독을 구분했다.

- [samples/issue10924/hidden-blank-lines-page-end.hwp](../../../samples/issue10924/hidden-blank-lines-page-end.hwp) · `9f7d179e168eda88d84f7e52bd4c0d4f1aef65fc1a90523c417c688d5410da55`
- [pdf/issue10924/hidden-blank-lines-page-end-2020.pdf](../../../pdf/issue10924/hidden-blank-lines-page-end-2020.pdf) · `b95f64331113e310d580bd5f374a7618188fdb76a56938b9566f086e7e806e44`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 3 | 100.00% | 99.99% | 99.99% | [TSV](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/silhouette_manifest.json) |
| wasm | 3 | 99.99% | 99.99% | 99.99% | [TSV](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 1 | 99.99 | 99.99 | 100.00 | [기준](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/overlay_001.png) |
| native 2 | 98.44 | 91.55 | 99.99 | [기준](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/before/review_002.png) · [후보](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/review_002.png) · [겹침](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/overlay_002.png) |
| native 3 | 97.00 | 42.14 | 100.00 | [기준](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/before/review_003.png) · [후보](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/review_003.png) · [겹침](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/overlay_003.png) |
| wasm 1 | 99.99 | 99.99 | 100.00 | [기준](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/after/overlay_001.png) |
| wasm 2 | 97.78 | 88.02 | 99.99 | [기준](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/before/review_002.png) · [후보](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/after/review_002.png) · [겹침](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/after/overlay_002.png) |
| wasm 3 | 96.71 | 40.43 | 100.00 | [기준](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/before/review_003.png) · [후보](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/after/review_003.png) · [겹침](../assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/wasm/after/overlay_003.png) |

- [samples/issue10945/negative-offset-captioned-table-stack.hwp](../../../samples/issue10945/negative-offset-captioned-table-stack.hwp) · `0df4de803b66952431c825b8e95621ce4a7fa686d9465a87d1d635734af537ac`
- [pdf/issue10945/negative-offset-captioned-table-stack-2020.pdf](../../../pdf/issue10945/negative-offset-captioned-table-stack-2020.pdf) · `84d118801d27f6003a81fcd402c6946beb7d9bc58bee856c515a0183d4ac29ae`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 2 | 100.00% | 100.00% | 100.00% | [TSV](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/silhouette_manifest.json) |
| wasm | 2 | 100.00% | 100.00% | 100.00% | [TSV](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 1 | 92.12 | 61.34 | 100.00 | [기준](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/after/overlay_001.png) |
| native 2 | 94.60 | 65.71 | 100.00 | [기준](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/before/review_002.png) · [후보](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/after/review_002.png) · [겹침](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/after/overlay_002.png) |
| wasm 1 | 91.92 | 60.71 | 100.00 | [기준](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/after/overlay_001.png) |
| wasm 2 | 94.64 | 66.11 | 100.00 | [기준](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/before/review_002.png) · [후보](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/after/review_002.png) · [겹침](../assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/wasm/after/overlay_002.png) |

주장한 경계의 내용과 쪽을 기준으로 판단했다. 글자 가장자리의 색상 차이가 남아 있어 픽셀 일치와 실루엣 판정을 구분한다.

## 후속 처리

통합 PR의 최종 CI와 병합 커밋을 확인한 뒤 원 PR에 위 판정과 근거를 남기고 리뷰 요청을 정리한다.

## 조판 원칙 준수 검토와 검증 입력 커밋 확인

원본과 인쇄본은 위 경로와 해시로 검토 커밋에 포함했다. 저장 줄과 개체 소유 범위를 확인하고 문서명·쪽 번호에 따른 분기가 없는지 검토했다. [전쪽 수치와 동일 환경의 원 PR 비교](../assets/integration_10947_10960_20261227/README.md#전쪽-대조)를 함께 확인했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 위 표의 쪽을 확인했다. 인쇄본과 대조한 대표 쪽에서 98% 미달은 0건이다. 실루엣 전용 실행은 별도의 기하 분석 flagged 후보 수를 집계하지 않는다. pixel_match와 visual_accuracy_proxy_percent는 위 표의 pixel과 proxy로 기록했다. 그림·행·글자 배치는 직접 확인했으며 두 지표를 글꼴과 픽셀 전체의 일치로 해석하지 않는다.

- [hidden-blank-lines-page-end 2쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/review_002.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/hidden-blank-lines-page-end/native/after/review_002.png`
- [negative-offset-captioned-table-stack 2쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/after/review_002.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/negative-offset-captioned-table-stack/native/after/review_002.png`

최종 head 병합과 devel에서의 파일 확인 뒤 고정 URL을 포함해 `--body-file`로 게시한다. API로 다시 읽어 본문과 이미지 표시를 확인한다.
