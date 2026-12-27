# PR #10967 리뷰 — fix: 앞 줄들을 센 되감김과 꼬리말 표의 아래 여백을 한/글처럼 놓기 (#10956, #10957)

## 최종 판정

**메인터너 보정 후 승인**

쪽 경계가 아닌 문단까지 앞 줄을 반복해서 읽을 수 있어 경계 후보를 먼저 확인한다. 전진량 합산에서는 범위 초과를 방지하고, 표가 섞인 문단에서 앞 개체나 글자처럼 취급한 표에 여백을 더하지 않도록 한정했다. [보조 3종과 추가 검증](../assets/integration_10947_10960_20261227/additional.md)도 확인했다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR | [#10967](https://github.com/edwardkim/rhwp/pull/10967) · @planet6897 · `task/10956-restart-counts-lines` |
| 접수 | 추가 요청 PR, MERGEABLE, 리뷰어 미지정 확인 후 jangster77 지정 |
| 원 head | `f548b710a72c7a6dab89a2f50ffcb419cf0b65cc` |
| 원 base · 통합 devel | `184c850965972c15de82a46ee42c17d6eea30fbf` · `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 인쇄 조판 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 최종 코드 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 관련 이슈 | Closes [#10956](https://github.com/edwardkim/rhwp/issues/10956) · Closes [#10957](https://github.com/edwardkim/rhwp/issues/10957) |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52101476425) | 성공 32, 생략 8, 중립 1 |

체리픽 대응은 [d71856f2fc](https://github.com/edwardkim/rhwp/commit/d71856f2fc9cff4797e39fe1dbd6910c4626c10a) → `6aa539a9c8` · [a74fa12473](https://github.com/edwardkim/rhwp/commit/a74fa1247393f1b6079318a42aa6ac13b6e0f41d) → `c2d7911221` · [57ec404b95](https://github.com/edwardkim/rhwp/commit/57ec404b9517a8bbe6431c213994c70d1a7f4b6e) → `4c06647e6c` · [f548b710a7](https://github.com/edwardkim/rhwp/commit/f548b710a72c7a6dab89a2f50ffcb419cf0b65cc) → `c9ddfba224`이다.

## 변경과 검토 범위

저장 위치 62400과 64800 뒤에 오는 4800이 앞 두 줄 전진량과 같은 경우를 확인했다. 쪽 맨 위와 4200에서 재시작하는 반례는 새 쪽을 유지한다. 아래에 맞춘 꼬리말에서 표의 아래 바깥 여백 283 HU와 여백을 제거한 경우를 비교했다. 공개 견본 6쪽을 사용했다. 작성자가 별도로 보고한 비공개 자료의 7~14쪽 잔여 차이와 9쪽짜리 원본의 쪽 수는 이 판정에 포함하지 않았다.

## 검증 입력과 결과

- [issue_10956_restart_counts_preceding_lines](../../../tests/cases/issue_10956_restart_counts_preceding_lines.rs)

[#10981 반영 후 교차 검증](../assets/integration_10947_10960_20261227/overlap.md) · [로컬 검증 결과](../assets/integration_10947_10960_20261227/local.md) · [보호 기준 대조](../assets/integration_10947_10960_20261227/protected.tsv) · [통합 검증과 미검증 범위](../assets/integration_10947_10960_20261227/README.md).
검증 중 로그 위치는 `output/pr-review/integration-20261227-1848/logs/`다.

## 시각 증적과 남은 차이

[Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md) · [원 PR 제출표·동일 환경·기준판·후보 전쪽](../assets/integration_10947_10960_20261227/pages.tsv) · [해시와 페이지별 판정](../assets/integration_10947_10960_20261227/evidence.json) · [보정 분석](../assets/integration_10947_10960_20261227/analysis.md).
96 DPI, print, 2px 이웃의 raw 표시값을 사용했다. 전쪽에서 98% 미만과 누락은 0쪽이다. 전체 TSV 생성과 대표 쪽 직접 판독을 구분했다.

- [samples/issue10956/restart-counts-preceding-lines.hwp](../../../samples/issue10956/restart-counts-preceding-lines.hwp) · `18dbcd57bf225c13f843a2b5b368ee58955e6f401ab9fff08901e7fa974d58fa`
- [pdf/issue10956/restart-counts-preceding-lines-2020.pdf](../../../pdf/issue10956/restart-counts-preceding-lines-2020.pdf) · `cb6301963588f600b936229d06f648940739d177a5eb92f723e708af257d2377`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 6 | 99.44% | 99.49% | 99.49% | [TSV](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/silhouette_manifest.json) |
| wasm | 6 | 99.17% | 99.13% | 99.13% | [TSV](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 1 | 95.22 | 30.58 | 99.70 | [기준](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/overlay_001.png) |
| native 6 | 96.41 | 32.75 | 99.49 | [기준](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/before/review_006.png) · [후보](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/review_006.png) · [겹침](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/overlay_006.png) |
| wasm 1 | 95.29 | 32.92 | 99.13 | [기준](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/before/review_001.png) · [후보](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/after/review_001.png) · [겹침](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/after/overlay_001.png) |
| wasm 6 | 96.76 | 39.81 | 99.49 | [기준](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/before/review_006.png) · [후보](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/after/review_006.png) · [겹침](../assets/integration_10947_10960_20261227/restart-counts-preceding-lines/wasm/after/overlay_006.png) |

주장한 경계의 내용과 쪽을 기준으로 판단했다. 글자 가장자리의 색상 차이가 남아 있어 픽셀 일치와 실루엣 판정을 구분한다.

## 후속 처리

통합 PR의 최종 CI와 병합 커밋을 확인한 뒤 원 PR에 위 판정과 근거를 남기고 리뷰 요청을 정리한다.

## 조판 원칙 준수 검토와 검증 입력 커밋 확인

원본과 인쇄본은 위 경로와 해시로 검토 커밋에 포함했다. 저장 줄과 개체 소유 범위를 확인하고 문서명·쪽 번호에 따른 분기가 없는지 검토했다. [전쪽 수치와 동일 환경의 원 PR 비교](../assets/integration_10947_10960_20261227/README.md#전쪽-대조)를 함께 확인했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 위 표의 쪽을 확인했다. 인쇄본과 대조한 대표 쪽에서 98% 미달은 0건이다. 실루엣 전용 실행은 별도의 기하 분석 flagged 후보 수를 집계하지 않는다. pixel_match와 visual_accuracy_proxy_percent는 위 표의 pixel과 proxy로 기록했다. 그림·행·글자 배치는 직접 확인했으며 두 지표를 글꼴과 픽셀 전체의 일치로 해석하지 않는다.

- [restart-counts-preceding-lines 1쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/review_001.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/review_001.png`
- [restart-counts-preceding-lines 6쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/review_006.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/restart-counts-preceding-lines/native/after/review_006.png`
- 148733091-briefing-stenographic-record-native-36-after · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-native-36-after-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-native-36-after-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-native-36-after-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-native-36-after-overlay.png`
- 148733091-briefing-stenographic-record-wasm-1-after · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-wasm-1-after-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-wasm-1-after-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-wasm-1-after-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/148733091-briefing-stenographic-record-wasm-1-after-overlay.png`
- 251926-native-1-after · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-native-1-after-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-native-1-after-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-native-1-after-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-native-1-after-overlay.png`
- 251926-wasm-1-after · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-wasm-1-after-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-wasm-1-after-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-wasm-1-after-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/251926-wasm-1-after-overlay.png`
- native_hwp5_low_style_ratio-native-19-after · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-native-19-after-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-native-19-after-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-native-19-after-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-native-19-after-overlay.png`
- native_hwp5_low_style_ratio-wasm-19-after · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-wasm-19-after-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-wasm-19-after-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-wasm-19-after-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/additional/native_hwp5_low_style_ratio-wasm-19-after-overlay.png`

최종 head 병합과 devel에서의 파일 확인 뒤 고정 URL을 포함해 `--body-file`로 게시한다. API로 다시 읽어 본문과 이미지 표시를 확인한다.
