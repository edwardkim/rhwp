# PR #10165 리뷰 — 문단 세로 정렬 글자 줄의 저장 정렬점에서 기준선 계산

## 최종 판정

**승인** — 통합 브랜치 `review/integration-10127-planet-layout-batch`(코드 후보 `9ef2476b7524`)에 체리픽 적용(`a8e272852608`·`9ef2476b7524`)한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: c49fb0e44ddb64702ee26edb9a79568c99b847a8 (통합 적용 SHA: a8e272852608·9ef2476b7524, 통합 코드 후보: 9ef2476b7524)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10165](https://github.com/edwardkim/rhwp/pull/10165) / `planet6897` / `devel` (`3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed`) |
| 원 head · 체리픽 순서 | `c49fb0e44ddb` (2커밋) / 통합 5번 (`a8e272852608`·`9ef2476b7524`, 충돌 없음) |
| 관련 이슈 | Closes [#10157](https://github.com/edwardkim/rhwp/issues/10157) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-10) |
| 원 PR CI | `Build & Test` `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/font_metrics_data.rs`, `src/renderer/font_metrics_vertical.rs`: Print에서 확인된 KoPub 원본(0.85 / 0.25em)과 함초롬바탕·함초롬돋움(hhea/Win 어센트·디센트)의 `top_aligned_ascent_em`·`bottom_aligned_descent_em` 수직 메트릭을 노출한다.
- `src/renderer/layout/paragraph_layout.rs`: 문단 세로 정렬(HWP 5.0 표 44, `vertical_alignment` 1=위쪽·2=가운데·3=아래쪽)이 지정된 저장 글자 줄에서 저장 `baseline_distance`를 정렬점으로 해석해 위쪽 `point + ascent`, 가운데 `point + 0.35em`, 아래쪽 `point - descent`로 기준선을 계산한다.
- `tests/cases/issue_10157_para_valign_text_baseline.rs`: 장 표지 원본 및 정렬·글꼴 변형 3종에서 독립 PDF 글자 기준선(±2px)과 정렬 간 차이를 검증한다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `9ef2476b7524`에서 Rust lint 묶음, `release-test` 14,874/14,874, Native Skia 4,253/4,253, 편람 383쪽 Native(`passed`), 기여자 공통 보호 8/8(`passed`) 통과 | 충족 |
| 기존 이슈·해결 PR 선행 분석 | HWP 5.0 표 44 `vertical_alignment` 사양과 한컴 2020 Print 10종 변형 실측 근거 대조 | 충족 |
| 구현 근거와 일반성 | 확인된 글꼴 수직 메트릭(KoPub·함초롬)과 저장 줄 원 계약 조건으로 일반 처리, 개체 혼합·재조판 줄 제외 | 충족 |
| 측정·배치 일관성 | `paragraph_layout.rs` 기준선 계산이 Native Skia·fresh WASM 렌더 트리 `TextRun.baseline`에 공통 반영 | 충족 |
| 리베이스 반영 PR의 기능 보존 | `upstream/devel`(`3e53eba9f0`) 위 충돌 없는 체리픽, 전체 회귀·시각 게이트 통과 | 충족 |
| 최종 출력 소비 계약 | KoPub 2종 Native/WASM 100.00%, 함초롬 변형 WASM 100.00% 및 Native 기준선 회귀(282.31/235.63 ±2px) 통과 | 충족 |
| 분할·이어받기 계약 | 표 분할·이어받기 미변경 | 비해당 |
| 줄 소속과 점유 높이 | 저장 줄 상자(`line_height`)를 보존하고 글자 기준선 오프셋만 정렬점에서 환산 | 충족 |
| 사례와 증거의 독립성 | `pdf/issue10157/*-hancom2020.pdf` 3종 공식 한컴 2020 Print 기준 대조 | 충족 |
| 기준값 변경 | baseline/golden 변경 없음 | 비해당 |
| 회귀 추가·변경의 선행 조건 | 3종 모두 원 PR 및 통합 후보에서 100.00%(98% 이상) 확인 후 ±2px 기준선·관계형 회귀 추가 | 충족 |
| 90% 통과 후 확대 판독 | `mydocs/pr/assets/issue_10157/` 3종 2배 확대 review/overlay 확인 | 충족 |
| 주장과 검증 범위 | 통합 후보에서 3종 Native/WASM 및 기준선 회귀 검증 완료 | 충족 |

## 검증 입력 커밋 확인

- `samples/issue10157/kids_cover_viii*.hwpx` (3종), `pdf/issue10157/kids_cover_viii*-hancom2020.pdf` (3종), `mydocs/pr/assets/issue_10157/` 모두 검토 commit(`9ef2476b7524`)에 포함.

## 통합 후보 시각 검증 결과 (`9ef2476b7524`)

- `kids_cover_viii.hwpx` (1/1쪽): Native **100.00%** / fresh WASM(KoPub 공급) **100.00%**
- `kids_cover_viii_kopub_top.hwpx` (1/1쪽): Native **100.00%** / fresh WASM(KoPub 공급) **100.00%**
- `kids_cover_viii_hcr_top_bottom.hwpx` (1/1쪽): fresh WASM **100.00%** (로컬 macOS 환경에 `HANBatangB.ttf` 미설치로 Native 80px Bold `Ⅷ`가 Regular 웹폰트로 대체되어 75.35%로 관측되었으나, `issue_10157_para_valign_text_baseline::hcr_top_and_bottom_use_font_ascent_and_descent`에서 Native 기준선 282.31/235.63px ±2px 일치 및 원 PR 함초롬 TTF 공급 Native 100.00% 확인)

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10165`와 `#10157`에 한국어 존댓말로 통합 PR 링크, merge SHA, 검증 요약(장 표지 3종 100.00% 및 기준선 일치)을 게시하고 원 PR을 종료한다.
