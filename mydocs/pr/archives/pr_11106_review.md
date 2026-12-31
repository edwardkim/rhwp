# PR #11106 검토 — 한 행 표에서 저장된 줄이 되감기는 경우의 쪽 나눔

## 최종 판정

**승인**. [#11106](https://github.com/edwardkim/rhwp/pull/11106)의 최종 확인 head는 [8f7586c0c49d](https://github.com/edwardkim/rhwp/commit/8f7586c0c49df4c51cd701105a37fbeb13ac24cd)이다. [통합 검토](pr_11163_review.md) 및 [구현 계획](pr_11163_review_impl.md)에 따라 [#11163](https://github.com/edwardkim/rhwp/pull/11163)에서 반영한다. 검토 당시 GitHub에서 병합 가능했다. 기록 커밋의 필수 검사와 병합 가능 여부를 병합 직전에 다시 확인한다.

저장 줄의 세로 위치가 쪽 경계에서 되감기는 한 행 표를 첫 조각 높이로 줄이지 않게 됐습니다. 계약서 HWPX와 한글 2020 재저장 HWP가 모두 16쪽이며, 1쪽 끝의 계약 문구와 2쪽 맨 위 서명 표가 잘리거나 중복되지 않습니다. 기여하신 패치를 그대로 반영했습니다.

[e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)에서 성공 34건, 건너뜀 8건, 실패 0건. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52889693395/job/163751069237) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52889693408) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52889693389) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52894467101)

[전쪽 결과](../assets/layout5-20261229/recheck/pages.tsv) · [원 PR 재대조](../assets/layout5-20261229/recheck/source-pages.tsv) · [판정 근거](../assets/layout5-20261229/recheck/README.md) · [표 경계와 배치 진단](../assets/layout5-20261229/recheck/anomalies.tsv)

## 최초 검토 이력

아래 수치는 최초 검토 당시의 결과다. 최종 판정에는 위 재검증 결과를 적용했다.

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/11106) · 체리픽한 head 8f7586c0c49df4c51cd701105a37fbeb13ac24cd · 대상 devel · 검토자 postmelee

당시 확인 head 8f7586c0c49df4c51cd701105a37fbeb13ac24cd · MERGEABLE · devel 대상 · 원 PR 검사 성공. 갱신이 없었다.

관련 이슈 #11062

기준 1914278813bc537346613f2c2c9fbb404cea3c73 · 검증 코드 30482525559af96f5529079423567bfe898011f5 · [전체 적용 순서](../assets/layout5-20261229/picks.tsv)

| 순서 | 원본 커밋 | 통합 커밋 |
|---:|---|---|
| 3 | 8f7586c0c49df4c51cd701105a37fbeb13ac24cd | e6c2e965f0ccebe7b3e8c2e6290a62fc686bacfa |

## 조판 원칙과 검증

소방시설공사 표준도급계약서 원본 HWPX와 한글 2020 재저장 HWP에서 마지막 문단의 줄 위치가 55440에서 0으로 돌아간다. 독립 인쇄본 두 판본 모두 2쪽 맨 위 조각에 서명 표를 둔다.

stored_last_row_split_inside_cell에서 #8485의 두 행 이상 제한을 제거했다. 저장 줄이 되감기면 첫 조각의 개체 높이로 행 전체를 줄이는 #5757 경로를 피한다. 뒤 내용은 다음 조각의 예산과 배치에 남아 1쪽 끝에서 잘리지 않는다. 글자처럼 취급하는 표와 분할 금지 표, 줄 되감기가 없는 경우는 기존 판정을 유지한다. 1·2쪽의 서명 표와 뒤 문단 순서, 각 판본의 전쪽을 대조한다.

메인테이너 검토 및 보정 — 원본 패치를 그대로 적용했다. 별도의 충돌이나 보정은 없었다.

[issue_11062_single_row_split_table](../../../tests/cases/issue_11062_single_row_split_table.rs) 1건 통과. [검사 목록](../assets/layout5-20261229/focus.tsv)에서 관련 대조군과 #11142의 12개 모듈을 포함한 실행 수를 확인할 수 있다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| 소방시설공사 계약서 HWPX | 16 | 98.07% (12쪽) | 99.71% (4쪽) |
| 소방시설공사 계약서 재저장 HWP | 16 | 98.07% (12쪽) | 99.71% (4쪽) |

