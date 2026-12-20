# PR #10167 리뷰 — HWPX 표 선언 행 수(`rowCnt`) 경계 보정

## 최종 판정

**승인** — 원 PR head `d3a83b4a24d631821b32a3298b4a9bcfad5d61b5`가 주장 범위(HWPX 표 선언 `rowCnt`가 실제 행 수보다 클 때 실제 행 수로 읽음)의 구현, 회귀 검사, 로컬 검증 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `turbobit/rhwp`의 `task/10093-rowcnt-bounds`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`, `Proptest`, `adapter inter-diff`, `CodeQL`)와 `MERGEABLE/CLEAN` 상태, 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: d3a83b4a24d631821b32a3298b4a9bcfad5d61b5
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10167](https://github.com/edwardkim/rhwp/pull/10167) / `turbobit` / `devel` (`3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed`) |
| 원 head · branch | `d3a83b4a24d631821b32a3298b4a9bcfad5d61b5` (`turbobit:task/10093-rowcnt-bounds`, `maintainerCanModify=true`) |
| 관련 이슈 | [#10093](https://github.com/edwardkim/rhwp/issues/10093) (부분 해결 — 선언 행 수 경계) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-10) |
| 규모 · 작성 시점 상태 | 3파일 (+93/-0), 1커밋, Non-Draft, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/parser/hwpx/section.rs`: `parse_table`에서 `row_sizes` 생성·`rebuild_grid` 호출 직전에 `clamp_declared_row_count(&mut table, physical_rows)`를 추가했다.
  - 셀이 비어 있으면(`table.cells.is_empty()`) 선언값을 건드리지 않고 반환한다.
  - 셀이 있으면 `cell.row + cell.row_span.max(1)`의 최댓값(`u32` 연산으로 오버플로 방지)과 `<hp:tr>` 개수(`physical_rows`) 중 큰 값 `actual_rows`를 구하고, `u32::from(table.row_count) > actual_rows`일 때만 `table.row_count = actual_rows as u16`으로 줄인다(`table.row_count`가 `u16`이므로 `actual_rows < 65536`이 보장된다).
- `tests/cases/issue_10093_hwpx_declared_row_count.rs`: 공개 샘플 `samples/issue1853_caption_precedes_body_split.hwpx`의 중첩 포함 35개 표 `rowCnt`만 `60000`으로 바꾼 `samples/issue10093/rowcnt_declared_60000.hwpx`를 열어, 35개 표의 행 수와 전체 쪽 수가 원본과 동일함을 관계형으로 검증한다.
- **조판 원칙 준수 검토**: **비해당** — 렌더러·조판·글꼴·배치 로직이나 렌더링 baseline/golden 변경이 없는 순수 HWPX 파서 경계값 보정이다. 정상 문서에서는 `table.row_count <= actual_rows`이므로 동작 변화가 없으며, 과대 선언(`rowCnt="60000"`)만 실제 행 수로 정규화해 원본과 동일한 표·쪽을 생성한다.
- **시각 검증 필요 여부**: **비해당** — 위와 동일한 이유로 별도 Visual Sweep 대상이 아니다.

## 검증 입력 커밋 확인

| 파일 | 역할 | 검토 commit 포함 | SHA-256 |
| --- | --- | --- | --- |
| `samples/issue10093/rowcnt_declared_60000.hwpx` | 재현 변형 입력 (원본 `samples/issue1853_caption_precedes_body_split.hwpx`의 35개 표 `rowCnt="60000"` 변형) | 포함 (`d3a83b4a24`) | `0b913f6e3f20d8c90e2ce1319a4572cc517fc7ddb832dedcc47aae2d44145b60` |

## 로컬 및 GitHub 검증 결과

- **merge simulation & 공백 검사** (`upstream/devel` `3e53eba9f0` vs `d3a83b4a24`):
  - `git merge-tree --write-tree upstream/devel HEAD` → 종료 코드 0 (`5105328edb94711a195c1aa3047173adb16b3ecd`)
  - `git diff --check upstream/devel...HEAD` → 오류 없음
- **suite manifest 정책 검사**:
  - `node scripts/rust-test-suite-manifest.mjs --prepare` 및 `--check --base-ref 3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed` → 통과 (`2707 sources / 11134 static test attrs / 48/48 integration targets`)
- **로컬 집중 회귀** (`release-test`, 공용 `target/pr-review`):
  - `cargo test --locked --profile release-test --target-dir /Users/melee/Documents/projects/forks/rhwp/target/pr-review --test regression_suite_020 issue_10093_hwpx_declared_row_count` → `1 passed; 0 failed` (`0.08s`)
- **GitHub Full CI 재사용** (`local_validation.md` 4.3.0 조건 충족 — 코드·테스트·샘플 보정 없음, clean merge):
  - 원 head `d3a83b4a24d631821b32a3298b4a9bcfad5d61b5`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48540983408/job/149158094390) (Lint, Archive A~E 전부 `SUCCESS`), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/48548312153) (`SUCCESS`), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/48540983407/job/149132980373) (`SUCCESS`), [adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/48540983422/job/149132947347) (`SUCCESS`), [CodeQL](https://github.com/edwardkim/rhwp/runs/149146196524) (`NEUTRAL`, Rust 분석 `SUCCESS`) 모두 통과 확인.
  - 따라서 동일 code head의 전체 `release-test` 로컬 재실행은 생략했다.

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10167`에 한국어 존댓말로 감사 인사, merge SHA, 검증 요약(35개 표 선언 `rowCnt=60000` 변형의 실제 행 수 정규화 및 쪽수 일치 확인)을 게시하고, `#10093`의 후속 건(`#10168`) 진행 상황을 안내한다.
