# PR #10776 검토 — 수정: HWPX unknownch 글자를 네모로 그리고 저장할 때 원래 코드를 보존 (문서 #1275)

## 최종 판정

**승인.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

알 수 없는 문자의 표시와 글자 폭을 확인했다. 같은 Mac에서 다시 출력한 6쪽의 PNG와 수치가 원 head와 일치했다.


검토한 원 head `6a499a63117c342e71724ab26eb3af583ca574eb` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10776](https://github.com/edwardkim/rhwp/pull/10776) · planet6897 · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `6a499a63117c342e71724ab26eb3af583ca574eb`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `3c5e7a2b6dc6c4e8e1df612687610eff6a9386ae` | `5ad35ae9dcc0bfe89506c990ae34ff47eb52a30c` |
| `2bf4db36b8410b9b446f943e5b910084e88e9909` | `fc74acf1e0266a7c7d2faa70d296f1ef8c6bb890` |
| `328ccb59e17752360d750f78b81ab6509817f4af` | `8f11858372ffe7a1651c868edea7dbfb53759fcf` |
| `6a499a63117c342e71724ab26eb3af583ca574eb` | `56c1dd6baddc1fcaf50fdbd29b204f98ca162626` |


통합 순서 9번째로 고유 커밋 26개 중 21~24번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 4건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51607178648)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

unknownch의 네모 표시와 문자 코드 보존을 따로 확인한다. 원 제출값과 통합 후보의 차이는 동일 환경에서 원 head를 다시 실행해 검증한다.

## 원 head와 동일 환경에서 재검증

제출본은 3쪽 모두 100.00%다. 현재 Mac에서 동일한 문서, PDF 및 글꼴 공급 조건으로 원 head와 통합 후보를 각각 다시 렌더링했다. 원 head도 Native 99.94·99.99·99.99%, fresh WASM 99.75·99.98·99.98%였다. 해당 여섯 PNG 및 각 경로의 TSV가 통합 후보와 바이트 단위로 일치한다. 네모 위치를 확대해 원문과 대조했다. 제출 환경에서 쓴 글꼴 파일별 기록이 없어 차이를 특정 글꼴에 귀속하지 않는다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

## 시각 대조

96dpi, 인쇄 프로필, 2px 이웃 raw 실루엣을 소수 둘째 자리까지 비교했다. 기준판에 추가 쪽이 있으면 PDF에 대응하는 쪽을 비교하고 추가 쪽 수를 별도 기록했다.

| 문서 | 경로 | 기준 → 후보 쪽수 | 기준 → 후보 최저 | 제출본 | 원 head 재실행 | 기준 TSV | 후보 TSV | 대표 이미지 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3079287 | native | 2 → 2 | 99.47 → 99.94% | [native-fixed.tsv](../../../mydocs/pr/assets/issue_1275_unknown_character/3079287/native-fixed.tsv) | [original](../assets/oldest-batch34-20261225/10776/native/3079287/original.tsv) | [base](../assets/oldest-batch34-20261225/10776/native/3079287/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10776/native/3079287/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10776/native/3079287/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10776/native/3079287/review_001.png) |
| 3079289 | native | 1 → 1 | 99.93 → 99.99% | [native-fixed.tsv](../../../mydocs/pr/assets/issue_1275_unknown_character/3079289/native-fixed.tsv) | [original](../assets/oldest-batch34-20261225/10776/native/3079289/original.tsv) | [base](../assets/oldest-batch34-20261225/10776/native/3079289/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10776/native/3079289/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10776/native/3079289/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10776/native/3079289/review_001.png) |
| 3079287 | wasm | 2 → 2 | 99.43 → 99.75% | [wasm-fixed.tsv](../../../mydocs/pr/assets/issue_1275_unknown_character/3079287/wasm-fixed.tsv) | [original](../assets/oldest-batch34-20261225/10776/wasm/3079287/original.tsv) | [base](../assets/oldest-batch34-20261225/10776/wasm/3079287/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10776/wasm/3079287/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079287/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10776/wasm/3079287/review_001.png) |
| 3079289 | wasm | 1 → 1 | 99.88 → 99.98% | [wasm-fixed.tsv](../../../mydocs/pr/assets/issue_1275_unknown_character/3079289/wasm-fixed.tsv) | [original](../assets/oldest-batch34-20261225/10776/wasm/3079289/original.tsv) | [base](../assets/oldest-batch34-20261225/10776/wasm/3079289/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10776/wasm/3079289/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079289/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10776/wasm/3079289/review_001.png) |

