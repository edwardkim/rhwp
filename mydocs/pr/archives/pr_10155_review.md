# PR #10155 리뷰 — 저장 줄 없는 TAC 표 앵커 문단 줄 이중 계상과 host 줄 뒤 간격

## 최종 판정

**승인** — 통합 브랜치 `review/integration-10127-planet-layout-batch`(코드 후보 `9ef2476b7524`)에 `#10152` 위로 고유 5커밋(`a297338f8068`..`7d65fec59a94`)을 체리픽 적용한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 838c426157305bc3706724722854998a4a68e2cf (통합 적용 SHA: a297338f8068..7d65fec59a94, 통합 코드 후보: 9ef2476b7524)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10155](https://github.com/edwardkim/rhwp/pull/10155) / `planet6897` / `devel` (`3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed`) |
| 원 head · 체리픽 순서 | `838c42615730` (`#10152` 공유 3커밋 제외, 고유 5커밋) / 통합 4번 (`a297338f8068`·`4d87ebdc23e1`·`ad9cf00f62e7`·`c134866d86ab`·`7d65fec59a94`, 충돌 없음) |
| 관련 이슈 | Closes [#10142](https://github.com/edwardkim/rhwp/issues/10142) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-10) |
| 원 PR CI | `Build & Test` `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/height_measurer.rs`:
  1. 저장 줄(`line_segs`)이 없는 칸 문단이 TAC 표 하나만 가진 앵커이면 중첩 표 가산이 이미 표 높이를 전량 더하므로 글꼴 줄을 이중 계상하지 않고 `#2169` 경로처럼 뒤 줄간격만 계상한다.
  2. `tac_host_font_trailing_spacing_px`가 첫 글자모양(`first()`) 대신 줄의 최대 글자 크기(`fold(0.0, f64::max)`)로 줄간격을 계산한다.
- `tests/cases/issue_10142_tac_anchor_line_double_count.rs`, `tests/fixtures/body_overflow_baseline.tsv`: 동해시 별지 제41호서식(1쪽, 99.65% 이상 → ±2px 기준선 관계형)과 안양 동의서(1쪽 보존) 회귀 및 동해시 바깥 표 선언 높이 초과 원장 등록.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `9ef2476b7524`에서 Rust lint 묶음, `release-test` 14,874/14,874, Native Skia 4,253/4,253, 편람 383쪽 Native(`passed`), 기여자 공통 보호 8/8(`passed`) 통과 | 충족 |
| 기존 이슈·해결 PR 선행 분석 | `#2169`·`#7419`·`#10151` 스택 의존성과 재조판 프레임 합성 줄 예외 대조 확인 | 충족 |
| 구현 근거와 일반성 | `height_measurer.rs` 공통 경로에서 이중 계상 제거 및 줄 최대 글자 크기 기준 간격 통일 | 충족 |
| 측정·배치 일관성 | `reflowed_tac_table_host_trailing_spacing_px`와 `unabsorbed_nested_tables_height` 이중 계상 해소 | 충족 |
| 리베이스 반영 PR의 기능 보존 | `#10152` 위로 고유 5커밋 충돌 없이 체리픽, 전체 회귀·시각 게이트 통과 | 충족 |
| 최종 출력 소비 계약 | 동해시·안양 2개 원본 모두 Native Skia·fresh WASM 1/1쪽 일치 확인 | 충족 |
| 분할·이어받기 계약 | 안양 동의서 2쪽→1쪽 정상화 및 동해시 20행 이하 밀림 해소 확인 | 충족 |
| 줄 소속과 점유 높이 | 합성 줄이 발행된 문단(`!p.line_segs.is_empty()`)은 기존 `#7419` 경로 유지 | 충족 |
| 사례와 증거의 독립성 | `pdf/issue10142/*-hancom2020.pdf` 공식 한컴 2020 Print 기준 대조 | 충족 |
| 기준값 변경 | `tests/fixtures/body_overflow_baseline.tsv`에 동해시 서식 1건(한컴 PDF도 본문 바닥 아래 인쇄, over_bottom 62.61→46.61px) 근거와 함께 등록 | 충족 |
| 회귀 추가·변경의 선행 조건 | 동해시 99.5%+(±2px 허용 조건 충족), 안양 93.8%+(쪽수·순서 관계형) 확인 | 충족 |
| 90% 통과 후 확대 판독 | `mydocs/pr/assets/issue_10142/` donghae·anyang review/overlay 확인 및 안양 HFT 글꼴 예외 확인 | 충족 |
| 주장과 검증 범위 | 통합 후보에서 동해시·안양 전 1쪽 Native/WASM 재검증 완료 | 충족 |

## 검증 입력 커밋 확인

- `samples/issue10142/donghae_collection_deferral_notice.hwp`, `samples/issue10142/anyang_consent.hwp`, `pdf/issue10142/donghae_collection_deferral_notice-hancom2020.pdf`, `pdf/issue10142/anyang_consent-hancom2020.pdf`, `mydocs/pr/assets/issue_10142/` 모두 검토 commit에 포함.

## 통합 후보 시각 검증 결과 (`9ef2476b7524`)

- `donghae_collection_deferral_notice.hwp` (1/1쪽, `--compat 2022`): Native **99.54%** / fresh WASM **99.44%** (기준 devel 67.82% 대비 +31.7%p 개선)
- `anyang_consent.hwp` (1/1쪽, `--compat 2022`): Native **94.30%** (원 PR 93.86% 대비 +0.44%p) / fresh WASM **93.81%** (기준 devel 2쪽 → 1쪽 정상화, 한컴 HFT 글꼴 예외 범위)

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10155`와 `#10142`에 한국어 존댓말로 통합 PR 링크, merge SHA, 검증 요약(동해시 1쪽 99.5%+, 안양 1쪽 정상화)을 게시하고 원 PR을 종료한다.
