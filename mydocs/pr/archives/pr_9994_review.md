# PR #9994 리뷰 — 가운데 정렬 셀의 저장 줄 끝 기준

## 최종 판정

**승인.** 로컬 통합 후보 `b5285f2331bd`에서 원 PR의 변경을 검증했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9994](https://github.com/edwardkim/rhwp/pull/9994) · `planet6897` · devel |
| 원 head | `2267e045d08d2c5a1dfb6954e28acde0af9d34be` |
| 기준 devel | `13aec302fce22bc112653673261fb83279268e7d` |
| 통합 코드 후보 | `f799fe906a1030ab9f3129514aeae0cc92e4d707` |
| 관련 이슈 | [#9960](https://github.com/edwardkim/rhwp/issues/9960) |

## 변경과 검토 범위

- 저장된 마지막 줄 끝을 사용해 셀 가운데 정렬 여유 공간을 결정한다. 셀 안 제목·그림과 뒤쪽 표의 소유와 순서를 확인한다.
- 교육비 지원 계획 9쪽의 개선과 kps-ai 60쪽의 기존 배치 보존을 비교한다.
- 교육비 원본에 0.01pt 문자 세 곳이 실제로 들어 있다. 제품 탐지 규칙은 두고 테스트 자료의 기존 허용 목록에 관측 근거를 추가한다.

## 체리픽과 보정

| 원 커밋 | 통합 커밋 |
| --- | --- |
| `b6779ba79fc594b66790e05f380e007762915b39` | `2f1dec88841da811832b174b70da8ff8b4d998a2` |
| `2267e045d08d2c5a1dfb6954e28acde0af9d34be` | `8196eb22fdf566a881cfd9a143d61a3bbc0cebe4` |

## 최신 devel 재현

교육비 지원 계획 9쪽은 기준 Native·WASM 모두 한컴 인쇄본의 가운데 정렬 영역과 차이가 있다.

## 검증 입력과 결과

- 원본 `samples/issue9960/education_cost_support_plan.hwpx` · SHA-256 `a505d486c6fc6485a695b10c9a79c2b0c1c09516caced78ce904d33b1aac0969`
- 독립 기준 `pdf/issue9960/education_cost_support_plan-2020.pdf` · SHA-256 `8a7c4554e1151da797a31ec13aad3b15c30d5e884b3059666d7622f79510a60d`
- 데스크톱 Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 Print · 12쪽
- 주장 확인 쪽 9 · Native/fresh WASM Print 96 DPI

- 원본 `samples/kps-ai.hwp` · SHA-256 `9b0fceb3d96956f27c893e15a72a1ad94f7ee005bd581381a1aadfcb1f57a7b9`
- 독립 기준 `pdf/issue9960/kps-ai-2020.pdf` · SHA-256 `1724c40c3a53805cfea534175286a559538b7a58f77f2e27e39343dfc3c0af60`
- 데스크톱 Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 Print · 77쪽
- 주장 확인 쪽 60 · Native/fresh WASM Print 96 DPI

최종 증적과 검증 결과를 이 절에 갱신한다.


## 현재 코드 실측

- 교육비 9쪽의 본문 상자와 하단 표, 다음 소득·재산조사 제목의 배치를 인쇄본과 확인했다. Native는 99.81%이며, kps-ai 60쪽은 100.00%다.
- 제품 CLI의 숨은 글자 탐지에서 원본의 0.01pt 문자 세 곳을 확인했다. 회귀 코퍼스의 예외는 해당 문서와 근거로 한정한다.

## 원 PR head와 통합 후보의 Visual Sweep

| 입력 | 경로 | 측정 쪽수 | 최저 | 원 PR 재현본 대비 하락 | 전체 TSV |
| --- | --- | ---: | --- | ---: | --- |
| education-cost | native | 12/12 | 99.41% (4쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/education-cost/native/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/education-cost/native/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/education-cost/native/comparison.json) |
| education-cost | wasm | 12/12 | 99.39% (4쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/comparison.json) |
| kps-ai | native | 1/77 | 100.00% (60쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/kps-ai/native/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/kps-ai/native/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/kps-ai/native/comparison.json) |
| kps-ai | wasm | 1/77 | 100.00% (60쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/comparison.json) |

`kps-ai`는 원 PR이 77쪽 중 60쪽을 기존 배치 대조군으로 제출한 범위입니다.

### 같은 쪽의 직접 증적

- `education-cost` 9쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/education-cost/native/raw-009.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/education-cost/native/pdf-009.png) · [review](../assets/planet_arc_10013_20261207/claims/education-cost/native/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/education-cost/native/overlay-009.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/raw-009.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/pdf-009.png) · [review](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/overlay-009.png)
- `kps-ai` 60쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/kps-ai/native/raw-060.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/kps-ai/native/pdf-060.png) · [review](../assets/planet_arc_10013_20261207/claims/kps-ai/native/review-060.png) · [overlay](../assets/planet_arc_10013_20261207/claims/kps-ai/native/overlay-060.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/raw-060.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/pdf-060.png) · [review](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/review-060.png) · [overlay](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/overlay-060.png)

## 통합 후보의 로컬 검사

최소 글꼴 환경의 Rust 회귀와 Native Skia 검사 결과입니다. [검증 기록](../assets/planet_arc_10013_20261207/rust-validation.json)

## Merge 후 contributor PR comment 계획

- 원 head와 **승인** 판정을 본문의 체리픽·검증 기록과 함께 확인합니다. 통합 PR 링크, 실제 병합 SHA, 통과한 검사, 원 기여에 대한 감사를 남깁니다.
- 한컴 Print와 동일 쪽을 확인한 결과를 설명하고, 아래 review·overlay를 실제 병합 SHA로 고정한 Markdown 이미지로 게시합니다.

| 입력 | 경로 | 페이지 | raw 실루엣 | review · overlay |
| --- | --- | ---: | ---: | --- |
| education-cost | native | 9 | 99.81% | [review](../assets/planet_arc_10013_20261207/claims/education-cost/native/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/education-cost/native/overlay-009.png) |
| education-cost | wasm | 9 | 99.81% | [review](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/education-cost/wasm/overlay-009.png) |
| kps-ai | native | 60 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/kps-ai/native/review-060.png) · [overlay](../assets/planet_arc_10013_20261207/claims/kps-ai/native/overlay-060.png) |
| kps-ai | wasm | 60 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/review-060.png) · [overlay](../assets/planet_arc_10013_20261207/claims/kps-ai/wasm/overlay-060.png) |
