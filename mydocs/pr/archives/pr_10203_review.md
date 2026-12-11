# PR #10203 리뷰 — 치유농업 시행계획의 저장 CELL 요약 표 아래 괘선 보존

## 최종 판정

**승인** — 통합 브랜치 `review/integration-20261211-seo-rii-layout`(코드 후보 `3ad62c9c1501`)에 체리픽 적용(`bd4fa5a56342`·`3ad62c9c1501`)한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: d5d8473752d89570484f76bb43a335a6fe589d4d (통합 적용 SHA: bd4fa5a56342·3ad62c9c1501, 통합 코드 후보: 3ad62c9c1501)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10203](https://github.com/edwardkim/rhwp/pull/10203) / `seo-rii` / `devel` (`a2b3f55d366e`) |
| 원 head · 체리픽 순서 | `d5d8473752d8` (2커밋) / 통합 3번 (`bd4fa5a56342`·`3ad62c9c1501`, 충돌 없음) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 전체 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/float_placement.rs`, `src/renderer/height_measurer.rs`, `src/renderer/layout/table_layout.rs`: `stored_complete_row_frame_heights`에 `hwpx_stored_layout` 인자를 연결하고, 절대 높이(`SizeCriterion::Absolute`)·`treat_as_char`·`TablePageBreak::RowBreak`·1×1 저장 HWPX 표에서 끊김 없는 저장 글줄 끝과 실효 상하 패딩의 합이 `table.common.height`를 정확히 닫을 때(`stored_hwpx_inline_row_height`) 측정(`height_measurer.rs`)과 배치(`table_layout.rs`)가 동일한 행 높이를 소비하게 했다.
- `tests/cases/care_farming_stored_inline_rowbreak_frame.rs`: 치유농업 시행계획 28쪽 두 요약 상자(문단 483·495)의 상·하단 괘선 간격과 후속 본문 시작 거리, 1쪽 3행 표지 표의 개별 `cellSz` 보존, 저장 줄 좌표가 중간에 `vertical_pos == 0`으로 재시작하는 반례의 내용 높이 측정을 검증한다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `3ad62c9c1501`에서 Rust lint 전체, `release-test` 14,911/14,911, Native Skia 4,253/4,253, 편람 383쪽(`passed`), 공통 보호 8/8(`passed`) 통과 | 충족 |
| 구현 근거와 일반성 | HWPX `cellSz` 초기값과 개체 절대 높이·저장 줄 닫힘 불변식(`ink_end + padding == table.common.height`)에 근거하며 다행 표·재시작 줄 반례를 분리 | 충족 |
| 측정·배치 일관성 | `height_measurer.rs`와 `table_layout.rs`가 동일한 `stored_complete_row_frame_heights(..., hwpx_stored_layout)` 결과를 소비 | 충족 |
| 회귀 추가 선행 조건 및 확대 판독 | 37/37쪽 전쪽 90% 이상(28쪽 Native 99.22% / fresh WASM 99.34%, 원 PR WASM 99.57%), `native-review-028.png` 직접 판독 완료(상·하단 점선 테두리 및 후속 본문 간격 일치) | 충족 |

## 통합 후보 시각 검증 및 원 PR TSV 대조 (`3ad62c9c1501` vs `devel` `eff4f9b5ee5b`)

- `samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx` (37/37쪽, `--compat 2022 --dpi 96`):
  - **Native**: 최저 **93.20%**(33쪽 — 별도 단독 PR `#10193`에서 99.96%로 보정 확인, `<90=0`), 28쪽 `97.10% → 99.22%`, 나머지 36쪽은 `devel`과 PNG SHA-256 100% 일치(`devel` 대비 하락 0쪽).
  - **fresh WASM**: 최저 **93.32%**(33쪽, `<90=0`), 28쪽 `96.99% → 99.34%`, 나머지 36쪽은 `devel`과 PNG SHA-256 100% 일치(`devel` 대비 하락 0쪽).
  - **원 PR 제출 TSV 대조**: 28쪽 외 36쪽이 모두 `devel`과 PNG 바이트 동일해 타 통합 PR(`#10190`·`#10199`)과의 간섭 및 후퇴가 없음을 확인했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10203`에 한국어 존댓말로 통합 PR 링크·merge SHA·28쪽 요약 상자 괘선 보존 검증 요약을 게시하고 리뷰 요청을 제거한 뒤 원 PR을 종료한다.
