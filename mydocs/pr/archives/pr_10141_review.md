# PR #10141 리뷰 — 글줄 아래 자리차지 표 띠 문단 닫힘 뒤 간격 미가산

## 최종 판정

**승인** — 통합 브랜치 `review/integration-10127-planet-layout-batch`(코드 후보 `9ef2476b7524`)에 체리픽 적용(`7c993fe28db8`·`04413254e074`)한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 36d03a42159e8837d7cc556fa753fd3829134c57 (통합 적용 SHA: 7c993fe28db8·04413254e074, 통합 코드 후보: 9ef2476b7524)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10141](https://github.com/edwardkim/rhwp/pull/10141) / `planet6897` / `devel` (`3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed`) |
| 원 head · 체리픽 순서 | `36d03a42159e8837d7cc556fa753fd3829134c57` (2커밋) / 통합 2번 (`7c993fe28db8`·`04413254e074`, 충돌 없음) |
| 관련 이슈 | Closes [#10129](https://github.com/edwardkim/rhwp/issues/10129) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-10) |
| 원 PR CI | `Build & Test` `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/float_placement.rs`, `src/renderer/layout.rs`, `src/renderer/typeset/section/controls.rs`: `stored_host_lines_close_at_table_band_end` 및 공통 helper `paragraph_float_closing_spacing_after`를 추가해 조판(`finish_paragraph_float_flow`)과 배치(`layout.rs`)가 같은 닫힘 뒤 간격 판정을 소비한다.
- `src/renderer/typeset/table/host_spacing.rs`: 빈 호스트의 표는 문단의 마지막 내용이므로 `after_for_fit` 계산에서 끝 간격(`trailing_spacing_after`)을 면제하고, 글 호스트는 면제하지 않는다.
- `tests/cases/issue_10129_topbottom_band_closes_host_spacing.rs`: `samples/issue10129/school_hygiene_checklist.hwp` 4쪽 일치, 「※ 작성기준」 줄 위치와 1×1 상자 표 소속을 관계형으로 검증한다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `9ef2476b7524`에서 Rust lint 묶음, `release-test` 14,874/14,874, Native Skia 4,253/4,253, 편람 383쪽 Native(`passed`), 기여자 공통 보호 8/8(`passed`) 통과 | 충족 |
| 기존 이슈·해결 PR 선행 분석 | 1,770개 HWP 저장 사다리 216건 및 글 호스트 반례(경찰대학 중간보고서 76쪽) 대조 확인 | 충족 |
| 구현 근거와 일반성 | 저장 사다리 등식(`successor.vertical_pos == band_end`)과 빈 호스트 판정에 기반한 공통 로직 수정, 샘플 전용 조건 없음 | 충족 |
| 측정·배치 일관성 | `paragraph_float_closing_spacing_after`를 조판(`controls.rs`)과 배치(`layout.rs`) 양쪽이 동일하게 소비 | 충족 |
| 리베이스 반영 PR의 기능 보존 | `upstream/devel`(`3e53eba9f0`) 위 충돌 없는 체리픽, 전체 회귀·시각 게이트 통과 | 충족 |
| 최종 출력 소비 계약 | Native Skia·fresh WASM 모두 4쪽 일치 및 전쪽 99.95% 이상 확인 | 충족 |
| 분할·이어받기 계약 | 빈 호스트 표의 쪽 적합 `after_for_fit` 끝 간격 면제가 글 호스트에 미적용됨을 확인 | 충족 |
| 줄 소속과 점유 높이 | 저장 줄이 낡았거나 편집된 문단은 제외하고 유효 저장 사다리에서만 적용 | 충족 |
| 사례와 증거의 독립성 | `pdf/issue10129/school_hygiene_checklist-hancom2020.pdf` 독립 한컴 2020 Print 4쪽 기준 대조 | 충족 |
| 기준값 변경 | baseline/golden 변경 없음 | 비해당 |
| 회귀 추가·변경의 선행 조건 | 전 4쪽 Native/WASM 99.95% 이상 확인 후 관계형 회귀 추가 | 충족 |
| 90% 통과 후 확대 판독 | `mydocs/pr/assets/issue_10129/png/` 3쪽 review/overlay 확인 및 표 띠 아래끝·상자 표 위치 일치 확인 | 충족 |
| 주장과 검증 범위 | 통합 후보에서 `school_hygiene_checklist.hwp` 전 4쪽 Native/WASM 재검증 완료 | 충족 |

## 검증 입력 커밋 확인

- `samples/issue10129/school_hygiene_checklist.hwp` (원본) 및 `pdf/issue10129/school_hygiene_checklist-hancom2020.pdf` (한컴 2020 Print 4쪽), `mydocs/pr/assets/issue_10129/` 증적 모두 검토 commit(`04413254e074`)에 포함.

## 통합 후보 시각 검증 결과 (`9ef2476b7524`)

- `school_hygiene_checklist.hwp` (4/4쪽, `--compat 2022`):
  - Native: 4쪽 전쪽 통과, 최저 **99.95%** (1쪽 99.95%, 2쪽 99.99%, 3쪽 99.96%, 4쪽 100.00%)
  - fresh WASM: 4쪽 전쪽 통과, 최저 **99.95%** (1쪽 99.97%, 2쪽 100.00%, 3쪽 99.95%, 4쪽 100.00%)
  - *(macOS 웹폰트 대체 환경과 원 PR Linux 환경 간 0.01~0.05%p 미세 래스터 차이이며, 쪽수 4=4 및 배치 완전 일치)*

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10141`과 `#10129`에 한국어 존댓말로 통합 PR 링크, merge SHA, 검증 요약(4쪽 일치 및 전쪽 99.95% 이상 확인)을 게시하고 원 PR을 종료한다.
