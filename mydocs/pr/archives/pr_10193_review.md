# PR #10193 리뷰 — 맑은 고딕 원형 연산자의 한컴 인쇄 전진폭 보존

## 최종 판정

**승인** — 원 PR head `afb0a0a0e08f`가 주장 범위(맑은 고딕 결측 원형 연산자 `U+2218` `∘`의 한컴 인쇄 공급 글꼴 `HCR Dotum` 전진폭 연결 및 치유농업 시행계획 33쪽·별도 대조 문서 1쪽 검증)의 구현, 시각 증적, 로컬 집중 회귀·보안 검사 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `seo-rii/rhwp`의 `fix/malgun-ring-operator-print`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태, 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: afb0a0a0e08f13434b8eea4ff9ff991b54774376
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10193](https://github.com/edwardkim/rhwp/pull/10193) / `seo-rii` / `devel` (`3e53eba9f0a6`) |
| 원 head · branch | `afb0a0a0e08f` (`seo-rii:fix/malgun-ring-operator-print`, `maintainerCanModify=true`) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 60파일 (+1096/-0, 코드·회귀 2파일), 4커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 32/32 `SUCCESS` |

## 변경과 검토 범위

- `src/renderer/font_metrics_data.rs`: `verified_missing_glyph_supplier`에 `("Malgun Gothic", 2048, _, false, '\u{2218}') => Some("HCR Dotum")`을 추가해 보통·굵은 맑은 고딕에서 결측인 `U+2218`(`∘`)에 한컴 2020 Print가 공급하는 함초롬돋움(`970/1000em`) 전진폭과 원본 장평을 공통 측정·배치 경로에서 적용한다. 일반 원(`○`)·불릿(`•`)·점 연산자(`∙`)의 폭은 유지한다.
- `tests/cases/qualified_typography_print_positions.rs`, `samples/hwpx/care-farming/ring-advance.hwpx`, `pdf/hwpx/care-farming/ring-advance-2020.pdf`: 원본 33쪽의 53개 `∘` 및 첫 `∘34` 전진(12.16px ±1.0px) 회귀와 5행 대조 인쇄 입력·기준 PDF를 추가했다.

## 조판 원칙 준수 검토

- **공통 로직·측정/배치 일관성**: `verified_missing_glyph_supplier` 단일 결측 공급 표에서 수정되어 레이아웃 줄 나눔과 Native Skia·fresh WASM `TextRun` 원점이 동일한 전진폭을 소비한다. 샘플 전용 분기나 좌표 clamp가 없다. (충족)
- **시각 증적과 확대 판독**:
  - 치유농업 시행계획(`samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx`, 37/37쪽, 한컴 2020 `11.0.0.9172` Print): 33쪽 Native `93.21% → 99.96%` / fresh WASM `93.46% → 99.96%`, 전쪽 최저 Native **95.68%**(26쪽, `<90=0`) / fresh WASM **96.65%**(1쪽, `<90=0`), 나머지 36쪽 출력 해시 불변(`devel` 대비 하락 0쪽).
  - 대조 인쇄(`samples/hwpx/care-farming/ring-advance.hwpx`, 1/1쪽): Native **98.43%** / fresh WASM **99.32%**.
  - `native-after-p033-review.png`, `wasm-after-p033-review.png`, `native-probe-p001-review.png`, `wasm-probe-p001-review.png` 직접 판독 완료(표 내 53개 `∘` 뒤 숫자·본문 정렬 및 대조군 `○`·`•`·`∙` 위치 일치, 라벨 깨짐 없음).
  - 행정업무운영 편람 Native 383쪽 최저 **99.97%**(하락 0쪽), 기여자 공통 보호 4문서 8/8 **100.00%**. (충족)
- **로컬·CI 검증**: `git merge-tree --write-tree upstream/devel HEAD`·`git diff --check`·`rust-test-suite-manifest.mjs --check` 통과, 집중 회귀 `qualified_typography_print_positions` **5/5 PASS**(`0.133s`), 신규 sample 보안 검사(`RHWP_SECURITY_SWEEP_SAMPLES_JSON='["samples/hwpx/care-farming/ring-advance.hwpx"]'` `security_corpus_regression`) **6/6 PASS**, 원 head `afb0a0a0e08f` GitHub Full CI 32/32 `SUCCESS` (`local_validation.md` 4.3.0 재사용 조건 충족). (충족)

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10193`에 한국어 존댓말로 감사 인사, merge SHA, 33쪽 `93.21/93.46% → 99.96%` 및 집중 회귀·보안 검사 통과 요약을 게시한다.
