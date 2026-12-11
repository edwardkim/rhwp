# PR #10184 리뷰 — 미주 단 재생 자리 재사용과 수식 캐시 키 복제 제거

## 최종 판정

**승인** — 원 PR head `df5976c2c3ea`가 주장 범위(미주 단 재생 `ReplaySlots` 재사용, 수식 캐시 빌린 키 조회, KoPub 그림 조건 단락 평가 및 작업량 회귀 고정, `#10177` 부분 개선)의 구현, 로컬 집중 회귀 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `turbobit/rhwp`의 `task/endnote-remeasure-cost`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태, 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: df5976c2c3eacfea3ce5d5a059375763b5dc883e
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10184](https://github.com/edwardkim/rhwp/pull/10184) / `turbobit` / `devel` (`76c42f927d46`) |
| 원 head · branch | `df5976c2c3ea` (`turbobit:task/endnote-remeasure-cost`, `maintainerCanModify=true`) |
| 관련 이슈 | Refs [#10177](https://github.com/edwardkim/rhwp/issues/10177), Refs [#10093](https://github.com/edwardkim/rhwp/issues/10093) (부분 개선, 닫지 않음) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 9파일 (+316/-85), 4커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 31/31 `SUCCESS` |

## 변경과 검토 범위

- `src/renderer/typeset/notes/endnotes/replay_slots.rs`, `measure.rs`, `endnotes.rs`, `stored_ink_fit.inc.rs`: 미주 단 바닥 재생(`replay_endnote_column`)이 구역 전체 문단 수만큼 빈 문단을 매번 할당·구성하던 것을 구역 단위 `ReplaySlots` 재사용으로 바꾸고, 단에 놓이는 문단만 구성한 뒤 빈 문단·빈 구성으로 되돌린다. 구역 미주 조판 시작 시 `endnote_replay_slots.take()`로 초기화해 구역 스타일 정합을 보장하며, `stored_ink_fit.inc.rs`의 중복 `.cloned()`도 소유권 이동으로 제거했다.
- `src/renderer/equation/cache.rs`: `EquationKey<'a>`(빌린 문자열 참조 3개 + `Copy`인 `EquationFields`)로 해시 슬롯을 조회하고 보관된 `StoredKey`와 전체 필드를 비교한 뒤에만 캐시 히트로 반환해, 히트 시 문자열 복제를 0회로 줄였다.
- `src/renderer/composer/stored_cell_reflow.inc.rs`: `justified_kopub_picture` 판정에서 값싼 조건(`treat_as_char` 그림 존재 여부·양쪽 정렬)을 글꼴 이름 문자열 순회보다 먼저 검사한다.
- `src/diagnostics/perf_counters.rs`, `tests/cases/endnote_remeasure_work.rs`: 결정적 스레드 로컬 작업량 계수기와 재조판 전 페이지 SVG 동일성 회귀 2건을 추가했다.

## 조판 원칙 준수 검토

- **조판 결과 불변**: 배치 경로에 전달되는 문단·구성 슬라이스의 길이와 원소 값, 수식 캐시 동치 조건, 부울 조건식 값이 모두 이전과 동일하며 `endnote_remeasure_work::stored_equations_are_found_again_without_copying_their_keys`에서 전 페이지 SVG 동일성을 확인했다. 별도 시각 재측정은 비해당이다.
- **로컬·CI 검증**: `git merge-tree --write-tree upstream/devel HEAD`·`git diff --check` 통과, `rust-test-suite-manifest.mjs --check` 통과, 최소 글꼴 환경(`env -u RHWP_FONT_PATH`) 집중 회귀 `endnote_remeasure_work` **2/2 PASS**, 원 head `df5976c2c3ea`의 GitHub Full CI (`Build & Test`, `Canvas visual diff`, `CI Impact Policy` 등 31/31) 전체 `SUCCESS` (`local_validation.md` 4.3.0 재사용 조건 충족).

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10184`에 한국어 존댓말로 감사 인사, merge SHA, 집중 회귀(`endnote_remeasure_work` 2/2 통과) 및 `review-only fast-pass` 결과를 게시한다(`#10177`·`#10093`은 부분 개선 참조이므로 열린 상태를 유지한다).
