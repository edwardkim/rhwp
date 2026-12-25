# PR #10827 검토 — fix(layout): 편집하지 않은 표의 저장 높이를 유지하고 쪽 나눔을 한글에 맞춤

## 최종 판정

**메인터너 보정 후 승인** 원 head `b18ccdbca5479f6a5216562b41084c495b5e6a8b`와 통합 검증 코드 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`를 구분했다. 병합 전 조건은 통합 CI 통과와 원 PR head 일치다.

## 접수와 적용

| 원 PR | 작성자 | 원 기준 | 변경 규모 | 접수 시 병합 상태 |
| --- | --- | --- | --- | --- |
| [#10827](https://github.com/edwardkim/rhwp/pull/10827) | planet6897 | `dd02c9d02b92115294c81d1a57dc735cced24d2e` | 64파일 +970 −42 | MERGEABLE |

통합 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서 검토자 jangster77 배정을 확인한 뒤 적용했다. 작성자와 원 커밋을 대조했다.

- `ce26a77eefff` → `89d2197749cb`
- `b18ccdbca547` → `beac6645535f`

## 수정 내용과 검증

네 문서의 원본·HWPX 1차·2차 저장과 HWP 변환 뒤 높이는 62,708·71,954·64,479·62,218 HU였다. 쪽수는 2·1·1·1로 유지됐다. 저장 후 다시 읽거나 HWP로 변환하는 경로에서 표가 다음 쪽으로 넘어가지 않았다.

20618283 WASM 1쪽의 원 PR 제출값은 99.68%, 이번 통합 후보의 실측값은 99.67%다. 이 Mac에서 같은 조건으로 출력한 원 PR과 후보의 1쪽 PNG 및 PDF 래스터가 각각 바이트 단위로 일치했다. 원 PR 제출 환경과의 차이를 같은 환경에서 발생한 회귀로 집계하지 않았다.

| 문서 | 경로 | 쪽수 | 최저 raw | 98% 미만 쪽 | 원 PR 대비 하락 | 기준판 대비 하락 |
| --- | --- | ---: | ---: | --- | --- | --- |
| 20618283 | native | 2 | 99.61% | 없음 | 없음 | 없음 |
| 22012409 | native | 1 | 99.96% | 없음 | 없음 | 없음 |
| 3106121 | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| 3211645 | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| docs1290-22012403-2020 | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| docs1290-22012403-2024 | native | 1 | 99.97% | 없음 | 없음 | 없음 |
| docs1290-22012513-2020 | native | 1 | 99.78% | 없음 | 없음 | 없음 |
| docs1290-22012513-2024 | native | 1 | 99.75% | 없음 | 없음 | 없음 |
| 20618283 | wasm | 2 | 99.62% | 없음 | 1 | 없음 |
| 22012409 | wasm | 1 | 99.98% | 없음 | 없음 | 없음 |
| 3106121 | wasm | 1 | 99.96% | 없음 | 없음 | 없음 |
| 3211645 | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| docs1290-22012403-2020 | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| docs1290-22012403-2024 | wasm | 1 | 99.97% | 없음 | 없음 | 없음 |
| docs1290-22012513-2020 | wasm | 1 | 99.78% | 없음 | 없음 | 없음 |
| docs1290-22012513-2024 | wasm | 1 | 99.79% | 없음 | 없음 | 없음 |


## 메인터너 보정 근거

원본 표 높이를 보존한 뒤에도 워드 호환 문단의 가운데 맞춤이 어긋났다. 줄 끝의 금칙 기호를 정렬 폭에서 제외했다.

- [분석 `b626ab5af5`](https://github.com/edwardkim/rhwp/commit/b626ab5af5a478c5f21969b6db9172738504cdfa) → [보정 `7f868acdf5`](https://github.com/edwardkim/rhwp/commit/7f868acdf5b19249a12144866f7010c24fb45b37) 보정: #10827 워드 호환 가운데 정렬에서 말미 금칙 기호의 폭 제외

[native 본 대조표](../assets/oldest-batch36-20261225/10827/native/pages.json) 9쪽, 최저 99.61%.

[wasm 본 대조표](../assets/oldest-batch36-20261225/10827/wasm/pages.json) 9쪽, 최저 99.62%.


[적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch36-20261225/local-validation.json) · [빌드 해시](../assets/oldest-batch36-20261225/builds.json) · [검증 입력](../assets/oldest-batch36-20261225/inputs.json)

## 검증 입력과 판정 범위

편집하지 않은 표를 저장할 때 원본 높이를 유지하고 실제 편집은 반영하는지 검사했다.  통합 후보의 별도 도형 줄 보정은 [#10790 분석](../../working/task_m100_10790_stage2.md)에서 다룬다.

**검증 입력 커밋 확인 — 충족**. 검증에 사용한 문서의 경로·출처·SHA-256을 [입력 대조표](../assets/oldest-batch36-20261225/inputs.json)에 기록했다. 실제 파일과 `git show 1f5eab5dee0e177b134220b25730a0a861625bc0:<path>`의 바이트를 대조했다. 동일 바이트의 저장본은 한 경로를 공유한다. Mac에서 빌드한 Native·fresh WASM과 최소 글꼴 격리 회귀를 구분했다. [검증 명령과 결과](../assets/oldest-batch36-20261225/local-validation.json)에 집중 236건 및 전체 16127건 통과와 제외 43건을 기록했다.

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 통합 후보 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`, 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`. [검사 결과](../assets/oldest-batch36-20261225/local-validation.json)와 [호스트 Native·fresh WASM 빌드](../assets/oldest-batch36-20261225/builds.json)를 대조했다. 통합 PR 제출 전 단계이며 원격 CI는 별도 확인한다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 외부 문서 이슈 1271·1290와 보정 전 분석 `b626ab5af5`을 위 원 커밋·보정 설명과 대조했다. |
| 구현 근거와 일반성 | 충족 | 미편집 표의 높이와 실제로 수정한 높이를 구분했다. 가운데 맞춤 시 줄 끝의 금칙 기호만 폭에서 제외했다. |
| 측정·배치 일관성 | 충족 | 저장된 표 높이를 원본과 두 차례 재열기·HWP 변환 결과에서 비교했다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | [기준판 변경과 이전 검증 범위](../assets/oldest-batch36-20261225/base-update.json)를 기록했다. 최종 후보에서 쪽별 출력을 확인했다. |
| 최종 출력 소비 계약 | 충족 | [native 9쪽 최저 99.61%](../assets/oldest-batch36-20261225/10827/native/pages.json) · [wasm 9쪽 최저 99.62%](../assets/oldest-batch36-20261225/10827/wasm/pages.json)에서 Native와 fresh WASM의 인쇄 결과를 구분했다. |
| 분할·이어받기 계약 | 충족 | [저장과 변환 후 높이·쪽 수](../assets/oldest-batch36-20261225/10827/roundtrips.json)를 대조했다. 원문 4개의 쪽 수를 각 회차에 유지했다. |
| 줄 소속과 점유 높이 | 충족 | 표 자체 높이와 뒤 문단의 위치를 구분하고 표의 쪽 넘김을 재열기로 확인했다. |
| 사례와 증거의 독립성 | 충족 | HWPX 저장 구조를 직접 비교하고 한컴 PDF의 출력도 별도로 확인했다. |
| 기준값 변경 | 비해당 | 이번 판정을 위해 기존 보호 하한을 완화하지 않았다. [공식값과 현재값](../assets/oldest-batch36-20261225/protected-bands.tsv) |
| 회귀 추가·변경의 선행 조건 | 충족 | 전쪽 판정 표본의 두 경로 최저값과 원 PR 수치를 대조했다. 독립 한컴 인쇄 자료와 합성 계약 검사를 구분했다. |
| 90% 통과 후 확대 판독 | 충족 | 20618283 첫 쪽의 원 PR 수치와 동일 환경의 후보 출력을 구분하고 표와 정렬 경계를 비교했다. |
| 주장과 검증 범위 | 충족 | [원 PR·적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json)과 위 쪽별 실측으로 범위를 한정한다. |

## Merge 후 contributor PR comment 계획

원 head와 병합 SHA, 검증한 범위와 한계를 `gh pr review 10827 --comment --body-file`로 전달하고 요청 정리와 종료를 확인한다.

4종 5쪽과 추가 2종의 인쇄 세대별 4쪽에서 저장 높이와 쪽 구성이 유지됐다. 같은 환경의 원 PR과 후보가 일치한 WASM 1쪽의 제출 환경 차이를 별도 설명한다. 병합 커밋과 CI를 연결하고 게시 뒤 API로 본문·원 head 및 리뷰 요청 해소를 확인한다.

[시각 검증 지침](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 병합 뒤 아래 파일을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch36-20261225/`에 연결한다. 저장소와 응답의 SHA-256을 대조하고 게시 뒤 이미지 표시를 확인한다. 임시 대조 경로는 `output/pr-review/oldest-batch36-20261225/expanded/combined/integrated15/` 및 `output/pr-review/oldest-batch36-20261225/combined/print-audit/final15/`다.

