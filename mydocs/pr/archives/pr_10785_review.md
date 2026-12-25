# PR #10785 검토 — perf(renderer): skip repeated RGB lookups in Print palette scans

## 최종 판정

**메인터너 보정 후 수용 가능.** 기존 띠별 RGB 처리와 결합한 뒤 투명도 및 색 수 경계와 Print 결과를 확인했다. 통합 head `7dc3794c35b69893d16ed3f3f57a2a457809b1e3`의 로컬 검증 결과이며 병합 전에 CI를 확인한다.

## 접수와 적용

[원 PR #10785](https://github.com/edwardkim/rhwp/pull/10785) · Tsuring · 검토자 jangster77. 원 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`, 원 head `4a40e91291ef7df9a3c22e3035846abe5232daa8`. 통합 기준 `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0`.

- `4a40e91291ef` → `85d31da8994b`

## 수정 내용과 경계

rHWP 첫 기여를 보내주셔서 감사한다. 연속 픽셀의 RGB가 바로 앞과 같을 때 색상 집합을 다시 조회하지 않습니다. 흑백을 미리 넣는 256색 경계와 1024색 경계를 유지하고, 마지막 픽셀도 투명도를 확인했다.

최신 devel의 #10739가 같은 함수에 띠별 RGB 바이트 입력을 추가했다. 이 충돌에서 기존 바이트 단위 진입점을 남기고 각 RGB 세 바이트를 새 반복자에 넘겼습니다. [보정 근거](../../working/task_m100_10779_stage1.md)와 [띠 회귀](../../../tests/cases/issue_10298_cropped_bmp_print_bands.rs)를 확인했다.

한컴 2024 기준 공개 입력 3건의 Native와 WASM Print SVG 및 내장 이미지 23개가 각각 같은 SHA-256을 냈습니다. 세 SVG의 해시 앞 12자리도 원 제출값과 같습니다. #10739의 6쪽은 기존 8개 공급 파일을 명시해 재측정했다. 이 결과는 연속 중복 제거가 출력에 미치는 영향을 확인한 것이다. 원 PR의 Linux 성능 측정은 색상 조회에 한정됩니다.

통합 순서 3번째이며 원 커밋 18개 중 13번째를 적용했다. [실행한 회귀 검사](../assets/oldest-batch35-20261225/regression-cases.json)

[원 head 검사 상태와 커밋](../assets/oldest-batch35-20261225/pinned-heads.json) · [입력·인쇄본·글꼴·도구 해시](../assets/oldest-batch35-20261225/inputs.json)

원 head는 최신 devel과 충돌했고 접수 시점에 공개된 검사 결과가 없었다. 검토자 jangster77이 `85d31da8994b`에서 충돌을 해소하고 `d687ae289f`에서 형식을 정리했다. 최종 통합 후보에서 검사한다.

## 검토 근거

[커밋 대응](../assets/oldest-batch35-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch35-20261225/local-validation.json) · [보호문서 전쪽](../assets/oldest-batch35-20261225/protected-bands.tsv) · [제출값 대조](../assets/oldest-batch35-20261225/claim-results.json)

96dpi Print 프로필로 독립 한컴 PDF와 Native Skia 및 새 로컬 WASM을 비교했다. raw 실루엣은 2px 이웃의 소수 둘째 자리 표시값이다. 비교 점수는 보조 지표이며 그림, 본문 위치와 표 경계는 직접 확인했다.

| 입력 | 경로 | 쪽수 기준 → 후보 | 최저 기준 → 후보 | TSV | 대조 이미지 |
| --- | --- | ---: | ---: | --- | --- |
| 10739-device-edge | native | 6 → 6 | 99.44% → 99.44% | [기준](../assets/oldest-batch35-20261225/10785/native/10739-device-edge/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/native/10739-device-edge/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/native/10739-device-edge/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/native/10739-device-edge/overlay_001.png) / 5쪽 [review](../assets/oldest-batch35-20261225/10785/native/10739-device-edge/review_005.png) · [overlay](../assets/oldest-batch35-20261225/10785/native/10739-device-edge/overlay_005.png) |
| bitmap-crop-palette-controls | native | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10785/native/bitmap-crop-palette-controls/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/native/bitmap-crop-palette-controls/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/native/bitmap-crop-palette-controls/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/native/bitmap-crop-palette-controls/overlay_001.png) |
| bitmap-indexed-color-controls | native | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10785/native/bitmap-indexed-color-controls/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/native/bitmap-indexed-color-controls/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/native/bitmap-indexed-color-controls/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/native/bitmap-indexed-color-controls/overlay_001.png) |
| bitmap-white-palette-controls | native | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10785/native/bitmap-white-palette-controls/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/native/bitmap-white-palette-controls/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/native/bitmap-white-palette-controls/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/native/bitmap-white-palette-controls/overlay_001.png) |
| 10739-device-edge | wasm | 6 → 6 | 99.51% → 99.51% | [기준](../assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/overlay_001.png) / 5쪽 [review](../assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/review_005.png) · [overlay](../assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/overlay_005.png) |
| bitmap-crop-palette-controls | wasm | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10785/wasm/bitmap-crop-palette-controls/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/wasm/bitmap-crop-palette-controls/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/wasm/bitmap-crop-palette-controls/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/wasm/bitmap-crop-palette-controls/overlay_001.png) |
| bitmap-indexed-color-controls | wasm | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10785/wasm/bitmap-indexed-color-controls/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/wasm/bitmap-indexed-color-controls/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/wasm/bitmap-indexed-color-controls/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/wasm/bitmap-indexed-color-controls/overlay_001.png) |
| bitmap-white-palette-controls | wasm | 1 → 1 | 100.00% → 100.00% | [기준](../assets/oldest-batch35-20261225/10785/wasm/bitmap-white-palette-controls/base.tsv) · [후보](../assets/oldest-batch35-20261225/10785/wasm/bitmap-white-palette-controls/candidate.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10785/wasm/bitmap-white-palette-controls/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10785/wasm/bitmap-white-palette-controls/overlay_001.png) |