[입력과 독립 인쇄본](../assets/layout5-20261229/inputs.tsv) · [대표 대조 이미지](../assets/layout5-20261229/panels/fire/native-review_001.png) · [전쪽 TSV 목록](../assets/layout5-20261229/runs.tsv) · [공통 검토 및 재현 조건](../assets/layout5-20261229/README.md)

기여자의 제출값보다 낮은 쪽은 두 출력 경로를 합쳐 38건이다. 두 판본 모두 본문 숫자와 라틴 글자의 획이 인쇄본과 다르다. 두 경로에서 동일 조건 원본과 각 16쪽의 PNG가 일치했다. [쪽별 대조](../assets/layout5-20261229/pages.tsv)와 [같은 환경의 원 PR 재측정](../assets/layout5-20261229/source-pages.tsv)에 근거를 남겼다.

## Merge 후 contributor PR comment 계획

통합 병합을 확인한 뒤 [#11106](https://github.com/edwardkim/rhwp/pull/11106)의 [8f7586c0c49d](https://github.com/edwardkim/rhwp/commit/8f7586c0c49df4c51cd701105a37fbeb13ac24cd)에 감사와 위의 결과, 보정 이유를 남긴다. 병합 SHA로 고정한 아래 각 쪽의 대조·겹침 그림과 실측값을 함께 게시한다. 자동 진단은 0/8건이다. 실루엣은 색상 경계 보정 전 2px 일치율입니다. 픽셀 일치율과 내용 잉크 일치율은 잉크 위치와 획 차이를 찾는 자동 보조값입니다. 값이 낮은 곳은 인쇄본과 확대 대조했습니다.

| 문서와 쪽 | 경로 | 실루엣 / 픽셀 / 내용 잉크 (%) | 자동 후보 | 대조 | 겹침 |
|---|---|---|---|---|---|
| 소방시설공사 계약서 HWPX 1쪽 | native | 98.96 / 95.44018 / 16.71724 | - | [review](../assets/layout5-20261229/panels/fire/native-review_001.png) | [overlay](../assets/layout5-20261229/panels/fire/native-overlay_001.png) |
| 소방시설공사 계약서 HWPX 2쪽 | native | 98.93 / 92.53425 / 15.35583 | - | [review](../assets/layout5-20261229/recheck/panels/fire/native-review_002.png) | [overlay](../assets/layout5-20261229/recheck/panels/fire/native-overlay_002.png) |
| 소방시설공사 계약서 HWPX 1쪽 | wasm | 99.96 / 96.35591 / 24.89705 | - | [review](../assets/layout5-20261229/panels/fire/wasm-review_001.png) | [overlay](../assets/layout5-20261229/panels/fire/wasm-overlay_001.png) |
| 소방시설공사 계약서 HWPX 2쪽 | wasm | 99.99 / 94.09217 / 23.98868 | - | [review](../assets/layout5-20261229/recheck/panels/fire/wasm-review_002.png) | [overlay](../assets/layout5-20261229/recheck/panels/fire/wasm-overlay_002.png) |
| 계약서 재저장 HWP 1쪽 | native | 98.96 / 95.44164 / 16.74901 | - | [review](../assets/layout5-20261229/recheck/panels/fire2/native-review_001.png) | [overlay](../assets/layout5-20261229/recheck/panels/fire2/native-overlay_001.png) |
| 계약서 재저장 HWP 2쪽 | native | 98.93 / 92.53425 / 15.35583 | - | [review](../assets/layout5-20261229/panels/fire2/native-review_002.png) | [overlay](../assets/layout5-20261229/panels/fire2/native-overlay_002.png) |
| 계약서 재저장 HWP 1쪽 | wasm | 99.96 / 96.3549 / 24.93354 | - | [review](../assets/layout5-20261229/recheck/panels/fire2/wasm-review_001.png) | [overlay](../assets/layout5-20261229/recheck/panels/fire2/wasm-overlay_001.png) |
| 계약서 재저장 HWP 2쪽 | wasm | 99.99 / 94.08813 / 24.00254 | - | [review](../assets/layout5-20261229/panels/fire2/wasm-review_002.png) | [overlay](../assets/layout5-20261229/panels/fire2/wasm-overlay_002.png) |