22012409는 HWPX 1차·2차 저장본을 각각 다시 출력했다. [Native](../assets/oldest-batch36-20261225/10827/native/reopen-22012409.json) 99.96%, [WASM](../assets/oldest-batch36-20261225/10827/wasm/reopen-22012409.json) 99.98%로 저장 전과 각 재열기 PNG가 경로별로 동일했다.

### native 대조 9건

98% 미만 후보 0건. [쪽별 PNG 해시와 지표](../assets/oldest-batch36-20261225/10827/native/source-panels.json). 픽셀 일치율과 내용 보조값은 실루엣 판정과 구분한다.

| 입력 | 쪽 | raw % | 픽셀 % | 내용 보조 % | 비교 그림 |
| --- | ---: | ---: | ---: | ---: | --- |
| 20618283 | 1 | 99.67 | 96.64664 | 42.61842 | [review](../assets/oldest-batch36-20261225/10827/native/20618283/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/20618283/overlay_001.png) |
| 20618283 | 2 | 99.61 | 97.42813 | 47.03040 | [review](../assets/oldest-batch36-20261225/10827/native/20618283/review_002.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/20618283/overlay_002.png) |
| 22012409 | 1 | 99.96 | 91.37268 | 18.61194 | [review](../assets/oldest-batch36-20261225/10827/native/22012409/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/22012409/overlay_001.png) |
| 3106121 | 1 | 100.00 | 97.07959 | 42.26784 | [review](../assets/oldest-batch36-20261225/10827/native/3106121/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/3106121/overlay_001.png) |
| 3211645 | 1 | 100.00 | 97.00854 | 42.25727 | [review](../assets/oldest-batch36-20261225/10827/native/3211645/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/3211645/overlay_001.png) |
| docs1290-22012403-2020 | 1 | 100.00 | 98.60810 | 41.87954 | [review](../assets/oldest-batch36-20261225/10827/native/docs1290-22012403-2020/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/docs1290-22012403-2020/overlay_001.png) |
| docs1290-22012403-2024 | 1 | 99.97 | 98.54490 | 39.60585 | [review](../assets/oldest-batch36-20261225/10827/native/docs1290-22012403-2024/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/docs1290-22012403-2024/overlay_001.png) |
| docs1290-22012513-2020 | 1 | 99.78 | 98.53469 | 38.41000 | [review](../assets/oldest-batch36-20261225/10827/native/docs1290-22012513-2020/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/docs1290-22012513-2020/overlay_001.png) |
| docs1290-22012513-2024 | 1 | 99.75 | 98.56870 | 40.25396 | [review](../assets/oldest-batch36-20261225/10827/native/docs1290-22012513-2024/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/native/docs1290-22012513-2024/overlay_001.png) |

