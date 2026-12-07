# PR #9986 리뷰 — 분할 표 조각의 저장 행 영역과 본문 하단

## 최종 판정

**승인.** 로컬 통합 후보 `b5285f2331bd`에서 원 PR의 변경을 검증했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9986](https://github.com/edwardkim/rhwp/pull/9986) · `planet6897` · devel |
| 원 head | `7ff86eff42617307bb53b4cef46d6fea0be4ad6e` |
| 기준 devel | `13aec302fce22bc112653673261fb83279268e7d` |
| 통합 코드 후보 | `f799fe906a1030ab9f3129514aeae0cc92e4d707` |
| 관련 이슈 | [#9909](https://github.com/edwardkim/rhwp/issues/9909) |

## 변경과 검토 범위

- 이어 붙는 표 조각은 저장 행 영역과 실제 첫 컷으로 공간을 예약한다.
- 원산지 표시 시행령 14·15쪽에서 표의 행이, 중대재해 사례 8·9쪽에서 뒤 이어지는 문장이 각각 한컴 인쇄본과 같은 쪽에 놓이는지 확인한다.
- 본문 넘침 원장의 두 항목과 #10015 및 기존 #8651 항목은 모두 유지한다.

## 체리픽과 보정

| 원 커밋 | 통합 커밋 |
| --- | --- |
| `f022b4bbf9b9027470202dd516b73c0ed1cdb15d` | `9588c441a158d9d201c3c7b3d907f2a9d325ae70` |
| `c9b90c47b75a2bd677c539923bf8b4574cc724f2` | `cfaccba60fd2f59d0f1296a83a8acc63e24ac213` |
| `8e4d5190dd422a4601b19d8045215ad96839444c` | `2103525ecfad69a71bdb769341a2184f8d2285cf` |
| `02ec39c16c990611e73ad7da0bbe206d4686ee1a` | `09d15bb54c5a060f27f925be6b4bfdaca08e6ca6` |
| `d04df61e8dafddf0d880c0e30a5e3ac28097ffab` | `6845355a346f3d6f1fec9b2ca73bd109e3aa682d` |
| `7ff86eff42617307bb53b4cef46d6fea0be4ad6e` | `c94e8dc954e9c83356b6cabdb991a37496f4426a` |

두 PR이 같은 파일 끝에 추가한 본문 넘침 항목을 함께 유지했다. #10015의 후속 이동과 기존 #8651 행도 보존했다. TSV 줄바꿈만 정리한 커밋은 `c080f49ede`다.

## 최신 devel 재현

원산지 표시 시행령의 15쪽과 중대재해 사례의 연결 구간에서 분할 전후 대조가 필요하다.

## 검증 입력과 결과

- 원본 `samples/issue9909_origin_label_decree_amendment.hwp` · SHA-256 `847d9913a417d6716531d5521b09b27edf7cd0049fe2ad5b566ab5b94b636485`
- 독립 기준 `pdf/issue9909/origin_label_decree_amendment-2024.pdf` · SHA-256 `251e33e6ac8ed811b32fcb790780a48a39b0ce2f46148813489c58ab5285dea3`
- 데스크톱 Hwp 2024 13.0.0.4225 · Hancom PDF 1.3.0.550 Print · 16쪽
- 주장 확인 쪽 14,15 · Native/fresh WASM Print 96 DPI

- 원본 `samples/issue9909_serious_accident_cases_2026_06.hwp` · SHA-256 `78a31bff3d3232000f91f2934f39233b0912a63a39da87fc683a68b289bd8e4c`
- 독립 기준 `pdf/issue9909/serious_accident_cases_2026_06-2024.pdf` · SHA-256 `4747b6df3c9fac630cc3ea28e62a795958d60f8bee3043f28205605f0c2d4369`
- 데스크톱 Hwp 2024 13.0.0.564 · Hancom PDF 1.3.0.404 Print · 15쪽
- 주장 확인 쪽 8,9 · Native/fresh WASM Print 96 DPI

최종 증적과 검증 결과를 이 절에 갱신한다.


## 현재 코드 실측

- 원산지 표시 시행령 15쪽에서 좌우 표에 이어지는 행과 하단 괘선이 해당 쪽에 남았다. Native는 14쪽 99.83%, 15쪽 99.43%다.
- 중대재해 사례 8·9쪽은 Native에서 두 쪽 모두 100.00%다. Windows 제출표와 통합 후보의 환경 차이는 원 PR head를 같은 입력·출력·글꼴 조건에서 다시 산출해 대조했습니다.

## 관련 이슈의 추가 재현

#9909의 세 번째 원본에서 문단 36의 첫 행 표가 devel 15쪽 본문 하단을 넘어갔고, 통합 후보에서는 16쪽 본문 안으로 이월됐습니다. 21쪽은 유지했습니다. [표 소유와 본문 하단 비교](../assets/planet_arc_10013_20261207/issue9909-third-case-table-owner.json)

## 원 PR head와 통합 후보의 Visual Sweep

| 입력 | 경로 | 측정 쪽수 | 최저 | 원 PR 재현본 대비 하락 | 전체 TSV |
| --- | --- | ---: | --- | ---: | --- |
| origin-label | native | 16/16 | 98.41% (16쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/origin-label/native/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/origin-label/native/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/origin-label/native/comparison.json) |
| origin-label | wasm | 16/16 | 98.41% (16쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/comparison.json) |
| serious-accident | native | 15/15 | 98.65% (1쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/serious-accident/native/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/serious-accident/native/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/serious-accident/native/comparison.json) |
| serious-accident | wasm | 15/15 | 98.67% (1쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/comparison.json) |

### 같은 쪽의 직접 증적

- `origin-label` 15쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/origin-label/native/raw-015.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/origin-label/native/pdf-015.png) · [review](../assets/planet_arc_10013_20261207/claims/origin-label/native/review-015.png) · [overlay](../assets/planet_arc_10013_20261207/claims/origin-label/native/overlay-015.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/raw-015.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/pdf-015.png) · [review](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/review-015.png) · [overlay](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/overlay-015.png)
- `serious-accident` 9쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/serious-accident/native/raw-009.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/serious-accident/native/pdf-009.png) · [review](../assets/planet_arc_10013_20261207/claims/serious-accident/native/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/serious-accident/native/overlay-009.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/raw-009.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/pdf-009.png) · [review](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/overlay-009.png)

