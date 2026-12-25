# PR #10786 검토 — fix(layout): 탭 뒤 인라인 표의 줄 판정과 표 선언 높이를 한글에 맞춤

## 최종 판정

**메인터너 보정 후 수용 가능.** 탭이 있는 표와 마지막 행의 높이를 검증했다. 원 TSV의 줄 끝을 정리했고 점수는 보존했다. 통합 head `7dc3794c35b69893d16ed3f3f57a2a457809b1e3`의 로컬 검증 결과이며 병합 전에 CI를 확인한다.

## 접수와 적용

[원 PR #10786](https://github.com/edwardkim/rhwp/pull/10786) · planet6897 · 검토자 jangster77. 원 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`, 원 head `ce26ec011d880503c2de43813f7dae35e999979d`. 통합 기준 `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0`.

- `2705a6486f83` → `a284f10dbc4b`
- `1796c1170633` → `6388c9467314`
- `f37e32380a35` → `c741d175e478`
- `529276fafb79` → `7adc01699dc7`
- `ce26ec011d88` → `7d329693c404`

## 수정 내용과 경계

탭 뒤의 인라인 표가 현재 줄에 들어가는지 실제 줄 채움의 탭 규칙으로 판단했다. 탭 위치의 소수점 오차로 전진하지 않는 경우에도 다음 위치를 찾는다. 마지막 행 안쪽 표의 글줄은 칸 안 여백까지 허용하고 표의 선언 높이를 지켰다.

[회귀 검사](../../../tests/cases/docs1288_tabbed_inline_table_row.rs)는 실제 탭과 표 넓이의 경계, 저장 후의 줄 소속과 쪽수를 검사한다. 3179300은 한컴 2024와 같은 39쪽, 1068710은 한컴 2020과 같은 32쪽이다. 제출 TSV 다섯 개는 줄 끝만 LF로 통일하고 수치 525개를 보존했다.

제출값보다 낮았던 Native 3쪽과 WASM 6쪽은 원 head를 같은 Mac에서 다시 출력해 비교했다. 3179300 8쪽의 표와 1068710의 5·7·29쪽을 직접 확인했다. 3179300에서 원 입력의 테두리 없는 표 4건은 기존 본문 초과 기록에 근거를 남겼습니다.

통합 순서 4번째이며 원 커밋 18개 중 14~18번째를 적용했다. [실행한 회귀 검사](../assets/oldest-batch35-20261225/regression-cases.json)

[원 head 검사 상태와 커밋](../assets/oldest-batch35-20261225/pinned-heads.json) · [입력·인쇄본·글꼴·도구 해시](../assets/oldest-batch35-20261225/inputs.json)

검토자 jangster77의 `b4cb30af36`은 TSV의 CRLF만 LF로 바꿨다. 원 PR의 실측 수치와 기준은 동일하다.

편람 HWPX Native 383쪽은 원 제출값보다 낮은 쪽이 없었다. 전쪽 수치가 원 제출값과 같다.

## 검토 근거

[커밋 대응](../assets/oldest-batch35-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch35-20261225/local-validation.json) · [보호문서 전쪽](../assets/oldest-batch35-20261225/protected-bands.tsv) · [제출값 대조](../assets/oldest-batch35-20261225/claim-results.json)

96dpi Print 프로필로 독립 한컴 PDF와 Native Skia 및 새 로컬 WASM을 비교했다. raw 실루엣은 2px 이웃의 소수 둘째 자리 표시값이다. 비교 점수는 보조 지표이며 그림, 본문 위치와 표 경계는 직접 확인했다.

| 입력 | 경로 | 쪽수 기준 → 후보 | 최저 기준 → 후보 | TSV | 대조 이미지 |
| --- | --- | ---: | ---: | --- | --- |
| 1068710 | native | 33 → 32 | 1.53% → 98.86% | [기준](../assets/oldest-batch35-20261225/10786/native/1068710/base.tsv) · [후보](../assets/oldest-batch35-20261225/10786/native/1068710/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10786/native/1068710/origin.tsv) | 5쪽 [review](../assets/oldest-batch35-20261225/10786/native/1068710/review_005.png) · [overlay](../assets/oldest-batch35-20261225/10786/native/1068710/overlay_005.png) / 7쪽 [review](../assets/oldest-batch35-20261225/10786/native/1068710/review_007.png) · [overlay](../assets/oldest-batch35-20261225/10786/native/1068710/overlay_007.png) / 29쪽 [review](../assets/oldest-batch35-20261225/10786/native/1068710/review_029.png) · [overlay](../assets/oldest-batch35-20261225/10786/native/1068710/overlay_029.png) |
| 3179300 | native | 41 → 39 | 0.31% → 98.49% | [기준](../assets/oldest-batch35-20261225/10786/native/3179300/base.tsv) · [후보](../assets/oldest-batch35-20261225/10786/native/3179300/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10786/native/3179300/origin.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10786/native/3179300/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10786/native/3179300/overlay_001.png) / 8쪽 [review](../assets/oldest-batch35-20261225/10786/native/3179300/review_008.png) · [overlay](../assets/oldest-batch35-20261225/10786/native/3179300/overlay_008.png) |
| 1068710 | wasm | 33 → 32 | 1.54% → 98.73% | [기준](../assets/oldest-batch35-20261225/10786/wasm/1068710/base.tsv) · [후보](../assets/oldest-batch35-20261225/10786/wasm/1068710/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10786/wasm/1068710/origin.tsv) | 5쪽 [review](../assets/oldest-batch35-20261225/10786/wasm/1068710/review_005.png) · [overlay](../assets/oldest-batch35-20261225/10786/wasm/1068710/overlay_005.png) / 7쪽 [review](../assets/oldest-batch35-20261225/10786/wasm/1068710/review_007.png) · [overlay](../assets/oldest-batch35-20261225/10786/wasm/1068710/overlay_007.png) / 29쪽 [review](../assets/oldest-batch35-20261225/10786/wasm/1068710/review_029.png) · [overlay](../assets/oldest-batch35-20261225/10786/wasm/1068710/overlay_029.png) |
| 3179300 | wasm | 41 → 39 | 0.32% → 98.47% | [기준](../assets/oldest-batch35-20261225/10786/wasm/3179300/base.tsv) · [후보](../assets/oldest-batch35-20261225/10786/wasm/3179300/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10786/wasm/3179300/origin.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10786/wasm/3179300/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10786/wasm/3179300/overlay_001.png) / 8쪽 [review](../assets/oldest-batch35-20261225/10786/wasm/3179300/review_008.png) · [overlay](../assets/oldest-batch35-20261225/10786/wasm/3179300/overlay_008.png) |

[동일 조건 재출력 비교](../assets/oldest-batch35-20261225/origin-comparison.json)의 전쪽 PNG와 PDF 해시를 확인했다.

기준판은 41쪽과 33쪽을 만들어 PDF의 39쪽과 32쪽을 초과했다. 기준 TSV에는 PDF와 공통인 쪽만 채점했다. 쪽 이동 후에는 같은 번호라도 내용이 다르므로 전체 쪽수와 표 위치를 함께 확인했다. 후보는 PDF와 쪽수가 같고 모든 쪽에서 원 head 재실행과 동일했다.

| 문서 | 경로 | 쪽 | 제출값 | 원 head 재실행과 후보 |
| --- | --- | ---: | ---: | ---: |
| 1068710 | native | 5 | 99.98% | 99.97% |
| 1068710 | native | 7 | 99.95% | 99.94% |
| 1068710 | native | 29 | 99.32% | 99.31% |
| 1068710 | wasm | 1 | 98.80% | 98.73% |
| 1068710 | wasm | 5 | 99.97% | 99.96% |
| 1068710 | wasm | 7 | 99.95% | 99.94% |
| 1068710 | wasm | 10 | 99.98% | 99.97% |
| 1068710 | wasm | 29 | 99.31% | 99.29% |
| 3179300 | wasm | 1 | 100.00% | 99.98% |

3179300 8쪽의 표는 Native·WASM 모두 y=381.9~1022.9px이고 PDF는 381.5~1021.9px다. 3179300 1쪽 목록과 8쪽의 확인란, 1068710 5·7쪽의 문단과 29쪽의 동의서 표를 대조했다. 확인란·괘선과 줄 소속이 유지됐고 29쪽의 작은 글자 획과 공백에는 차이가 남았다. 제출 시점의 각 글꼴 선택 기록이 없어 특정 글꼴을 원인으로 지목하지 않았다.

[확인란 확대](../assets/oldest-batch35-20261225/10786/native-3179300-8.png) · [동의서 확대](../assets/oldest-batch35-20261225/10786/wasm-1068710-29.png)

[줄 끝 정리 내역](../assets/oldest-batch35-20261225/10786-tsv-normalization.json)

## 조판 원칙 준수 검토

[최적화 전후 출력 확인](../assets/oldest-batch35-20261225/optimized-wasm.json)에서 해당 입력의 WASM 전쪽 TSV와 PNG가 일치했다.

문단의 탭 위치와 표의 가용 폭으로 줄 소속을 판단하고 마지막 행은 원래 높이와 칸 안 여백을 사용한다. 기존 테두리 없는 표 4건을 본문 초과 기록에 명시했고 보이는 괘선은 인쇄본과 1px 이내다. 쪽수와 탭 경계 회귀를 함께 확인했다.

공통 견본 4건과 편람은 전체 보호 검증에 포함했다. 원 PR별 검사와 별도로 통합 후보에서 전쪽 기준 하락과 쪽수 불일치를 검사했다.

[대표 쪽별 수치](../assets/oldest-batch35-20261225/10786/representatives.json)는 경로별 후보 1개에 대한 pixel match, visual accuracy proxy와 raw 실루엣을 구분해 기록했다. PNG의 색상 차이와 사람이 확인한 배치도 함께 판단했다.

임시 비교 경로는 `output/pr-review/oldest-batch35-20261225/redo/claims/`이며 최종 증적은 `mydocs/pr/assets/oldest-batch35-20261225/10786/`에 보존했다.

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | 일반 Open PR로 통합한다. [실행 기록](../assets/oldest-batch35-20261225/local-validation.json)에서 기준과 검증 head, 격리 Skia·전체 회귀·호스트 WASM·최적화 출력을 확인했다. |
| 기존 이슈·해결 PR | 충족 | [문서 #1288](https://github.com/planet6897/rhwp-issue-docs/issues/1288)의 쪽수 비교와 탭 앞뒤 경계를 확인했다. 원본을 열 때 과다한 쪽이 생기는 조건이었다. |
| 구현 근거와 일반성 | 충족 | 글자 크기의 배수를 추정하지 않고 탭을 채우는 실제 규칙을 사용한다. 폭 11000·12200 HU와 탭 추가 사례를 대조했다. |
| 측정과 배치 | 충족 | 표의 가용 폭과 탭 위치를 줄 채우기와 함께 계산한다. 실제 표의 시작과 끝을 인쇄 좌표에 대조했다. |
| 리베이스 기능 보존 | 비해당 | 기준판에 원 커밋을 순서대로 체리픽했다. 원 head의 전쪽 재출력과 통합 결과를 대조했다. |
| 최종 출력 소비 | 충족 | Native Skia와 WASM Canvas의 실제 표 경계와 확인란을 확인했다. |
| 분할·이어받기 | 충족 | 8쪽 확인란 표의 하단까지 한 쪽에 들어갔다. 두 파일에서 다음 내용과 총 쪽수, HWP·HWPX 재열기 후 39·32쪽을 확인했다. |
| 줄 소속과 점유 높이 | 충족 | 저장 줄과 탭 수를 바꾼 대조군에서 첫 줄 소속과 다음 줄 이월을 검사했다. 마지막 행은 표 높이와 셀 여백을 함께 사용한다. |
| 사례와 증거 | 충족 | 실물 문서 2개와 탭·폭을 변경한 합성 입력을 구분했다. |
| 기준값 변경 | 충족 | 원 입력의 바깥 표 초과 4건을 별도 기록했다. 27·29·30·32쪽의 안쪽 괘선은 인쇄와 1px 이내다. |
| 회귀 선행 조건 | 충족 | 대상 전쪽의 후보 수치는 양쪽 모두 98% 이상이다. 원본과 저장본에서 관계 검사를 실행했다. |
| 확대 판독 | 충족 | 확인란과 동의서의 표 제목, 테두리와 작은 글자의 간격을 확대해서 대조했다. |
| 주장과 범위 | 충족 | [입력과 해시](../assets/oldest-batch35-20261225/inputs.json) · [원 head와 후보](../assets/oldest-batch35-20261225/origin-comparison.json) · [회귀 항목](../assets/oldest-batch35-20261225/regression-cases.json) |

## Merge 후 contributor PR comment 계획

[Visual Sweep 안내](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 통합 후보 한 건의 두 출력 경로를 비교했다. 위의 쪽별 판독 결과와 한계를 전달한다. 원 head와 병합 SHA를 확인한 뒤 `gh pr review 10786 --comment --body-file`로 게시하고 API에서 본문과 실제 이미지 표시를 확인한다.

- native 1068710 5쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/native/1068710/review_005.png` 및 같은 경로의 `overlay_005.png`
- native 1068710 7쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/native/1068710/review_007.png` 및 같은 경로의 `overlay_007.png`
- native 1068710 29쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/native/1068710/review_029.png` 및 같은 경로의 `overlay_029.png`
- native 3179300 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/native/3179300/review_001.png` 및 같은 경로의 `overlay_001.png`
- native 3179300 8쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/native/3179300/review_008.png` 및 같은 경로의 `overlay_008.png`
- wasm 1068710 5쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/wasm/1068710/review_005.png` 및 같은 경로의 `overlay_005.png`
- wasm 1068710 7쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/wasm/1068710/review_007.png` 및 같은 경로의 `overlay_007.png`
- wasm 1068710 29쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/wasm/1068710/review_029.png` 및 같은 경로의 `overlay_029.png`
- wasm 3179300 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/wasm/3179300/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm 3179300 8쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10786/wasm/3179300/review_008.png` 및 같은 경로의 `overlay_008.png`
