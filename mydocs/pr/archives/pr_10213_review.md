# PR #10213 리뷰 — HWP5 마지막 출처 문단의 저장 줄 범위 보존

## 최종 판정

**승인** — 변경이 주장 범위(`Closes #10212`), Rust 테스트 스위트 매니페스트 및 단위 티어 정책 검사, 집중 회귀(`kli_stored_page_tail` 1/1 통과 및 `typeset` 단위 반례 3종), 시각 증적(Native `99.95%` / fresh WASM `99.89%`) 및 원 PR Full CI(40/40 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/visual_fixture_evidence.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 850954302af9952a7091b238284e198a3b6a08b9
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10213](https://github.com/edwardkim/rhwp/pull/10213) / `seo-rii` / `devel` (`ec06d8429c29`) |
| 원 head · 커밋 수 | `850954302af9952a7091b238284e198a3b6a08b9` |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 40/40 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/typeset/paragraph/format.rs`: 본문 줄 상자를 점유하지 않는 페이지 표시 제어(`Control::Header`, `Control::Footer`, `Control::PageHide`)만 포함된 미편집 HWP5 다중 줄 문단(`native_hwp5_layout()`, `!session_edited()`, `!stored_text_partition_is_dirty()`, `!cell_format_vpos_dirty`, `line_segs.len() > 1`)에서 작성된 저장 `LineSeg` 세로 범위를 `vpos_metric`(`height_for_fit`)에 그대로 보존하도록 `controls_preserve_body_span`을 도입했다. 편집된 문단·셀 서식 변경 문단·본문 각주 포함 문단은 기존 재측정 경로를 유지한다.
- `src/renderer/typeset.rs`, `tests/cases/kli_stored_page_tail.rs`: 단위 테스트(`assert_page_display_controls_preserve_saved_multiline_fit`)로 정상 보존 및 3종 반례(편집·셀 서식·각주) 분리를 검사하고, 한국노동연구원 「2022년 전국노동조합 조직현황 분석」 발췌본(`tests/fixtures/kli-tail-pagination/extracted.hwp`)에서 36×8 마지막 표와 5줄 출처 문단(`OECD(공통) http://www.oecd.org/`)이 한컴 2020 Print와 동일하게 1쪽에 함께 유지되는지 검증한다.

## 조판 원칙 준수 및 시각 검증

- **일반성과 반례 분리**: 문서 전용 조건이나 임의 수치 보정 없이 본문 높이를 차지하지 않는 제어 부호의 계약과 저장 `LineSeg` 유효성 불변식만으로 분기하며, 편집·각주 반례를 단위 회귀로 분리 검증했다.
- **시각 증적 직접 확인**:
  - `tests/fixtures/kli-tail-pagination/extracted.hwp` ↔ `pdf/kli-tail-pagination/extracted-2020.pdf` (1/1쪽): Native Skia **99.95%**, fresh WASM **99.89%** (`native-review.png`에서 36행 표와 하단 5개 출처 줄이 한컴 Print와 일치함을 직접 확인).
  - 원 PR 제출 행정업무운영 편람 383쪽 및 기여자 공통 보호 8/8 통과 확인.
- **로컬 재검증** (`850954302af9`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`64695787e698`), `rust-test-suite-manifest.mjs --check`, `rust-unit-test-tiers.mjs --check` 통과.
  - `kli_stored_page_tail::saved_source_paragraph_stays_after_the_last_table_on_the_same_page` **1/1 통과**.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 `#10213`에 한국어 존댓말로 병합 완료 코멘트(merge SHA 포함)를 게시하고 연결 이슈 `#10212`의 종료 상태를 확인한다.
