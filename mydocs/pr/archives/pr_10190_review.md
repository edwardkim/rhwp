# PR #10190 리뷰 — 농식품부 과제제안요구서의 저장 표 분할과 이어지는 셀 높이 보존

## 최종 판정

**승인** — 통합 브랜치 `review/integration-20261211-seo-rii-layout`(코드 후보 `3ad62c9c1501`)에 체리픽 적용(`5b46d62de3f5`·`5c506e0cd7d7`·`29add44b2df0`)한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·신규 sample 보안 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 12a93a6aac39c55deaeeeac08e836ff79bebdb19 (통합 적용 SHA: 5b46d62de3f5..29add44b2df0, 통합 코드 후보: 3ad62c9c1501)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10190](https://github.com/edwardkim/rhwp/pull/10190) / `seo-rii` / `devel` (`65f4039b159d`) |
| 원 head · 체리픽 순서 | `12a93a6aac39` (3커밋) / 통합 1번 (`5b46d62de3f5`·`5c506e0cd7d7`·`29add44b2df0`, 충돌 없음) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 34/34 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/layout/table_layout.rs`, `table_layout/row_physical_band.rs`, `table_layout/stored_nested_page_band.rs`, `src/renderer/typeset/table/scan/runner/row_step.rs`: `ClosingLineBox`(`Flow`·`Page`·`Stored { slot, advance }`)로 닫는 줄 상자 규칙을 일반화하고, `stored_plain_opening_row_cut`에서 저장 줄 되감김(`restart_first.vertical_pos == 0` 및 후속 문단 연속)이 확인된 단일 분할 셀의 시작 조각 컷·점유 높이를 예산 판정(`row_step.rs`)과 레이아웃이 동일하게 소비하게 했다.
- `src/renderer/layout/table_layout/stored_ordinary_row_frame.rs`: 이어받기 조각(`!start.is_empty()`)의 글줄과 안 여백(`content`)이 셀 선언 높이(`declared`)를 이미 채우고 저장 쪽 경계(`row_cut_ends_at_stored_page_reset`)에서 끝날 때 본문 끝까지 빈 띠를 예약하지 않고 현재 내용+안 여백으로 테두리를 닫는다.
- `tests/cases/mafra_stored_row_fragment.rs` 및 코퍼스 원장(`ir_field_sweep`, `oracle_page_count`, `text_overlap`): 농림축산식품부 29쪽 과제제안요구서 원본(`samples/hwpx/agri-research/mafra-local-agri-rd-rfp-2027.hwpx`)과 한컴 2020 Print(`pdf/hwpx/agri-research/mafra-local-agri-rd-rfp-2027-hwpx-2020.pdf`)를 등록하고 6→7→8쪽, 10→11→12쪽, 27→28쪽 조각의 `endCut == startCut`, 다음 표 시작 행, 11쪽 셀 하단 여백 닫힘을 검증한다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `3ad62c9c1501`에서 Rust lint 전체, `release-test` 14,911/14,911, Native Skia 4,253/4,253, 신규 sample 보안 검사 6/6, 편람 383쪽 Native(`passed`), 기여자 공통 보호 8/8(`passed`) 통과 | 충족 |
| 구현 근거와 일반성 | HWPX 저장 줄 되감김 불변식과 선언 높이·내용 높이 관계로 일반 분기 구성, 문서 전용 ID·좌표 clamp 없음 | 충족 |
| 측정·배치·분할/이어받기 일관성 | `row_step.rs`의 `stored_opening_cut` 예산·컷과 `row_cut_height_in_source_band(..., ClosingLineBox::Stored)` 및 `stored_ordinary_row_frame.rs` 이어받기 높이가 동일한 유닛 경계와 패딩을 소비; 다음 과제 표(8쪽 `startRow == 0`)와 마지막 조각 종료 보존 확인 | 충족 |
| 기준값 변경 | 신규 코퍼스 문서 진입에 따른 `ir_field_sweep`·`oracle_page_count`·`text_overlap` 원장 행만 추가, 기존 문서 증가 0건 | 충족 |
| 회귀 추가 선행 조건 및 확대 판독 | 29/29쪽 Native 최저 97.76%, fresh WASM 최저 97.79% (`<90=0`), `native-review-007/011/028.png` 직접 판독 완료 | 충족 |

## 통합 후보 시각 검증 및 원 PR TSV 대조 (`3ad62c9c1501` vs `devel` `eff4f9b5ee5b`)

- `samples/hwpx/agri-research/mafra-local-agri-rd-rfp-2027.hwpx` (29/29쪽, `--compat 2022 --dpi 96`):
  - **Native**: 최저 **97.76%**(9쪽, `<90=0`), `devel` 대비 하락 **0쪽** — 6쪽 `94.72→99.98%`, 7쪽 `66.58→99.96%`, 8쪽 `72.40→99.73%`, 9쪽 `49.93→97.76%`, 11쪽 `70.39→99.98%`, 27쪽 `94.62→99.30%`, 28쪽 `55.69→99.99%`, 29쪽 `45.23→99.99%`, 나머지 21쪽은 `devel`과 PNG SHA-256 일치.
  - **fresh WASM**: 최저 **97.79%**(9쪽, `<90=0`), `devel` 대비 하락 **0쪽** — 6쪽 `94.91→99.99%`, 7쪽 `66.31→99.99%`, 8쪽 `72.03→99.73%`, 9쪽 `49.35→97.79%`, 11쪽 `69.68→100.00%`, 27쪽 `94.76→99.41%`, 28쪽 `55.22→99.99%`, 29쪽 `44.86→100.00%`, 나머지 21쪽은 `devel`과 PNG SHA-256 일치.
  - **원 PR 제출 TSV 대조**: 원 PR Linux 호스트 TSV 대비 macOS 호스트 글꼴 차이로 0.01%p 차이가 난 쪽(Native 9·24·26쪽, WASM 1쪽)을 확인했으며, 비변경 쪽은 `devel`과 PNG SHA-256이 완전히 동일해 통합에 의한 후퇴가 없음을 확인했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10190`에 한국어 존댓말로 통합 PR 링크·merge SHA·29쪽 시각 검증 및 전체 회귀 통과 요약을 게시하고 리뷰 요청을 제거한 뒤 원 PR을 종료한다.
