# PR #10208 리뷰 — 본문 텍스트 되돌리기 시 편집한 구역만 재조판

## 최종 판정

**승인** — 변경이 주장 범위(`Refs #8701`, `Refs #536`), Rust 테스트 스위트 매니페스트 검사, 집중 회귀(`issue_536_native_editor`·`issue_536_native_ime_edit` 56/56 통과) 및 원 PR Full CI(37/37 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 9b2e878679dda03284556f177cfb4fb1bae37e2f
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10208](https://github.com/edwardkim/rhwp/pull/10208) / `seo-rii` / `devel` (`407c10cf24e1`) |
| 원 head · 커밋 수 | `9b2e878679dda03284556f177cfb4fb1bae37e2f` (1커밋) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 37/37 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/native_host/editor.rs`, `src/native_host/ime_edit.rs`: `HistoryEntry::text_section: Option<usize>`를 추가하고, 표 셀 경로가 비어 있고 시작·끝 구역이 동일한 본문 텍스트 치환(`replace_selection`)과 접힌 IME 조합 확정(`composition.replacement_range`)에만 해당 구역 인덱스를 기록한다(그 외 구조 변경·`ime_edit.rs` 복합 경로는 `None`으로 전체 복원 유지).
- `src/document_core/commands/document.rs`: `DocumentCore::restore_snapshot_sections_native`를 추가했다. `batch_mode`, 내장 글꼴(`is_embedded` 또는 `subst_font.is_embedded`), 구역 수 불일치, 파생 벡터 길이 불일치 시에는 기존 `restore_snapshot_native`로 폴백하고, 조건을 만족하면 지정 구역만 `recompose_section` 및 `measured_tables`·`para_column_map` 초기화를 수행한 뒤 `dirty_sections[first..]`를 표시해 후속 구역의 쪽 번호·상속 머리말/꼬리말 쪽 나눔과 캐시 무효화(`invalidate_page_tree_cache`, `overflow_links_cache`)를 일관되게 갱신한다.
- `tests/cases/issue_536_native_editor.rs`: 3개 이상 구역을 가진 `samples/exam_kor.hwp`의 가운데 구역(구역 1)에서 일반 입력 2회와 한글 조합 1회 뒤 3회 `undo` 시 전 페이지 SVG가 원본과 완전히 일치하고 3회 `redo` 시 편집 텍스트가 복원되는 회귀를 추가했다.

## 검증 요약

- **로컬 재검증** (`9b2e878679dd`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`5ed126f6f0b6`), `node scripts/rust-test-suite-manifest.mjs --check` 통과.
  - `cargo nextest run --locked --cargo-profile release-test --test regression_suite_012 --test regression_suite_016 -E 'test(issue_536_native_editor) | test(issue_536_native_ime_edit)'`: **56 / 56 통과** (`issue_536_native_editor_text_undo_restores_every_page_of_a_multi_section_document` 포함).
- **조판·저장 결과 영향**: 비해당 — 파서·직렬화기 및 조판 규칙 자체를 변경하지 않고 되돌리기 시 미편집 앞 구역의 동일 파생 상태를 재사용하며 전 페이지 SVG 동일성을 회귀로 검증함.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 `#10208`에 한국어 존댓말로 병합 완료 코멘트(merge SHA 포함)를 게시한다(`#8701`·`#536`은 `Refs` 참조이므로 유지).
