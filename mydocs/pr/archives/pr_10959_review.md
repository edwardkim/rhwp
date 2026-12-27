# PR #10959 리뷰 — 수정: 탭이 든 양쪽·나눔 정렬 줄의 남는 폭을 마지막 탭 뒤에만 배분 (#10926)

## 최종 판정

**승인**

별도 메인터너 코드 보정은 없다. 세 문서의 작성자 제출표와 같은 쪽을 비교했다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR | [#10959](https://github.com/edwardkim/rhwp/pull/10959) · @planet6897 · `task/10926-justify-after-last-tab` |
| 접수 | 일반 PR, MERGEABLE, 리뷰어 미지정 확인 후 jangster77 지정 |
| 원 head | `20c4b19692c5c6addcede8184bb55fe956476b5c` |
| 원 base · 통합 devel | `63b45df711f4c6dd42805ca0a313eba2854337f6` · `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 인쇄 조판 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 최종 코드 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 관련 이슈 | Closes [#10926](https://github.com/edwardkim/rhwp/issues/10926) |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52083024953) | 성공 31, 생략 8, 중립 1 |

체리픽 대응은 [20c4b19692](https://github.com/edwardkim/rhwp/commit/20c4b19692c5c6addcede8184bb55fe956476b5c) → `1cd5e93b15`이다.

## 변경과 검토 범위

저장 줄이 없는 문단의 양쪽·나눔 정렬에서 마지막 탭까지 자연 폭을 유지한다. 8·9쪽 탭 앞 낱말 간격과 탭 뒤 콜론을 확인했다. 별도 견본에서 탭 두 개, 뒤 공백 유무, 탭 없는 줄을 대조했다. 남는 폭이 음수인 줄의 압축과 기존 저장 탭 경로는 유지한다.

## 검증 입력과 결과

- [issue_10926_justify_after_last_tab](../../../tests/cases/issue_10926_justify_after_last_tab.rs)

[#10981 반영 후 교차 검증](../assets/integration_10947_10960_20261227/overlap.md) · [로컬 검증 결과](../assets/integration_10947_10960_20261227/local.md) · [보호 기준 대조](../assets/integration_10947_10960_20261227/protected.tsv) · [통합 검증과 미검증 범위](../assets/integration_10947_10960_20261227/README.md).
검증 중 로그 위치는 `output/pr-review/integration-20261227-1848/logs/`다.

## 시각 증적과 남은 차이

[Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md) · [원 PR 제출표·동일 환경·기준판·후보 전쪽](../assets/integration_10947_10960_20261227/pages.tsv) · [해시와 페이지별 판정](../assets/integration_10947_10960_20261227/evidence.json) · [보정 분석](../assets/integration_10947_10960_20261227/analysis.md).
96 DPI, print, 2px 이웃의 raw 표시값을 사용했다. 전쪽에서 98% 미만과 누락은 0쪽이다. 전체 TSV 생성과 대표 쪽 직접 판독을 구분했다.

- [samples/issue10926/recruitment_plan_review.hwpx](../../../samples/issue10926/recruitment_plan_review.hwpx) · `6dcf9fcffcb12b6145a735ef562d46fd70a14cc45d7690320337ac9633342fea`
- [pdf/issue10926/recruitment_plan_review-2020.pdf](../../../pdf/issue10926/recruitment_plan_review-2020.pdf) · `004804020996b3663c839f1f2fd0bc23b7f1fdde56cbbe8479461edd9bb2af7c`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 9 | 99.43% | 제출표 비교 | 99.43% | [TSV](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/silhouette_manifest.json) |
| wasm | 9 | 99.43% | 제출표 비교 | 99.44% | [TSV](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 8 | 95.64 | 56.58 | 100.00 | [기준](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/before/review_008.png) · [후보](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/after/review_008.png) · [겹침](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/after/overlay_008.png) |
| native 9 | 99.91 | 72.15 | 100.00 | [기준](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/before/review_009.png) · [후보](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/after/review_009.png) · [겹침](../assets/integration_10947_10960_20261227/recruitment_plan_review/native/after/overlay_009.png) |
| wasm 8 | 94.30 | 45.55 | 99.93 | [기준](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/before/review_008.png) · [후보](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/after/review_008.png) · [겹침](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/after/overlay_008.png) |
| wasm 9 | 99.88 | 66.71 | 100.00 | [기준](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/before/review_009.png) · [후보](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/after/review_009.png) · [겹침](../assets/integration_10947_10960_20261227/recruitment_plan_review/wasm/after/overlay_009.png) |

- [samples/issue10926/justified_tab_edges.hwpx](../../../samples/issue10926/justified_tab_edges.hwpx) · `ad15e00fe6a085853ded22158cfe6f6b915a0c07984951f517925f8163d78225`
- [pdf/issue10926/justified_tab_edges-2020.pdf](../../../pdf/issue10926/justified_tab_edges-2020.pdf) · `765ea2493b475c4c41f001f008a06ae65b4092b6a5cdcb9415c69069ba08718c`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 1 | 100.00% | 제출표 비교 | 100.00% | [TSV](../assets/integration_10947_10960_20261227/justified_tab_edges/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/justified_tab_edges/native/silhouette_manifest.json) |
| wasm | 1 | 100.00% | 제출표 비교 | 100.00% | [TSV](../assets/integration_10947_10960_20261227/justified_tab_edges/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/justified_tab_edges/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 1 | 98.44 | 62.42 | 100.00 | [기준](../assets/integration_10947_10960_20261227/justified_tab_edges/native/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/justified_tab_edges/native/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/justified_tab_edges/native/after/overlay_001.png) |
| wasm 1 | 98.51 | 65.62 | 100.00 | [기준](../assets/integration_10947_10960_20261227/justified_tab_edges/wasm/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/justified_tab_edges/wasm/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/justified_tab_edges/wasm/after/overlay_001.png) |

- [samples/issue10926/justified_tab_words.hwpx](../../../samples/issue10926/justified_tab_words.hwpx) · `f42b840a377a7b3d0b8c558e93293f54f6d640d13942fb16fd903d6ab3a1c692`
- [pdf/issue10926/justified_tab_words-2020.pdf](../../../pdf/issue10926/justified_tab_words-2020.pdf) · `111dd746c9a4361071b64046c18423dd85ce7d15bc5a7a8ba388cab1b6a984f4`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 1 | 100.00% | 제출표 비교 | 100.00% | [TSV](../assets/integration_10947_10960_20261227/justified_tab_words/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/justified_tab_words/native/silhouette_manifest.json) |
| wasm | 1 | 100.00% | 제출표 비교 | 100.00% | [TSV](../assets/integration_10947_10960_20261227/justified_tab_words/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/justified_tab_words/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 1 | 96.59 | 68.17 | 100.00 | [기준](../assets/integration_10947_10960_20261227/justified_tab_words/native/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/justified_tab_words/native/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/justified_tab_words/native/after/overlay_001.png) |
| wasm 1 | 96.44 | 67.80 | 100.00 | [기준](../assets/integration_10947_10960_20261227/justified_tab_words/wasm/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/justified_tab_words/wasm/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/justified_tab_words/wasm/after/overlay_001.png) |

주장한 경계의 내용과 쪽을 기준으로 판단했다. 글자 가장자리의 색상 차이가 남아 있어 픽셀 일치와 실루엣 판정을 구분한다.

## 후속 처리

통합 PR의 최종 CI와 병합 커밋을 확인한 뒤 원 PR에 위 판정과 근거를 남기고 리뷰 요청을 정리한다.

## 조판 원칙 준수 검토와 검증 입력 커밋 확인

원본과 인쇄본은 위 경로와 해시로 검토 커밋에 포함했다. 저장 줄과 개체 소유 범위를 확인하고 문서명·쪽 번호에 따른 분기가 없는지 검토했다. [전쪽 수치와 동일 환경의 원 PR 비교](../assets/integration_10947_10960_20261227/README.md#전쪽-대조)를 함께 확인했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 위 표의 쪽을 확인했다. 인쇄본과 대조한 대표 쪽에서 98% 미달은 0건이다. 실루엣 전용 실행은 별도의 기하 분석 flagged 후보 수를 집계하지 않는다. pixel_match와 visual_accuracy_proxy_percent는 위 표의 pixel과 proxy로 기록했다. 그림·행·글자 배치는 직접 확인했으며 두 지표를 글꼴과 픽셀 전체의 일치로 해석하지 않는다.

- [recruitment_plan_review 8쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/recruitment_plan_review/native/after/review_008.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/recruitment_plan_review/native/after/review_008.png`

최종 head 병합과 devel에서의 파일 확인 뒤 고정 URL을 포함해 `--body-file`로 게시한다. API로 다시 읽어 본문과 이미지 표시를 확인한다.
