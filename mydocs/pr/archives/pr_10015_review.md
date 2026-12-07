# PR #10015 리뷰 — 본문에 들어가지 않는 큰 자리차지 그림의 페이지 이월

## 최종 판정

**승인.** 로컬 통합 후보 `b5285f2331bd`에서 원 PR의 변경을 검증했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10015](https://github.com/edwardkim/rhwp/pull/10015) · `planet6897` · devel |
| 원 head | `f8463535eb83687b615639953099c274dc2698ce` |
| 기준 devel | `13aec302fce22bc112653673261fb83279268e7d` |
| 통합 코드 후보 | `f799fe906a1030ab9f3129514aeae0cc92e4d707` |
| 관련 이슈 | [#9987](https://github.com/edwardkim/rhwp/issues/9987) |

## 변경과 검토 범위

- 앞 줄 뒤로 되감긴 저장 좌표와 남은 공간을 함께 평가한다. 한 줄 그림이 3쪽 본문 끝에 들어가지 않으면 4쪽 첫 내용으로 이동한다.
- 그림 바로 앞 문단은 3쪽에 남고 큰 그림은 4쪽에 한 번만 그려진다. 4쪽 한컴 인쇄본과 그림 시작 및 끝을 비교한다.
- 본문 넘침 원장 기존 한계와 새 그림 잉크 끝 관측을 구분한다.

## 체리픽과 보정

| 원 커밋 | 통합 커밋 |
| --- | --- |
| `033ca34806e667907ba27ec4dc90587c5be14310` | `94cbd231defa263cd665bc1e463675d254fb7172` |
| `a0a5ed139b2c05e81951ab7c445ee34965f9dc91` | `956d6f122b3f727df608e8c245907c69350c8712` |
| `6aaaebcaa64c0cae94372faa6a769677439cf78b` | `cf8d2e001d3416aef0ad245b2afe4f2bd49d0bf8` |
| `f8463535eb83687b615639953099c274dc2698ce` | `356676a80bcb94aab7795100f22ef5ead3205653` |

두 PR이 같은 파일 끝에 추가한 본문 넘침 항목을 함께 유지했다. #10015의 후속 이동과 기존 #8651 행도 보존했다. TSV 줄바꿈만 정리한 커밋은 `c080f49ede`다.

## 최신 devel 재현

최신 devel은 3쪽, 한컴 인쇄본은 4쪽이다. 기준 3쪽에는 본문 하단 뒤로 큰 그림의 시작이 남는다.

## 검증 입력과 결과

- 원본 `samples/issue9987_linked_info_guide_press.hwp` · SHA-256 `7d07a585156033178276af3696b6d648bd72ea65bf22fcaf148d2fc60a91afd3`
- 독립 기준 `pdf/issue9987/linked_info_guide_press-2024.pdf` · SHA-256 `999d87bc246247936c2f1fe12aac26fbe64c3a9c904160a26195865f0fe695d8`
- 데스크톱 Hwp 2024 13.0.0.4225 · Hancom PDF 1.3.0.550 Print · 4쪽
- 주장 확인 쪽 3,4 · Native/fresh WASM Print 96 DPI

최종 증적과 검증 결과를 이 절에 갱신한다.


## 현재 코드 실측

- 같은 HWP에서 devel은 3쪽이고 후보와 독립 Print는 4쪽이다. 목차 그림은 4쪽에 한 번 그려지고 3쪽에는 앞 문단이 남는다. 후보 Native 3·4쪽은 각각 99.95%, 99.96%다.
- #9986·#10015 원장 충돌을 해결할 때 두 PR의 새 항목과 기존 #8651 항목을 유지했다. 점수 TSV의 CRLF만 LF로 정리했다.

## 원 PR head와 통합 후보의 Visual Sweep

| 입력 | 경로 | 측정 쪽수 | 최저 | 원 PR 재현본 대비 하락 | 전체 TSV |
| --- | --- | ---: | --- | ---: | --- |
| linked-info-press | native | 4/4 | 99.95% (3쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/comparison.json) |
| linked-info-press | wasm | 4/4 | 99.95% (3쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/comparison.json) |

목차 그림의 전쪽 판정은 Native와 fresh WASM에서 원 PR 제출표를 그대로 대조했습니다.

### 같은 쪽의 직접 증적

- `linked-info-press` 3쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/raw-003.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/pdf-003.png) · [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/review-003.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/overlay-003.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/raw-003.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/pdf-003.png) · [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/review-003.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/overlay-003.png)
- `linked-info-press` 4쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/raw-004.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/pdf-004.png) · [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/review-004.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/overlay-004.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/raw-004.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/pdf-004.png) · [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/review-004.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/overlay-004.png)

## 통합 후보의 로컬 검사

최소 글꼴 환경의 Rust 회귀와 Native Skia 검사 결과입니다. [검증 기록](../assets/planet_arc_10013_20261207/rust-validation.json)

## Merge 후 contributor PR comment 계획

- 원 head와 **승인** 판정을 본문의 체리픽·검증 기록과 함께 확인합니다. 통합 PR 링크, 실제 병합 SHA, 통과한 검사, 원 기여에 대한 감사를 남깁니다.
- 한컴 Print와 동일 쪽을 확인한 결과를 설명하고, 아래 review·overlay를 실제 병합 SHA로 고정한 Markdown 이미지로 게시합니다.

| 입력 | 경로 | 페이지 | raw 실루엣 | review · overlay |
| --- | --- | ---: | ---: | --- |
| linked-info-press | native | 3 | 99.95% | [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/review-003.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/overlay-003.png) |
| linked-info-press | native | 4 | 99.96% | [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/review-004.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/native/overlay-004.png) |
| linked-info-press | wasm | 3 | 99.95% | [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/review-003.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/overlay-003.png) |
| linked-info-press | wasm | 4 | 99.96% | [review](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/review-004.png) · [overlay](../assets/planet_arc_10013_20261207/claims/linked-info-press/wasm/overlay-004.png) |
