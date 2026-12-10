# PR #10168 리뷰 — 스펙 범위 밖 `charPr height` 조판 0 처리 및 해당 줄 미출력

## 최종 판정

**승인** — 원 PR head `47572830df120145b9ecbbd5f07e1355d7d611b3`가 주장 범위(`#10093` 스펙 범위 밖 글자 크기 조판 0 처리 및 해당 줄 미출력, 은닉 텍스트 허용목록 근거 등록)의 구현, 회귀 검사, 로컬 검증 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `turbobit/rhwp`의 `task/10093-charpr-size-bounds`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태를 확인해 승인·병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 47572830df120145b9ecbbd5f07e1355d7d611b3
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10168](https://github.com/edwardkim/rhwp/pull/10168) / `turbobit` / `devel` (`d0aae206e52c3be87c3d1621cf379a5ee59cf5e9`) |
| 원 head · branch | `47572830df120145b9ecbbd5f07e1355d7d611b3` (`turbobit:task/10093-charpr-size-bounds`, `maintainerCanModify=true`) |
| 관련 이슈 | Refs [#10093](https://github.com/edwardkim/rhwp/issues/10093) (`charPr height` 범위 해결; `rowCnt`는 `#10167`로 병합 완료) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 28파일, 5커밋, Non-Draft, `MERGEABLE`, GitHub Full CI 전체 `SUCCESS` |

## 변경과 검토 범위

- `src/model/style.rs`: `CharShape::MAX_BASE_SIZE = 409_600` (4096pt) 및 `CharShape::layout_base_size()` 추가. 범위 밖 값은 조판·그리기·은닉 판정에서 0으로 보고, 편집·저장·보고는 원본 `base_size`를 보존한다.
- `src/renderer/out_of_range_char_size.rs`, `src/renderer/layout.rs`, `src/renderer/style_resolver*.rs`: 해소 스타일에 `size_out_of_range` 표시를 두고, 범위 밖 스타일이 존재하는 문서에서만 `TextLine`의 `TextRun`을 제거해 한/글 2020 Print와 동일하게 줄 위치·쪽 수를 유지하며 해당 줄을 그리지 않는다. 정상 문서에서는 fast-path로 트리를 순회하지 않는다.
- `tests/cases/issue_10093_out_of_range_char_size.rs`, `tests/security_corpus_regression.rs`: `charpr_height_out_of_range.hwpx`의 29쪽·줄 숨김·`base_size` 보존 회귀와 은닉 텍스트 허용목록 근거(한컴 2020 Print에서 146개 문구 중 143개 미출력 확인) 추가.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 원 head `47572830df12`에서 GitHub Full CI(`Build & Test`, `CI Impact Policy`) 전체 `SUCCESS`, 로컬 집중 회귀 `issue_10093_out_of_range_char_size` 1/1 PASS, `security_corpus_regression` 6/6 PASS | 충족 |
| 기존 이슈·해결 PR 선행 분석 | `#10093`의 세 결함 중 `rowCnt`(#10167)와 분리된 `charPr height` 경계값 결함 확인 | 충족 |
| 구현 근거와 일반성 | HWP/HWPX 스펙 상한(0~4096pt)과 한/글 2020 Print 탐침 근거로 공통 `layout_base_size`·`out_of_range_char_size` 구현, 정상 문서 2,209개 무변화 | 충족 |
| 측정·배치 일관성 | `style_resolver`·`document_core`·`hidden_text`·`layout` 모두 `layout_base_size()` 공통 소비 | 충족 |
| 최종 출력 소비 계약 | `charpr_height_out_of_range.hwpx` 29쪽 Native/fresh WASM TSV 및 p8·p12·p16 review/overlay 확인 | 충족 |
| 분할·이어받기 계약 | 표 분할·이어받기 변경 없음 | 비해당 |
| 줄 소속과 점유 높이 | 저장 줄 상자·쪽 수 보존, 범위 밖 글자가 포함된 줄의 `TextRun`만 제거 | 충족 |
| 사례와 증거의 독립성 | `pdf/issue10093/charpr_height_out_of_range-2020.pdf` (한컴 2020 Print 29쪽) 대조 | 충족 |
| 기준값 변경 | `security_corpus_regression.rs` `KNOWN_GENUINE_HIDDEN_TEXT`에 재현물 1건 근거와 함께 추가 | 충족 |
| 회귀 추가·변경의 선행 조건 | 29쪽 중 28쪽 Native/WASM 98% 이상; p8(85.77/84.71%)은 원본 `hwpx_sample2.hwpx`(86.13%)의 기존 표 줄 밀림 차이로 본 수정과 무관하며 회귀는 관계형(쪽수·줄 숨김·`base_size` 보존)으로 작성됨 | 충족 |
| 90% 통과 후 확대 판독 | `mydocs/pr/assets/issue_10093_charpr_size/` p8·p12·p16 Native/WASM review·overlay 확인 | 충족 |

## 검증 입력 커밋 확인

- `samples/issue10093/charpr_height_out_of_range.hwpx` (`3fbe703c...`), `pdf/issue10093/charpr_height_out_of_range-2020.pdf` (한컴 2020 Print 29쪽), `mydocs/pr/assets/issue_10093_charpr_size/` 전쪽 Native/WASM TSV 및 대표 PNG 모두 검토 commit에 포함.

## 로컬 및 GitHub 검증 결과

- `node scripts/rust-test-suite-manifest.mjs --check --base-ref d0aae206e52c3be87c3d1621cf379a5ee59cf5e9` → 통과 (`2707 sources / 48/48 integration targets`).
- 로컬 집중 회귀 (`release-test`):
  - `issue_10093_out_of_range_char_size::out_of_range_char_size_lays_out_like_hancom` → `1 passed; 0 failed` (`0.13s`).
  - `RHWP_SECURITY_SWEEP_SAMPLES_JSON='["samples/issue10093/charpr_height_out_of_range.hwpx"]'` `security_corpus_regression::` → `6 passed; 0 failed` (`4.79s`).
- GitHub Full CI (`47572830df12`): `Build & Test` `SUCCESS`, `CI Impact Policy` `SUCCESS`, 실패 0건 (`local_validation.md` 4.3.0 재사용 조건 충족).

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10168`에 한국어 존댓말로 감사 인사, merge SHA, 검증 요약(29쪽 일치·`security_corpus_regression` 통과·`#10093` 범위 반영)을 게시한다.