입력 및 인쇄본의 경로·SHA-256·출력 도구와 검토 커밋은 [입력 확인](../assets/oldest-batch34-20261225/inputs.json)에, 경로별 글꼴 공급 목록의 해시와 쪽별 PNG 해시는 [전쪽 비교](../assets/oldest-batch34-20261225/page-comparison.json)에 기록했다.
- [3079287.hwpx](../../../samples/docs1275/3079287.hwpx) · [3079287-hwpx-2020.pdf](../../../pdf/docs1275/3079287-hwpx-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022
- [3079289.hwpx](../../../samples/docs1275/3079289.hwpx) · [3079289-hwpx-2020.pdf](../../../pdf/docs1275/3079289-hwpx-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022

## 제출값과 차이가 난 쪽

같은 Mac에서 원 head와 후보의 입력, PDF, 출력 경로, 글꼴 공급, DPI를 고정했다. 두 빌드의 전쪽 PNG와 TSV 바이트가 같았다. 제출 당시의 개별 글꼴 선택 기록이 없어 특정 글꼴을 원인으로 단정할 수 없다.

| 문서 | 경로 | 쪽 | 제출 % | 원 head 재실행 % | 후보 % | 대조 |
| --- | --- | --- | --- | --- | --- | --- |
| 3079287 | native | 1 | 100.00 | 99.94 | 99.94 | [overlay](../assets/oldest-batch34-20261225/10776/native/3079287/overlay_001.png) |
| 3079287 | native | 2 | 100.00 | 99.99 | 99.99 | [overlay](../assets/oldest-batch34-20261225/10776/native/3079287/overlay_002.png) |
| 3079289 | native | 1 | 100.00 | 99.99 | 99.99 | [overlay](../assets/oldest-batch34-20261225/10776/native/3079289/overlay_001.png) |
| 3079287 | wasm | 1 | 100.00 | 99.75 | 99.75 | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079287/overlay_001.png) |
| 3079287 | wasm | 2 | 100.00 | 99.98 | 99.98 | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079287/overlay_002.png) |
| 3079289 | wasm | 1 | 100.00 | 99.98 | 99.98 | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079289/overlay_001.png) |

편람 Native 383쪽을 보호문서의 HWP·HWPX 결과와 대조했다. 원 PR 제출값과 전쪽이 같았다.


## 조판 원칙 준수 검토

표시 기호와 재저장 코드의 검증은 적용한다. 쪽 이월과 줄 높이, 표 분할은 변경 범위 밖이다. 문자 네모 위치를 같은 원본·인쇄본에서 확인했다. [문자 보존 검사](../../../tests/cases/docs_1275_unknown_character.rs)와 세 쪽의 전쪽 TSV, 원 head 재실행 자료를 대조했다.

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 아래의 대표 쪽을 원 PR의 검토 결과와 함께 게시한다. 통합 후보 1개를 두 경로에서 비교했다. 위치와 남은 차이는 [대표 쪽별 판독](../assets/oldest-batch34-20261225/representative-pages.json)에서 확인했다. 수치는 자동 비교의 보조값이다.

| 입력 | 쪽 | 출력 | raw | pixel match | visual accuracy proxy | 검토 | 오버레이 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3079287 | 1 | native | 99.94% | 98.89% | 12.89% | [review](../assets/oldest-batch34-20261225/10776/native/3079287/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10776/native/3079287/overlay_001.png) |
| 3079287 | 2 | native | 99.99% | 96.78% | 14.74% | [review](../assets/oldest-batch34-20261225/10776/native/3079287/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10776/native/3079287/overlay_002.png) |
| 3079289 | 1 | native | 99.99% | 96.83% | 15.31% | [review](../assets/oldest-batch34-20261225/10776/native/3079289/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10776/native/3079289/overlay_001.png) |
| 3079287 | 1 | wasm | 99.75% | 98.93% | 16.70% | [review](../assets/oldest-batch34-20261225/10776/wasm/3079287/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079287/overlay_001.png) |
| 3079287 | 2 | wasm | 99.98% | 96.87% | 17.84% | [review](../assets/oldest-batch34-20261225/10776/wasm/3079287/review_002.png) | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079287/overlay_002.png) |
| 3079289 | 1 | wasm | 99.98% | 96.87% | 16.83% | [review](../assets/oldest-batch34-20261225/10776/wasm/3079289/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10776/wasm/3079289/overlay_001.png) |

각 이미지의 경로를 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch34-20261225/<상대경로>`에 연결한다. 응답과 SHA-256을 대조한 뒤 원 PR에 전쪽 TSV와 함께 게시한다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