### wasm 대조 9건

98% 미만 후보 0건. [쪽별 PNG 해시와 지표](../assets/oldest-batch36-20261225/10827/wasm/source-panels.json). 픽셀 일치율과 내용 보조값은 실루엣 판정과 구분한다.

| 입력 | 쪽 | raw % | 픽셀 % | 내용 보조 % | 비교 그림 |
| --- | ---: | ---: | ---: | ---: | --- |
| 20618283 | 1 | 99.67 | 96.64833 | 42.65604 | [review](../assets/oldest-batch36-20261225/10827/wasm/20618283/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/20618283/overlay_001.png) |
| 20618283 | 2 | 99.62 | 97.10047 | 41.74860 | [review](../assets/oldest-batch36-20261225/10827/wasm/20618283/review_002.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/20618283/overlay_002.png) |
| 22012409 | 1 | 99.98 | 91.27671 | 17.91776 | [review](../assets/oldest-batch36-20261225/10827/wasm/22012409/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/22012409/overlay_001.png) |
| 3106121 | 1 | 99.96 | 97.04749 | 42.12507 | [review](../assets/oldest-batch36-20261225/10827/wasm/3106121/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/3106121/overlay_001.png) |
| 3211645 | 1 | 100.00 | 97.01897 | 43.31604 | [review](../assets/oldest-batch36-20261225/10827/wasm/3211645/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/3211645/overlay_001.png) |
| docs1290-22012403-2020 | 1 | 100.00 | 98.53065 | 38.85178 | [review](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012403-2020/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012403-2020/overlay_001.png) |
| docs1290-22012403-2024 | 1 | 99.97 | 98.55377 | 40.29104 | [review](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012403-2024/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012403-2024/overlay_001.png) |
| docs1290-22012513-2020 | 1 | 99.78 | 98.50786 | 37.58569 | [review](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012513-2020/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012513-2020/overlay_001.png) |
| docs1290-22012513-2024 | 1 | 99.79 | 98.56006 | 40.30990 | [review](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012513-2024/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10827/wasm/docs1290-22012513-2024/overlay_001.png) |