[Print 결과](../assets/oldest-batch35-20261225/10785/print.json) · [색상 수 경계 검사](../assets/oldest-batch35-20261225/10785/palette.txt)

## 조판 원칙 준수 검토

**비해당.** Print 색상 수 계산만 변경했고 줄·표 배치와 행 분할을 바꾸지 않았다.

[최적화 전후 출력 확인](../assets/oldest-batch35-20261225/optimized-wasm.json)에서 해당 입력의 WASM 전쪽 TSV와 PNG가 일치했다.

색 개수와 알파 판정은 Print 이미지의 인코딩에 영향을 주므로 첫색·불투명 경계와 원본 SHA를 비교했다. 가장자리 그림의 색조에 차이가 남지만 두 경로 모두 기존 값과 동일했다. 시간은 색상 루프의 국소 측정이다.

공통 견본 4건과 편람은 전체 보호 검증에 포함했다. 원 PR별 검사와 별도로 통합 후보에서 전쪽 기준 하락과 쪽수 불일치를 검사했다.

[대표 쪽별 수치](../assets/oldest-batch35-20261225/10785/representatives.json)는 경로별 후보 1개에 대한 pixel match, visual accuracy proxy와 raw 실루엣을 구분해 기록했다. PNG의 색상 차이와 사람이 확인한 배치도 함께 판단했다.

임시 비교 경로는 `output/pr-review/oldest-batch35-20261225/redo/claims/`이며 최종 증적은 `mydocs/pr/assets/oldest-batch35-20261225/10785/`에 보존했다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 안내](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 통합 후보 한 건의 두 출력 경로를 비교했다. 위의 쪽별 판독 결과와 한계를 전달한다. 원 head와 병합 SHA를 확인한 뒤 `gh pr review 10785 --comment --body-file`로 게시하고 API에서 본문과 실제 이미지 표시를 확인한다.

- native 10739-device-edge 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/native/10739-device-edge/review_001.png` 및 같은 경로의 `overlay_001.png`
- native 10739-device-edge 5쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/native/10739-device-edge/review_005.png` 및 같은 경로의 `overlay_005.png`
- native bitmap-crop-palette-controls 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/native/bitmap-crop-palette-controls/review_001.png` 및 같은 경로의 `overlay_001.png`
- native bitmap-indexed-color-controls 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/native/bitmap-indexed-color-controls/review_001.png` 및 같은 경로의 `overlay_001.png`
- native bitmap-white-palette-controls 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/native/bitmap-white-palette-controls/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm 10739-device-edge 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm 10739-device-edge 5쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/wasm/10739-device-edge/review_005.png` 및 같은 경로의 `overlay_005.png`
- wasm bitmap-crop-palette-controls 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/wasm/bitmap-crop-palette-controls/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm bitmap-indexed-color-controls 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/wasm/bitmap-indexed-color-controls/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm bitmap-white-palette-controls 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10785/wasm/bitmap-white-palette-controls/review_001.png` 및 같은 경로의 `overlay_001.png`
