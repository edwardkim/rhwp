# PR #10172 리뷰 — 농식품부 반려동물사료 산업화센터 계획서 쪽 번호·표 하단 보존

## 최종 판정

**승인** — 원 PR head `93a938afb0f2`가 주장 범위(묶음 글상자 안 쪽 감추기의 도형 쪽 적용 및 1×1 인라인 안내 표 마지막 저장 줄 아래 여백 보존)의 구현, 회귀 검사, 로컬 검증 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `seo-rii/rhwp`의 `fix/mafra-pet-feed-document-rendering`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태, 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 93a938afb0f2
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10172](https://github.com/edwardkim/rhwp/pull/10172) / `seo-rii` / `devel` (`ce624eefab4f`) |
| 원 head · branch | `93a938afb0f2` (`seo-rii:fix/mafra-pet-feed-document-rendering`, `maintainerCanModify=true`) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 73파일 (+1448/-61), 6커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 전체 `SUCCESS` |

## 변경과 검토 범위

- `src/renderer/page_number.rs`, `src/document_core/commands/formatting.rs`: `PageControlEvents`와 `page_hide_sources`가 `Control::Shape`(묶음 글상자 포함) 내부의 `PageHide`를 `visit_hides` 공통 경로로 수집해 도형이 놓인 쪽에 적용한다.
- `src/renderer/float_placement.rs`: `stored_plain_closed_cell_ink_height`에서 `treat_as_char` 1×1 `PageBreak::None` 표의 `ink_end + padding == table.common.height` 계약을 보존해 23쪽 한 칸 표의 하단 여백을 유지한다.
- `tests/cases/page_hide_on_page.rs` 및 코퍼스 원장 4종(`oracle_page_count`, `body_overflow`, `text_overlap`, `ir_field_sweep`) 등록.

## 조판 원칙 준수 검토

- **공통 로직·일반성**: `visit_hides` 및 `stored_plain_closed_cell_ink_height` 공통 경로 수정, 샘플 전용 조건 없음. (충족)
- **시각 증적**: 원본 36/36쪽 Native 최저 **96.56%** (`<90=0`) / fresh WASM 최저 **93.60%** (`<90=0`), 23쪽 `97.73/97.50%` → **99.94/99.85%**, 편람 383쪽 **99.97%**, 기여자 공통 보호 8/8 **100.00%**, lossless roundtrip `diff=0, r2=0`. (충족)
- **로컬·CI 검증**: `git merge-tree --write-tree upstream/devel HEAD`·`git diff --check` 통과, `rust-test-suite-manifest.mjs --check` 통과, 집중 회귀 `page_hide_on_page::` **7/7 PASS** (`0.33s`), GitHub Full CI (`Build & Test`, `Canvas visual diff`, `CI Impact Policy`) 전체 `SUCCESS` (`local_validation.md` 4.3.0 재사용 조건 충족). (충족)

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10172`에 한국어 존댓말로 감사 인사, merge SHA, 검증 요약(36쪽 쪽 번호·23쪽 표 하단 99.94/99.85%, 집중 회귀 7/7 통과)을 게시한다.
