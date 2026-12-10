# PR #10160 리뷰 — 표 안의 표 나누기·붙이기 경로 API (`#9146` 후속)

## 최종 판정

**승인** — 원 PR head `02147549f924718126b4da8d68418af3bda781cc`가 주장 범위(중첩 표·글상자 안 표의 `splitTableByPath`·`mergeTableWithNextByPath` 엔진·WASM·Studio 연결 및 반복 저장 보존)의 구현, 회귀 검사, 로컬 검증 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `anthem82/rhwp`의 `task/9146-nested-table-split-merge-by-path`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태를 확인해 승인·병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 02147549f924718126b4da8d68418af3bda781cc
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10160](https://github.com/edwardkim/rhwp/pull/10160) / `anthem82` / `devel` (`73043fd02290`) |
| 원 head · branch | `02147549f924718126b4da8d68418af3bda781cc` (`anthem82:task/9146-nested-table-split-merge-by-path`, `maintainerCanModify=true`) |
| 관련 이슈 | Refs [#9146](https://github.com/edwardkim/rhwp/issues/9146) (후속 — 중첩 표 나누기·붙이기) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 12파일 (+1355/-239), 4커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 전체 `SUCCESS` |

## 변경과 검토 범위

- `src/document_core/commands/table_ops.rs`, `src/document_core/commands/table_path_ops.rs`: 평면 표 나누기·붙이기 규칙을 공통 도우미로 분리하고, 중첩 표·글상자 안 표의 경로 기반 `split_table_by_path`·`merge_table_with_next_by_path`를 구현했다.
- `src/wasm_api.rs`, `rhwp-studio/src/core/wasm-bridge.ts`, `rhwp-studio/src/core/mutation-method-registry.ts`, `rhwp-studio/src/command/commands/table.ts`: WASM API와 Studio `table:split`·`table:attach` 명령을 경로 API에 연결하고 mutation routing guard를 갱신했다.
- `tests/cases/issue_9146_nested_table_split_merge_by_path.rs`, `rhwp-studio/tests/issue-9146-nested-table-commands.test.ts`: 중첩 표·글상자 안 표의 나누기·붙이기, 한컴 2022 저장본 대조, 반복 저장 보존, 거부 경계를 검증한다.
- **조판 원칙 준수 검토**: **비해당** — 렌더러·조판·글꼴·시각 baseline 변경이 없는 편집 명령·경로 API 추가다.
- **시각 검증 필요 여부**: **비해당** — 위와 동일한 이유로 Visual Sweep 대상이 아니다.

## 검증 입력 커밋 확인

- `tests/fixtures/issue_9146/nested_split_merge.hwpx`, `hancom2022_split_nested.hwpx`, `hancom2022_merge_nested.hwpx` 모두 검토 commit에 포함.

## 로컬 및 GitHub 검증 결과

- `git merge-tree --write-tree upstream/devel HEAD` 통과 (`5274837c0d`), `git diff --check upstream/devel...HEAD` 통과.
- `node scripts/rust-test-suite-manifest.mjs --check --base-ref 73043fd02290` → 통과 (`2706 sources / 48/48 integration targets`).
- 로컬 집중 회귀 (`release-test`): `issue_9146_nested_table_split_merge_by_path::` → **8 passed; 0 failed** (`0.07s`, 반복 저장·한컴 2022 대조·글상자·깊은 중첩 포함).
- GitHub Full CI (`02147549f924`): `Build & Test` `SUCCESS` (Lint, Rust A~E, Frontend unit/package gates 포함), `CI Impact Policy` `SUCCESS`, 실패 0건 (`local_validation.md` 4.3.0 재사용 조건 충족).

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10160`에 한국어 존댓말로 감사 인사, merge SHA, 검증 요약(엔진 경로 API 8건 집중 회귀 및 반복 저장·Studio 연결 CI 통과)을 게시한다.
