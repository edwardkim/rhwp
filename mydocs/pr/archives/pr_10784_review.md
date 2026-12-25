# PR #10784 검토 — 수정: 글꼴 이름이 생략된 구형 수식을 HWPX 저장에서 보존하고 한글과 맞게 표시 (문서 #1291)

## 최종 판정

**승인.** 수식의 생략된 글꼴 이름과 저장 왕복을 확인했다. 제출과 다른 점수는 같은 환경에서 원 head도 동일했다. 통합 head `7dc3794c35b69893d16ed3f3f57a2a457809b1e3`의 로컬 검증 결과이며 병합 전에 CI를 확인한다.

## 접수와 적용

[원 PR #10784](https://github.com/edwardkim/rhwp/pull/10784) · planet6897 · 검토자 jangster77. 원 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`, 원 head `7c1ed179c1a17ad38d6d6c0a7bb5e160af230806`. 통합 기준 `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0`.

- `7ef593ff5b34` → `fee16d85c16f`
- `64d754beb3af` → `ed578632a43c`
- `36bcc84ed767` → `1f57d3b6dfd9`
- `95e84ef6f75b` → `941adae4ee64`
- `6b2233a4951a` → `11db89673995`
- `cd28155b8bda` → `2a926076e284`
- `0157202354da` → `c8f5be2262dc`
- `7c1ed179c1a1` → `beddde079ba9`

## 수정 내용과 경계

HWP5 수식 82개에서 글꼴 문자열 생략과 빈 문자열을 구별한다. rhwp가 변환한 HWPX만 생략된 글꼴을 구형 수식으로 복원한다. 일반 HWPX의 기본값은 그대로 적용한다. 저장 줄의 UTF-16 위치로 수식의 줄을 결정하고 첨자와 뺄셈표를 조정했다.

[회귀 검사](../../../tests/cases/docs_1291_implicit_equation_strings.rs)와 HWP → HWPX → HWP의 `--verify --verify-pages` 결과를 대조했다. [원본](../../../samples/docs1291/16826677.hwp)과 [한컴 2020 인쇄본](../../../pdf/docs1291/16826677-2020.pdf)은 모두 1쪽이다.

| 경로 | 제출값 | 같은 Mac의 원 head | 통합 후보 |
| --- | ---: | ---: | ---: |
| HWP Native | 98.80% | 98.73% | 98.73% |
| HWPX Native | 98.80% | 98.73% | 98.73% |
| HWP WASM | 98.74% | 98.58% | 98.58% |
| HWPX WASM | 98.74% | 98.58% | 98.58% |

원 PR을 다시 빌드해 같은 글꼴과 PDF로 확인했다. 같은 경로의 원본과 저장본, 원 head와 통합 후보의 PNG가 모두 일치했다. 제출 측정과 차이는 원 head에서도 재현됐습니다. 첨자 주변 여백과 그리스 문자 모양의 차이를 확대해서 확인했다.

통합 순서 2번째이며 원 커밋 18개 중 5~12번째를 적용했다. [실행한 회귀 검사](../assets/oldest-batch35-20261225/regression-cases.json)

[원 head 검사 상태와 커밋](../assets/oldest-batch35-20261225/pinned-heads.json) · [입력·인쇄본·글꼴·도구 해시](../assets/oldest-batch35-20261225/inputs.json)

편람 HWPX Native 383쪽은 원 제출값보다 낮은 쪽이 없었다. 전쪽 수치가 원 제출값과 같다.

## 검토 근거

[커밋 대응](../assets/oldest-batch35-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch35-20261225/local-validation.json) · [보호문서 전쪽](../assets/oldest-batch35-20261225/protected-bands.tsv) · [제출값 대조](../assets/oldest-batch35-20261225/claim-results.json)

96dpi Print 프로필로 독립 한컴 PDF와 Native Skia 및 새 로컬 WASM을 비교했다. raw 실루엣은 2px 이웃의 소수 둘째 자리 표시값이다. 비교 점수는 보조 지표이며 그림, 본문 위치와 표 경계는 직접 확인했다.

| 입력 | 경로 | 쪽수 기준 → 후보 | 최저 기준 → 후보 | TSV | 대조 이미지 |
| --- | --- | ---: | ---: | --- | --- |
| eq-hwp | native | 1 → 1 | 92.32% → 98.73% | [기준](../assets/oldest-batch35-20261225/10784/native/eq-hwp/base.tsv) · [후보](../assets/oldest-batch35-20261225/10784/native/eq-hwp/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10784/native/eq-hwp/origin.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10784/native/eq-hwp/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10784/native/eq-hwp/overlay_001.png) |
| eq-hwpx | native | 1 → 1 | 92.37% → 98.73% | [기준](../assets/oldest-batch35-20261225/10784/native/eq-hwpx/base.tsv) · [후보](../assets/oldest-batch35-20261225/10784/native/eq-hwpx/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10784/native/eq-hwpx/origin.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10784/native/eq-hwpx/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10784/native/eq-hwpx/overlay_001.png) |
| eq-hwp | wasm | 1 → 1 | 92.30% → 98.58% | [기준](../assets/oldest-batch35-20261225/10784/wasm/eq-hwp/base.tsv) · [후보](../assets/oldest-batch35-20261225/10784/wasm/eq-hwp/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10784/wasm/eq-hwp/origin.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10784/wasm/eq-hwp/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10784/wasm/eq-hwp/overlay_001.png) |
| eq-hwpx | wasm | 1 → 1 | 92.54% → 98.58% | [기준](../assets/oldest-batch35-20261225/10784/wasm/eq-hwpx/base.tsv) · [후보](../assets/oldest-batch35-20261225/10784/wasm/eq-hwpx/candidate.tsv) · [원 head](../assets/oldest-batch35-20261225/10784/wasm/eq-hwpx/origin.tsv) | 1쪽 [review](../assets/oldest-batch35-20261225/10784/wasm/eq-hwpx/review_001.png) · [overlay](../assets/oldest-batch35-20261225/10784/wasm/eq-hwpx/overlay_001.png) |

[동일 조건 재출력 비교](../assets/oldest-batch35-20261225/origin-comparison.json)의 전쪽 PNG와 PDF 해시를 확인했다.

[Native 확대](../assets/oldest-batch35-20261225/10784/native-eq-hwp-1.png) · [WASM 확대](../assets/oldest-batch35-20261225/10784/wasm-eq-hwp-1.png)에서 위는 인쇄본, 아래는 출력이다. 지수와 첨자의 줄 소속은 같고 β 및 아래첨자 주변의 공백에 차이가 남는다. 수식 글꼴 공급은 HYHWPEQ.TTF로 고정했고 파일 해시를 기록했다.

## 조판 원칙 준수 검토

[최적화 전후 출력 확인](../assets/oldest-batch35-20261225/optimized-wasm.json)에서 해당 입력의 WASM 전쪽 TSV와 PNG가 일치했다.

저장 시 생략 여부를 별도로 유지하고 실제 글자 위치와 수식의 줄 배치를 사용한다. 일반 HWPX에 같은 규칙을 적용하지 않는다. IR 검사 기준에 원래 입력에서 확인한 2행을 기록했고 하한은 유지했다.

공통 견본 4건과 편람은 전체 보호 검증에 포함했다. 원 PR별 검사와 별도로 통합 후보에서 전쪽 기준 하락과 쪽수 불일치를 검사했다.

[대표 쪽별 수치](../assets/oldest-batch35-20261225/10784/representatives.json)는 경로별 후보 1개에 대한 pixel match, visual accuracy proxy와 raw 실루엣을 구분해 기록했다. PNG의 색상 차이와 사람이 확인한 배치도 함께 판단했다.

임시 비교 경로는 `output/pr-review/oldest-batch35-20261225/redo/claims/`이며 최종 증적은 `mydocs/pr/assets/oldest-batch35-20261225/10784/`에 보존했다.

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | 일반 Open PR로 통합한다. [실행 기록](../assets/oldest-batch35-20261225/local-validation.json)에서 기준과 검증 head, 격리 Skia·전체 회귀·호스트 WASM·최적화 출력을 확인했다. |
| 기존 이슈·해결 PR | 충족 | [문서 #1291](https://github.com/planet6897/rhwp-issue-docs/issues/1291)의 글꼴 생략과 저장 문제를 원 HWP와 한컴 2020 인쇄로 확인했다. |
| 구현 근거와 일반성 | 충족 | 수식의 문자열 생략 여부와 문서 변환 출처를 사용한다. 빈 문자열, 일반 HWPX, 명시한 글꼴 변경을 따로 검사했다. |
| 측정과 배치 | 충족 | 수식의 글꼴 선택과 첨자 배치가 실제 수식 줄과 문자 위치에 연결된다. 양쪽 출력의 아래첨자와 그리스 문자를 확인했다. |
| 리베이스 기능 보존 | 비해당 | 기준판에 원 커밋을 순서대로 체리픽했다. 원 head의 전쪽 재출력과 통합 결과를 대조했다. |
| 최종 출력 소비 | 충족 | Native Skia와 WASM Canvas에서 원본과 재저장본의 PNG와 수식을 확인했다. |
| 분할·이어받기 | 비해당 | 수식 글꼴과 줄 소속을 다루며 표의 페이지 분할 계약은 변경하지 않았다. |
| 줄 소속과 점유 높이 | 충족 | 저장 줄에서 UTF-16 위치에 따라 수식 소속을 정한다. 비어 있는 글꼴 이름과 생략한 이름의 처리 차이를 왕복으로 확인했다. |
| 사례와 증거 | 충족 | 원 HWP와 두 종류의 글꼴 문자열을 가진 합성 문서, 명시적 글꼴 변경을 검사했다. |
| 기준값 변경 | 충족 | 원 입력의 IR 필드 검사 기록 2건을 추가했다. 정본 보호값과 수식의 시각 하한은 유지했다. |
| 회귀 선행 조건 | 충족 | 대상 전쪽의 후보 수치는 양쪽 모두 98% 이상이다. 원본과 저장본에서 관계 검사를 실행했다. |
| 확대 판독 | 충족 | 그리스 문자, 첨자와 뺄셈표의 위치를 확대했다. 남은 글자 간격을 위에 기록했다. |
| 주장과 범위 | 충족 | [입력과 해시](../assets/oldest-batch35-20261225/inputs.json) · [원 head와 후보](../assets/oldest-batch35-20261225/origin-comparison.json) · [회귀 항목](../assets/oldest-batch35-20261225/regression-cases.json) |

## Merge 후 contributor PR comment 계획

[Visual Sweep 안내](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 통합 후보 한 건의 두 출력 경로를 비교했다. 위의 쪽별 판독 결과와 한계를 전달한다. 원 head와 병합 SHA를 확인한 뒤 `gh pr review 10784 --comment --body-file`로 게시하고 API에서 본문과 실제 이미지 표시를 확인한다.

- native eq-hwp 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10784/native/eq-hwp/review_001.png` 및 같은 경로의 `overlay_001.png`
- native eq-hwpx 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10784/native/eq-hwpx/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm eq-hwp 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10784/wasm/eq-hwp/review_001.png` 및 같은 경로의 `overlay_001.png`
- wasm eq-hwpx 1쪽 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch35-20261225/10784/wasm/eq-hwpx/review_001.png` 및 같은 경로의 `overlay_001.png`
