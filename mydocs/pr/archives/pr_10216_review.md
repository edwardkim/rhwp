# PR #10216 리뷰 — TAC 형제 뒤 자리차지 표·저장 줄 공유 TAC 표·가운데 정렬 그림 줄 보정 (#10204)

## 최종 판정

**승인** — 변경이 주장 범위(`Closes #10204`), Rust 테스트 스위트 매니페스트 검사, 집중 회귀(`issue_10204_tac_sibling_float_and_stored_line_alignment` 4/4 통과), 신규 sample 보안 검사(`security_corpus_regression` 6/6 통과), 91쪽 전쪽 시각 증적(Native 최저 `99.10%` / fresh WASM 최저 `99.08%`) 및 원 PR Full CI(39/39 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/visual_fixture_evidence.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 8337bb809a416ccdb66f53d277eb49746b4b3b83
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10216](https://github.com/edwardkim/rhwp/pull/10216) / `planet6897` / `devel` (`ec06d8429c29`) |
| 원 head · 커밋 수 | `8337bb809a416ccdb66f53d277eb49746b4b3b83` |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 39/39 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/typeset/controls/empty_float.rs`: `blocked_by_sibling`에서 `previous.common.treat_as_char`인 형제 표는 앵커 줄 내부 인라인 내용이므로 block 자리차지 장애물에서 제외해 문단 기준 자리차지 표가 TAC 줄 끝으로 밀리지 않게 했다(72쪽 `78.15% → 100.00%`).
- `src/renderer/height_measurer.rs`: 실제 작성된 저장 `LineSeg`(합성 bit 31 및 dirty 상태 제외)의 텍스트 범위에 가시 글자가 같은 줄로 함께 담긴 `treat_as_char` 표(`stored_line_shares_visible_text`)는 합성 줄 폭 90% 휴리스틱보다 우선해 인라인으로 판정한다(41·54쪽 `92.08/90.79% → 100.00%`).
- `src/renderer/layout/paragraph_layout.rs`: `center_alignment_excludes_trailing_space`에서 인라인 개체가 포함된 저장 줄(`last_inline_object_pos.is_some()`)의 후행 공백을 가운데 정렬 폭에서 제외하고(90쪽 `99.99%`), `treat_as_char` 그림만 실린 가운데 정렬 저장 줄(`stored_picture_center`)의 글자 기준선도 도형·수식과 동일하게 개체 중앙(`center + max_fs * 0.35`)에 맞춘다(86쪽 `99.10%` raw / `99.99%` tolerant).
- `tests/cases/issue_10204_tac_sibling_float_and_stored_line_alignment.rs`, `tests/fixtures/text_overlap_baseline.tsv`: 네 조판 규칙 각각의 관계형 회귀 4건과 신규 표본(`samples/issue10204/special_education_statistics_guide_2026.hwpx` 29쪽 한컴 Print 동일 줄간격 15건) 원장 항목을 추가했다.

## 조판 원칙 준수 및 시각 검증

- **사양·저장 줄 불변식 기반 공통 수정**: 네 수정 모두 특정 문서 수치나 clamp 없이 `treat_as_char` 흐름 참여 계약과 저장 `LineSeg` 소속·정렬점 불변식을 공통 경로에 반영했다.
- **시각 증적 직접 확인**:
  - `samples/issue10204/special_education_statistics_guide_2026.hwpx` ↔ `pdf/issue10204/special_education_statistics_guide_2026-hancom2020.pdf` (91/91쪽): Native 최저 **99.10%**(86쪽), fresh WASM 최저 **99.08%**(86쪽) — 91쪽 전쪽 99% 이상(90% 미만 0쪽). `review_p072.png`(`100.00%`), `review_p086.png`(`99.10%`, `[보기]` 버튼 그림과 글줄 수직 중앙 정렬 일치) 직접 판독 완료.
  - 원 PR 제출 행정업무운영 편람 383쪽 및 기여자 공통 보호 8/8 통과 확인.
- **로컬 재검증** (`8337bb809a41`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`2afac7020422`), `rust-test-suite-manifest.mjs --check` 통과.
  - `issue_10204_tac_sibling_float_and_stored_line_alignment` **4/4 통과**, `security_corpus_regression` **6/6 통과**.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 `#10216`에 한국어 존댓말로 병합 완료 코멘트(merge SHA 포함)를 게시하고 연결 이슈 `#10204`에 증적 요약 게시 및 종료를 확인한다.
