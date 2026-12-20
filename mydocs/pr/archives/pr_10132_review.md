# PR #10132 리뷰 — 기호 슬롯 한양신명조 글머리표(`•`) 전진 인쇄 공급자 통일

## 최종 판정

**승인** — 통합 브랜치 `review/integration-10127-planet-layout-batch`(코드 후보 `9ef2476b7524`)에 체리픽 적용(`3465b8c09b38`)한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 98d407edc5e8aecb6c655c4f8e86c387cfecda98 (통합 적용 SHA: 3465b8c09b38, 통합 코드 후보: 9ef2476b7524)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10132](https://github.com/edwardkim/rhwp/pull/10132) / `planet6897` / `devel` (`3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed`) |
| 원 head · 체리픽 순서 | `98d407edc5e8aecb6c655c4f8e86c387cfecda98` / 통합 1번 (`3465b8c09b38`, 충돌 없음) |
| 관련 이슈 | Closes [#10127](https://github.com/edwardkim/rhwp/issues/10127) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-10) |
| 원 PR CI | `Build & Test` `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/layout/text_measurement.rs`, `src/renderer/mod.rs`: 기호 슬롯 `한양신명조`(HFT) 글머리표 `•`(U+2022) 결측 판정에서 호스트 표시 대체 글꼴의 cmap 조건을 제거하고, 영문 슬롯이 `Gulim`/`굴림`으로 공급되는지(`TextStyle::latin_slot_gulim_supply`)로 1em 유지 vs 한컴바탕 전진(`474/1024em`)을 일관 결정한다.
- `tests/cases/issue_10127_hft_bullet_print_supplier.rs`: `2024work` 25쪽(미선언 → 한컴바탕 474/1024em)과 `mode4` 329·358쪽(굴림 영문 공급 선언 → 1em 유지, 미선언 → 한컴바탕)을 관계형으로 검증한다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `9ef2476b7524`에서 Rust lint 묶음, `release-test` 14,874/14,874, Native Skia 4,253/4,253, 편람 383쪽 Native(`passed`, 최저 99.97%), 기여자 공통 보호 4문서 8/8(`passed`) 통과 | 충족 |
| 기존 이슈·해결 PR 선행 분석 | `#10094` 데스크톱 한컴바탕 계약과 `41c7c02025` 표시 대체 cmap 회귀 원인을 확인하고 대조함 | 충족 |
| 구현 근거와 일반성 | 표시 대체 글꼴 cmap(호스트·WASM 불일치 원인)을 제거하고 영문 슬롯 인쇄 공급자라는 공통 조건으로 통일 | 충족 |
| 측정·배치 일관성 | `try_char_style_to_text_style` → `TextStyle::latin_slot_gulim_supply` → `measure_scalar_advance` 단일 경로 소비 | 충족 |
| 리베이스 반영 PR의 기능 보존 | `upstream/devel`(`3e53eba9f0`) 위 충돌 없는 체리픽, 전체 회귀 및 시각 게이트 통과 | 충족 |
| 최종 출력 소비 계약 | Native Skia와 fresh WASM 양쪽에서 `2024work` 26쪽 및 `mode4` 329쪽 일치 확인 | 충족 |
| 분할·이어받기 계약 | 표 분할·이어받기 변경 없음 | 비해당 |
| 줄 소속과 점유 높이 | 글리프 수평 전진 계약만 변경, 줄 소속·점유 높이 계산 미변경 | 비해당 |
| 사례와 증거의 독립성 | `2024work-middle-edited-2024.pdf`·`mode4_final_report-2024.pdf` 독립 한컴 2024 Print 기준 대조 | 충족 |
| 기준값 변경 | baseline/golden 변경 없음 | 비해당 |
| 회귀 추가·변경의 선행 조건 | 대상 문서 전쪽 90% 이상(25쪽 99.12/99.18%, 329쪽 98.72/98.65%) 확인 후 관계형 검사 추가 | 충족 |
| 90% 통과 후 확대 판독 | `mydocs/pr/assets/issue_10127/png/`의 `mode4_p329`·`2024work_p25` review/overlay 대조 및 글머리표 뒤 첫 글자 원점 확인 | 충족 |
| 주장과 검증 범위 | 통합 후보에서 `2024work` 전 26쪽 및 `mode4` 329쪽 base/head 대조 완료 | 충족 |

## 검증 입력 커밋 확인

- 기존 추적 원본·기준 PDF 재사용: `pdf/middle-text-insertion/2024work-middle-edited.hwpx`, `pdf/middle-text-insertion/2024work-middle-edited-2024.pdf`, `samples/issue8481/1051000-201000050_mode4_final_report.hwp`, `pdf/issue8481/1051000-201000050_mode4_final_report-2024.pdf`.
- 추가 증적 커밋 포함: `mydocs/pr/assets/issue_10127/` (인쇄 환경 JSON, 전쪽 TSV, 대표 PNG).

## 통합 후보 시각 검증 결과 (`3e53eba9f0` vs `9ef2476b7524`)

- `2024work-middle-edited.hwpx` (26쪽, `--compat 2024`):
  - Native 전쪽 최저 97.98%, 25쪽 **99.12%** (원 PR 98.96% 대비 +0.16%p)
  - fresh WASM 전쪽 최저 96.58%, 25쪽 **99.18%** (원 PR 99.01% 대비 +0.17%p)
- `mode4_final_report.hwp` 329쪽 (`--compat 2024`, `mode4-hwp2024-print-environment.json`):
  - 기준 `3e53eba9f0`: Native 88.23% / fresh WASM 88.50%
  - 통합 후보 `9ef2476b7524`: Native **98.72%** (+10.49%p) / fresh WASM **98.65%** (+10.15%p)

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10132`와 `#10127`에 한국어 존댓말로 통합 PR 링크, merge SHA, 검증 요약(`2024work` 25쪽 및 `mode4` 329쪽 Native/WASM 일치 확인)을 게시하고 원 PR을 종료한다.
