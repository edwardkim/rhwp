# PR #10225 리뷰 — 시험지 어울림 표·영폭 공백(`U+200B`)·한양신명조 HFT 줄임표 조판 보존 (#7282)

## 최종 판정

**승인** — 변경이 주장 범위(`Refs #7282`), Rust 테스트 스위트 매니페스트 및 단위 티어 정책 검사, 집중 회귀 3개 모듈(`legacy_hanyang_ellipsis_advance` 3/3, `verified_hancom_paragraph_frames` 7/7, `zero_width_space_metrics` 2/2 = 총 12/12 통과), `exam_kor` HWP·HWPX 20쪽 전쪽 Native·fresh WASM 80개 측정값 전수 98% 이상 시각 증적 및 원 PR Full CI(39/39 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/visual_fixture_evidence.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 4b21b17c4eea29557fb8514d7f22b5605fb0f26e
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10225](https://github.com/edwardkim/rhwp/pull/10225) / `seo-rii` / `devel` (`d131c6af67d8`) |
| 원 head · 코드 head | `4b21b17c4eea29557fb8514d7f22b5605fb0f26e` (코드: `8fc9d1b2fa4`, 마지막 커밋은 시각 검증 자산) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 39/39 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/inline_flow.rs`, `src/renderer/inline_flow/stored_square_rows.rs`, `src/renderer/typeset/controls/{paragraph_flow.rs,square_host_frame.rs}`:
  - 미편집 문서의 단일 시작 슬롯 전폭 어울림 표(`StoredSquareRows::Opening`, 절대 폭·높이 일치 및 `opening_source_is_intact` 저장 줄 불변식 확인) 호스트 문단이 원본 저장 줄 위치·줄 나눔과 본문 시작 원점(`opening_band_carries_source_origin`)을 보존하도록 확장했다. 저장 줄 증인이 깨진 반례는 기존 현재 프레임 재조판으로 폴백한다.
- `src/renderer/layout/text_measurement.rs`: `U+200B`(`zeroWidthSpace`)를 기호 폭 대체·자간 적용 전에 전진폭 `0.0`으로 확정해 옛한글 음절 뒤 `U+200B`가 인용 출처 원점을 밀어내지 않게 하면서 저장 문자·줄 소속을 유지한다.
- `src/renderer/font_metrics_overlays.rs`: 한양신명조 HFT 정체 슬롯의 줄임표(`…`, `U+2026`)에 한컴 2020 Print Type3(`HFT821`) 실측 전진폭 `1.0`em을 선언해 표시용 대체 글꼴이 공급되어도 원본 1em 폭을 유지한다(맑은 고딕 TrueType 줄임표는 자체 좁은 전진폭 유지).

## 조판 원칙 준수 및 시각 검증

- **시각 증적 직접 확인**:
  - `samples/exam_kor.hwp` · `samples/hwpx/exam_kor.hwpx` (각 20/20쪽 × Native·fresh WASM = 80개 측정값 전수 **98% 이상**, 90% 미만 0쪽):
    - HWP 17쪽: Native `64.87% → 98.13%`, fresh WASM `66.66% → 99.03%` (`exam-hwp-p017-native-review.png`에서 종이 기준 전폭 어울림 표와 본문 지문·옛한글 인용 출처 위치 일치 확인).
    - HWP 8쪽: Native `97.99% → 99.77%`, fresh WASM `99.85%` (`exam-hwp-p008-native-review.png`에서 줄임표 뒤 쉼표·본문 정렬 일치 확인).
    - HWPX 17쪽 `64.88% → 98.07%` / `66.63% → 98.97%`, 8쪽 `97.98% → 99.75%` / `99.84%`.
  - 원 PR 제출 행정업무운영 편람 383쪽 및 공통 보호 대조 통과 확인.
- **로컬 재검증** (`4b21b17c4eea`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`883b1c7dfe47`), `rust-test-suite-manifest.mjs --check`, `rust-unit-test-tiers.mjs --check` 통과.
  - `legacy_hanyang_ellipsis_advance`(3/3), `verified_hancom_paragraph_frames`(7/7), `zero_width_space_metrics`(2/2) **총 12 / 12 통과**.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후, 작업지시자 확인을 거친 감사 코멘트를 `#10225`에 게시한다(`Refs #7282` 유지).
