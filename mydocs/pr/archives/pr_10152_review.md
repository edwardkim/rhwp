# PR #10152 리뷰 — 기호 슬롯 한양신명조 HFT `‧`(U+2027) 전진 한컴 2020 인쇄 공급자 통일

## 최종 판정

**승인** — 통합 브랜치 `review/integration-10127-planet-layout-batch`(코드 후보 `9ef2476b7524`)에 체리픽 적용(`ad9a213cd10e`·`4052dca71f64`·`a3e7a12d5e8a`)한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: fc6123cb97b628fc91167502f8341bf2e848d25a (통합 적용 SHA: ad9a213cd10e..a3e7a12d5e8a, 통합 코드 후보: 9ef2476b7524)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10152](https://github.com/edwardkim/rhwp/pull/10152) / `planet6897` / `devel` (`3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed`) |
| 원 head · 체리픽 순서 | `fc6123cb97b6` (3커밋) / 통합 3번 (`ad9a213cd10e`·`4052dca71f64`·`a3e7a12d5e8a`, 충돌 없음; `#10155`의 기반 PR) |
| 관련 이슈 | Closes [#10151](https://github.com/edwardkim/rhwp/issues/10151) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-10) |
| 원 PR CI | `Build & Test` `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/font_metrics_overlays.rs`: 기호 슬롯 한양신명조(HFT) `‧`(U+2027)의 전진을 `512/1024em`(비공식 `Hwp 2020 0.34.0.0` Type3 값)에서 공식 Windows 한컴 2020(`Hwp 11.0.0.9172`) Print 공급자 `Haansoft Batang`의 `178/1024em`으로 정정하고 `!bold` 제한을 제거했다.
- `tests/cases/issue_7445_original_font_program_ownership.rs`, `tests/cases/legacy_font_outline_contract.rs`: 공식 한컴 2020 Print 기준 PDF로 관계형 전진 계약(`0.1em~0.25em`, `178/1024em`)을 갱신했다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `9ef2476b7524`에서 Rust lint 묶음, `release-test` 14,874/14,874, Native Skia 4,253/4,253, 편람 383쪽 Native(`passed`), 기여자 공통 보호 8/8(`passed`) 통과 | 충족 |
| 기존 이슈·해결 PR 선행 분석 | `#7445` 기존 기대값이 `Hwp 2020 0.34.0.0` 비공식 출력에 기반했음을 확인하고 공식 `Hwp 11.0.0.9172` Print로 재확인 | 충족 |
| 구현 근거와 일반성 | 공식 2020 Print 공급자(HBATANG hmtx 178/1024em) 근거로 공통 overlay 테이블 수정, 굵기 무관 일관 적용 | 충족 |
| 측정·배치 일관성 | `declared_original_glyph_advance_em` 단일 overlay 표를 측정·배치가 공통 소비 | 충족 |
| 리베이스 반영 PR의 기능 보존 | `upstream/devel`(`3e53eba9f0`) 위 충돌 없는 체리픽, 후속 `#10155`와 공존 검증 | 충족 |
| 최종 출력 소비 계약 | `worklife` 6쪽·`국립국어원` 35쪽 Native Skia 및 fresh WASM 전쪽 검증 | 충족 |
| 분할·이어받기 계약 | 표 분할·이어받기 미변경 | 비해당 |
| 줄 소속과 점유 높이 | 수평 글리프 전진 overlay만 변경 | 비해당 |
| 사례와 증거의 독립성 | `pdf/issue10151/*-hancom2020.pdf` 공식 한컴 2020 Print 기준 대조 | 충족 |
| 기준값 변경 | `issue_7445`·`legacy_font_outline_contract` 기존 기대값을 공식 2020 Print 근거로 관계형 정정 | 충족 |
| 회귀 추가·변경의 선행 조건 | 대상 전쪽 90% 이상(worklife 3쪽 글꼴 예외 포함) 확인 후 관계형 검사 정정 | 충족 |
| 90% 통과 후 확대 판독 | `mydocs/pr/assets/issue_10151/` worklife p3/p5, niklp p13 overlay 확인 | 충족 |
| 주장과 검증 범위 | 통합 후보에서 `worklife` 6쪽·`국립국어원` 35쪽 Native/WASM 전쪽 재검증 완료 | 충족 |

## 검증 입력 커밋 확인

- 기존 추적 원본 재사용: `samples/issue6145/worklife_balance_index_156607916.hwpx`, `samples/2022년 국립국어원 업무계획.hwp`.
- 공식 한컴 2020 기준 PDF 및 증적 커밋 포함: `pdf/issue10151/worklife_balance_index_156607916-hancom2020.pdf`, `pdf/issue10151/2022년 국립국어원 업무계획-hancom2020.pdf`, `mydocs/pr/assets/issue_10151/`.

## 통합 후보 시각 검증 결과 (`9ef2476b7524`)

- `worklife_balance_index_156607916.hwpx` (6/6쪽, `--compat 2022`):
  - Native 전쪽 통과, 최저 **97.29%** (3쪽 글꼴 예외; 5쪽 대상 쪽 포함 전쪽 97.29~100%)
  - fresh WASM 전쪽 통과, 최저 **97.37%** (원 PR 97.33% 대비 +0.04%p)
- `2022년 국립국어원 업무계획.hwp` (35/35쪽, `--compat 2022`):
  - Native 전쪽 통과, 최저 **97.71%** / fresh WASM 전쪽 통과, 최저 **96.95%** (macOS 웹폰트 대체 환경 기준; 전쪽 90% 이상·쪽수 35=35 일치)

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10152`와 `#10151`에 한국어 존댓말로 통합 PR 링크, merge SHA, 검증 요약을 게시하고 원 PR을 종료한다.