## 통합 후보의 로컬 검사

최소 글꼴 환경의 Rust 회귀와 Native Skia 검사 결과입니다. [검증 기록](../assets/planet_arc_10013_20261207/rust-validation.json)

## Merge 후 contributor PR comment 계획

- 원 head와 **승인** 판정을 본문의 체리픽·검증 기록과 함께 확인합니다. 통합 PR 링크, 실제 병합 SHA, 통과한 검사, 원 기여에 대한 감사를 남깁니다.
- 한컴 Print와 동일 쪽을 확인한 결과를 설명하고, 아래 review·overlay를 실제 병합 SHA로 고정한 Markdown 이미지로 게시합니다.

| 입력 | 경로 | 페이지 | raw 실루엣 | review · overlay |
| --- | --- | ---: | ---: | --- |
| origin-label | native | 14 | 99.83% | [review](../assets/planet_arc_10013_20261207/claims/origin-label/native/review-014.png) · [overlay](../assets/planet_arc_10013_20261207/claims/origin-label/native/overlay-014.png) |
| origin-label | native | 15 | 99.43% | [review](../assets/planet_arc_10013_20261207/claims/origin-label/native/review-015.png) · [overlay](../assets/planet_arc_10013_20261207/claims/origin-label/native/overlay-015.png) |
| origin-label | wasm | 14 | 99.83% | [review](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/review-014.png) · [overlay](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/overlay-014.png) |
| origin-label | wasm | 15 | 99.43% | [review](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/review-015.png) · [overlay](../assets/planet_arc_10013_20261207/claims/origin-label/wasm/overlay-015.png) |
| serious-accident | native | 8 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/serious-accident/native/review-008.png) · [overlay](../assets/planet_arc_10013_20261207/claims/serious-accident/native/overlay-008.png) |
| serious-accident | native | 9 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/serious-accident/native/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/serious-accident/native/overlay-009.png) |
| serious-accident | wasm | 8 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/review-008.png) · [overlay](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/overlay-008.png) |
| serious-accident | wasm | 9 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/review-009.png) · [overlay](../assets/planet_arc_10013_20261207/claims/serious-accident/wasm/overlay-009.png) |
