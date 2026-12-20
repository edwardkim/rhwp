# PR #10169 리뷰 — 오른쪽 정렬 어울림 OLE 차트 옆 저장 차선 유도 (`#10166`)

## 최종 판정

**승인** — 원 PR head `8c1f81dc7229`가 주장 범위(어울림 개체 좌측 차선을 단 해석기 4HU 폭·가로/세로 `LayoutFrame::carve`로 유도하고 TAC 표 host에도 적용)의 구현, 회귀 검사, 로컬 검증 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `planet6897/rhwp`의 `task/10166-square-ole-lane-alignment`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태, 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 8c1f81dc7229
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10169](https://github.com/edwardkim/rhwp/pull/10169) / `planet6897` / `devel` (`ce624eefab4f`) |
| 원 head · branch | `8c1f81dc7229` (`planet6897:task/10166-square-ole-lane-alignment`, `maintainerCanModify=true`) |
| 관련 이슈 | Closes [#10166](https://github.com/edwardkim/rhwp/issues/10166) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 15파일 (+510/-27), 4커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 전체 `SUCCESS` |

## 변경과 검토 범위

- `src/renderer/layout_frame.rs`: `solver_column_width_hwp`를 추출해 `ParagraphBox`와 개체 기하 기반 차선 유도가 같은 4HU 단 해석기 폭을 공유하게 했다.
- `src/renderer/typeset.rs`, `src/renderer/typeset/controls.rs`: `square_float_left_lane_width`가 가로 정렬(`aligned_horizontal_origin`)과 문단 기준 세로 겹침 띠(`VertRelTo::Para`)를 `LayoutFrame::carve`로 깎아 좌측 단일 차선을 구하며, 글자처럼 취급한 표(`only_inline_tables`)만 있는 host에도 차선 유도를 적용한다.
- `tests/cases/issue_10166_square_ole_right_lane.rs`: 2쪽 축소본에서 차트 왼쪽 차선 유지 및 문단 순서 보존을 관계형으로 검증한다.

## 조판 원칙 준수 검토

- **공통 로직·일반성**: `solver_column_width_hwp`와 `LayoutFrame::carve` 공통 경로 사용, 샘플 전용 조건·클램프 없음. (충족)
- **시각 증적**: 2쪽 축소본 `square_ole_right_lane` Native **99.19%** / fresh WASM **99.24%** (기준 72.67%에서 개선, `<90=0`, `<98=0`), 82쪽 원본 6쪽 34.12% 대폭 개선. (충족)
- **로컬·CI 검증**: `git merge-tree --write-tree upstream/devel HEAD` (`a72dd10afc`)·`git diff --check` 통과, `rust-test-suite-manifest.mjs --check` 통과, 집중 회귀 `issue_10166_square_ole_right_lane::` **2/2 PASS** (`0.02s`), GitHub Full CI (`Build & Test`, `Canvas visual diff`, `CI Impact Policy`) 전체 `SUCCESS` (`local_validation.md` 4.3.0 재사용 조건 충족). (충족)

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10169`와 `#10166`에 한국어 존댓말로 감사 인사, merge SHA, 검증 요약(2쪽 축소본 99.19/99.24%, 집중 회귀 2/2 통과)을 게시한다.
