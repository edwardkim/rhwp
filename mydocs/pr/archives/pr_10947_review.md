# PR #10947 리뷰 — WMF XOR 그러데이션과 쪽 끝에서 나뉜 병합 행을 한글 인쇄본에 맞춤

## 최종 판정

**메인터너 보정 후 승인**

작성자가 별도로 남긴 60쪽은 첫 줄 끝 한 음절이 다음 줄에 있어 양쪽 정렬 간격이 벌어졌다. 글자처럼 취급한 묶음 도형을 둔 두 줄 내어쓰기 목록만 가용 폭으로 다시 검사했다. 첫 시도에서 53쪽 닫는 따옴표가 줄머리로 넘어가 원래 경계를 보존하도록 고쳤다. 두 쪽을 함께 고정했다. IR 기준표 충돌에서는 앞서 들어온 docs873과 신규 docs871 행을 모두 유지했다.

문서 사전 검사의 한도를 늘리면서 직접 재생할 수 없는 변환 도식과 차트가 사라지는 상황도 확인했다. 해당 그림을 직접 그릴 수 없을 때 Canvas2D로 전환해 누락을 막았다. [화면 비교](../assets/integration_10947_10960_20261227/README.md#studio에서-확인한-실제-렌더러)

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR | [#10947](https://github.com/edwardkim/rhwp/pull/10947) · @planet6897 · `task/871-xor-gradient-and-row-split` |
| 접수 | 일반 PR, MERGEABLE, 리뷰어 미지정 확인 후 jangster77 지정 |
| 원 head | `703f3505418a4b4dc9f1ed99e4c79c8d04e3d22b` |
| 원 base · 통합 devel | `5b180ce8d7772227a3bf285ff3c542149c748371` · `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 인쇄 조판 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 최종 코드 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 관련 이슈 | Refs planet6897/rhwp-issue-docs#871 |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52069688615) | 성공 34, 생략 7, 중립 0 |

체리픽 대응은 [5cc22fe851](https://github.com/edwardkim/rhwp/commit/5cc22fe85142c0fe153a04f538964229d53cc741) → `803403b6db` · [703f350541](https://github.com/edwardkim/rhwp/commit/703f3505418a4b4dc9f1ed99e4c79c8d04e3d22b) → `0cad7a0903`이다.

## 변경과 검토 범위

WMF의 짝을 이룬 XOR 띠만 검은 도형 내부에서 칠한다. 짝이 없는 연산에는 적용하지 않는다. 병합 행이 나뉘어도 앞 조각 소유 텍스트가 다음 쪽에 중복되지 않는지 확인했다. 26쪽 화살표와 146·147쪽 표를 직접 대조했다.

## 검증 입력과 결과

- [docs_871_xor_gradient_and_row_split](../../../tests/cases/docs_871_xor_gradient_and_row_split.rs)

[#10981 반영 후 교차 검증](../assets/integration_10947_10960_20261227/overlap.md) · [로컬 검증 결과](../assets/integration_10947_10960_20261227/local.md) · [보호 기준 대조](../assets/integration_10947_10960_20261227/protected.tsv) · [통합 검증과 미검증 범위](../assets/integration_10947_10960_20261227/README.md).
검증 중 로그 위치는 `output/pr-review/integration-20261227-1848/logs/`다.

## 시각 증적과 남은 차이

[Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md) · [원 PR 제출표·동일 환경·기준판·후보 전쪽](../assets/integration_10947_10960_20261227/pages.tsv) · [해시와 페이지별 판정](../assets/integration_10947_10960_20261227/evidence.json) · [보정 분석](../assets/integration_10947_10960_20261227/analysis.md).
96 DPI, print, 2px 이웃의 raw 표시값을 사용했다. 전쪽에서 98% 미만과 누락은 0쪽이다. 전체 TSV 생성과 대표 쪽 직접 판독을 구분했다.

- [samples/docs871/marine-gifted-report.hwp](../../../samples/docs871/marine-gifted-report.hwp) · `32b3aae7f06b15d6bf0c0f1845ebd8f90c98fbf316e7842003a2899a13cb0a0a`
- [pdf/docs871/marine-gifted-report-2020.pdf](../../../pdf/docs871/marine-gifted-report-2020.pdf) · `96c89b7919602f9404f1603dca38f791b9295f261f065ea9f04f4ab72a653802`

| 경로 | 쪽수 | 제출 최저 | 같은 환경 원 PR | 통합 최저 | 증적 |
|---|---:|---:|---:|---:|---|
| native | 209 | 91.87% | 91.88% | 98.24% | [TSV](../assets/integration_10947_10960_20261227/marine-gifted-report/native/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/marine-gifted-report/native/silhouette_manifest.json) |
| wasm | 209 | 91.93% | 91.97% | 98.45% | [TSV](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/silhouette.tsv) · [manifest](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/silhouette_manifest.json) |

| 경로·쪽 | pixel % | proxy % | raw % | 직접 확인 |
|---|---:|---:|---:|---|
| native 26 | 98.80 | 49.20 | 100.00 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/native/before/review_026.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_026.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/overlay_026.png) |
| native 53 | 95.16 | 29.68 | 99.83 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/native/before/review_053.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_053.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/overlay_053.png) |
| native 60 | 96.15 | 34.66 | 99.93 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/native/before/review_060.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_060.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/overlay_060.png) |
| native 146 | 95.49 | 58.66 | 99.98 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/native/before/review_146.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_146.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/overlay_146.png) |
| native 147 | 98.21 | 80.52 | 100.00 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/native/before/review_147.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_147.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/native/after/overlay_147.png) |
| wasm 26 | 98.82 | 49.81 | 100.00 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/before/review_026.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/review_026.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/overlay_026.png) |
| wasm 53 | 95.17 | 31.26 | 99.91 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/before/review_053.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/review_053.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/overlay_053.png) |
| wasm 60 | 96.19 | 36.44 | 99.95 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/before/review_060.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/review_060.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/overlay_060.png) |
| wasm 146 | 95.83 | 61.90 | 99.99 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/before/review_146.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/review_146.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/overlay_146.png) |
| wasm 147 | 98.22 | 80.72 | 100.00 | [기준](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/before/review_147.png) · [후보](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/review_147.png) · [겹침](../assets/integration_10947_10960_20261227/marine-gifted-report/wasm/after/overlay_147.png) |

주장한 경계의 내용과 쪽을 기준으로 판단했다. 글자 가장자리의 색상 차이가 남아 있어 픽셀 일치와 실루엣 판정을 구분한다.

## 후속 처리

통합 PR의 최종 CI와 병합 커밋을 확인한 뒤 원 PR에 위 판정과 근거를 남기고 리뷰 요청을 정리한다.

## 조판 원칙 준수 검토와 검증 입력 커밋 확인

원본과 인쇄본은 위 경로와 해시로 검토 커밋에 포함했다. 저장 줄과 개체 소유 범위를 확인하고 문서명·쪽 번호에 따른 분기가 없는지 검토했다. [전쪽 수치와 동일 환경의 원 PR 비교](../assets/integration_10947_10960_20261227/README.md#전쪽-대조)를 함께 확인했다. [머리말과 표 그림 17쪽](../assets/integration_10947_10960_20261227/picture-check/README.md)도 추가로 대조했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 위 표의 쪽을 확인했다. 인쇄본과 대조한 대표 쪽에서 98% 미달은 0건이다. 실루엣 전용 실행은 별도의 기하 분석 flagged 후보 수를 집계하지 않는다. pixel_match와 visual_accuracy_proxy_percent는 위 표의 pixel과 proxy로 기록했다. 그림·행·글자 배치는 직접 확인했으며 두 지표를 글꼴과 픽셀 전체의 일치로 해석하지 않는다.

- [marine-gifted-report 26쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_026.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_026.png`
- [marine-gifted-report 60쪽](../../../mydocs/pr/assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_060.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/marine-gifted-report/native/after/review_060.png`
- pic-in-head-01-native-p017 · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-native-p017-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-native-p017-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-native-p017-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-native-p017-overlay.png`
- pic-in-head-01-wasm-p017 · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-wasm-p017-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-wasm-p017-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-wasm-p017-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-head-01-wasm-p017-overlay.png`
- pic-in-table-01-native-p017 · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-native-p017-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-native-p017-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-native-p017-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-native-p017-overlay.png`
- pic-in-table-01-wasm-p017 · [대조](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-wasm-p017-review.png) · [겹침](../../../mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-wasm-p017-overlay.png) · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-wasm-p017-review.png` · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10947_10960_20261227/picture-check/pic-in-table-01-wasm-p017-overlay.png`

최종 head 병합과 devel에서의 파일 확인 뒤 고정 URL을 포함해 `--body-file`로 게시한다. API로 다시 읽어 본문과 이미지 표시를 확인한다.
