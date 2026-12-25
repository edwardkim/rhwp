# PR #10783 검토 — fix(clipboard): Word·한컴오피스와 주고받을 때 빠지던 표와 그림을 옮긴다 (#10780, #10781, #10782)

## 최종 판정

**승인.** 본문의 글·표·그림 순서와 클립보드의 첫 칸 배경을 확인했다. 통합 head `7dc3794c35b69893d16ed3f3f57a2a457809b1e3`의 로컬 검증 결과이며 병합 전에 CI를 확인한다.

## 접수와 적용

[원 PR #10783](https://github.com/edwardkim/rhwp/pull/10783) · turbobit · 검토자 jangster77. 원 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`, 원 head `6a7b38ba54ec8ccb87762a2c9c6d848fcd38f66d`. 통합 기준 `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0`.

- `608177fb7049` → `0a9c3d36e6d9`
- `e3540a9041d1` → `0581d426a26d`
- `0bd4aa819df8` → `15eed36c03e2`
- `6a7b38ba54ec` → `aaf3a96c6255`

## 수정 내용과 경계

본문 선택 영역의 HTML을 만들 때 글자 사이의 표와 그림도 원래 순서에 넣습니다. 선택 범위 바깥 개체는 제외한다. Word의 HTML이 로컬 그림 주소만 보낼 때 RTF의 그림을 읽고, 같은 그림의 대체 표현은 중복하지 않습니다. 새 표의 배경과 첫 칸의 배경도 분리했다.

[본문 선택](../../../tests/cases/clipboard_body_objects_html.rs)과 [첫 칸 배경](../../../tests/cases/paste_html_table_background.rs)을 검토했다. Studio의 [브라우저 검사](../../../rhwp-studio/e2e/office-clipboard-objects.test.mjs)는 합성 HTML·RTF를 붙인 뒤 전체 복사로 되돌린 HTML에서 글·표·그림·글 순서를 확인했다. 제출자의 실물 Word LTSC 2024·한컴 2022 관찰과 이 Mac의 브라우저 검사를 구분했다.

원 PR의 한컴 2020 인쇄본으로 HWP와 HWPX의 1쪽을 각각 확인했다. Native와 fresh WASM 모두 100.00%이다. 원 PR에서 공개 웹폰트로 낮아졌던 각도 문서의 WASM은 공식 공급에서 100.00%이다. 편람 HWPX Native 383쪽도 원 제출값보다 낮은 쪽이 없었다.

#7944는 이 변경과 별도로 셀 안에 붙이는 경로이다. 여러 칸의 HTML을 한 칸에 넣던 문제를 재현해 독립 커밋으로 처리했다. 한컴 문서 모델 명령과 붙여넣기 대화상자의 요구는 남아 있습니다.

통합 순서 1번째이며 원 커밋 18개 중 1~4번째를 적용했다. [실행한 회귀 검사](../assets/oldest-batch35-20261225/regression-cases.json)

[원 head 검사 상태와 커밋](../assets/oldest-batch35-20261225/pinned-heads.json) · [입력·인쇄본·글꼴·도구 해시](../assets/oldest-batch35-20261225/inputs.json)

편람 HWPX Native 383쪽은 원 제출값보다 낮은 쪽이 없었다. 258쪽이 99.99%에서 100.00%로 오르고 나머지 382쪽은 같았다.

## 검토 근거

[커밋 대응](../assets/oldest-batch35-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch35-20261225/local-validation.json) · [보호문서 전쪽](../assets/oldest-batch35-20261225/protected-bands.tsv) · [제출값 대조](../assets/oldest-batch35-20261225/claim-results.json)

96dpi Print 프로필로 독립 한컴 PDF와 Native Skia 및 새 로컬 WASM을 비교했다. raw 실루엣은 2px 이웃의 소수 둘째 자리 표시값이다. 비교 점수는 보조 지표이며 그림, 본문 위치와 표 경계는 직접 확인했다.

| 입력 | 경로 | 쪽수 기준 → 후보 | 최저 기준 → 후보 | TSV | 대조 이미지 |
| --- | --- | ---: | ---: | --- | --- |
| paste-hwp | native | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10783/native/paste-hwp/base.tsv) · [후보](../assets/oldest-batch35-20261225/10783/native/paste-hwp/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10783/native/paste-hwp/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10783/native/paste-hwp/overlay_001.png) |
| paste-hwpx | native | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10783/native/paste-hwpx/base.tsv) · [후보](../assets/oldest-batch35-20261225/10783/native/paste-hwpx/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10783/native/paste-hwpx/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10783/native/paste-hwpx/overlay_001.png) |
| paste-hwp | wasm | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10783/wasm/paste-hwp/base.tsv) · [후보](../assets/oldest-batch35-20261225/10783/wasm/paste-hwp/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10783/wasm/paste-hwp/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10783/wasm/paste-hwp/overlay_001.png) |
| paste-hwpx | wasm | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10783/wasm/paste-hwpx/base.tsv) · [후보](../assets/oldest-batch35-20261225/10783/wasm/paste-hwpx/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10783/wasm/paste-hwpx/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10783/wasm/paste-hwpx/overlay_001.png) |

## 조판 원칙 준수 검토

**비해당.** 클립보드 직렬화·그림 복원·셀 배경 속성의 변경이며 문단 줄 배치와 조판 규칙은 그대로다.

[최적화 전후 출력 확인](../assets/oldest-batch35-20261225/optimized-wasm.json)에서 해당 입력의 WASM 전쪽 TSV와 PNG가 일치했다.

첫 칸 배경은 표 전체로 전파되지 않는다. 글·그림·표의 순서는 선택 범위와 클립보드 형식에 따라 결정한다. 표의 배경과 후속 문단, 셀 경계가 인쇄본과 일치했다. 실물 Office 간 전송은 원 PR의 시험 범위다.

공통 견본 4건과 편람은 전체 보호 검증에 포함했다. 원 PR별 검사와 별도로 통합 후보에서 전쪽 기준 하락과 쪽수 불일치를 검사했다.

[대표 쪽별 수치](../assets/oldest-batch35-20261225/10783/representatives.json)는 경로별 후보 1개에 대한 pixel match, visual accuracy proxy와 raw 실루엣을 구분해 기록했다. PNG의 색상 차이와 사람이 확인한 배치도 함께 판단했다.

임시 비교 경로는 `output/pr-review/oldest-batch35-20261225/redo/claims/`이며 최종 증적은 `mydocs/pr/assets/oldest-batch35-20261225/10783/`에 보존했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 안내](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 통합 후보 한 건의 두 출력 경로를 비교했다. 위의 쪽별 판독 결과와 한계를 전달한다. 원 head와 병합 SHA를 확인한 뒤 `gh pr review 10783 --comment --body-file`로 게시하고 API에서 본문과 실제 이미지 표시를 확인한다.

- native paste-hwp 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10783/native/paste-hwp/review_001.png` 및 같은 경로의 `overlay_001.png`
- native paste-hwpx 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10783/native/paste-hwpx/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm paste-hwp 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10783/wasm/paste-hwp/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm paste-hwpx 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10783/wasm/paste-hwpx/review_001.png` 및 같은 경로의 `overlay_001.png`
