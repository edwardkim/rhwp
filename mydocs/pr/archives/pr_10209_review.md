# PR #10209 리뷰 — 공개기관 한컴 인쇄 회귀 표본 추가

## 최종 판정

**승인** — 공공누리 제1유형 공개기관 HWP/HWPX 표본 6건(23쪽) 및 한컴 2020 Print 기준 PDF·영수증(`print_receipt_index.json` 8/8 통과), `oracle_page_count`(17/17 통과)·`ir_field_sweep`(4/4 통과)·신규 표본 보안 검사(`security_corpus_regression` 6/6 통과), 6문서 Native/fresh WASM 시각 증적(전쪽 90% 이상) 및 최신 `devel` 동기화 헤드(`e1db2310a586`)의 GitHub Full CI(39/39 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/visual_fixture_evidence.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: e1db2310a586878db05c979c27c8d99d1fe59eb3 (원 head: 6d228685261517c3610506280ef62b7c9acd4311 + 최신 devel 동기화)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10209](https://github.com/edwardkim/rhwp/pull/10209) / `seo-rii` / `devel` (`af9bb75266a2`, `e1db2310a586`에서 `817718b8ab3f` 병합) |
| 원 head · 보정 내용 | `6d2286852615` → `e1db2310a586` (`tools/oracle_public/print_receipt_index.json` 후행 추가 항목 충돌 해소 병합) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 동기화 헤드 CI | `Build & Test`·`Canvas visual diff`·`Check registered Print receipts`·`CI Impact Policy` 등 39/39 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `samples/{hwp,hwpx}/korean-public-institutions/*`, `pdf/{hwp,hwpx}/korean-public-institutions/*`: 방송미디어통신위원회(2쪽), 성평등가족부(4쪽), 국립농업과학원(4쪽), 국립수산과학원(4쪽), 서울남부교육지원청(3쪽), 서울서부교육지원청(6쪽) 등 공공누리 제1유형 공개 원본 3건·`Scripts` 스트림만 제거한 HWP 3건과 Windows 한컴오피스 2020(`11.0.0.9172`) `Hancom PDF` 1-up 기준 PDF 23쪽을 추가했다.
- `tools/oracle_public/print_receipt_index.json`, `mydocs/pr/assets/public-institution-print-fixtures/print-receipts.json`: 6건의 인쇄 영수증을 `cases-v1` 형식으로 등록했다.
- `tests/fixtures/oracle_page_count_baseline.tsv`, `tests/fixtures/ir_field_sweep_baseline.tsv`: 6건 쪽수 원장(2·4·4·4·3·6쪽 일치)과 HWPX 3건의 `raw_header_extra` 초기 기준값 7행을 등록했다(기존 표본 증가 0건).

## 시각 증적 및 로컬 재검증 요약

- **시각 증적 직접 확인**:
  - 6문서 23쪽 전쪽 Native 최저 **97.06%**(서부교육지원청 6쪽, 미설치 글꼴 Noto 대체 획 차이) ~ **99.97%**, fresh WASM 최저 **95.29%** ~ **99.95%** (90% 미만 0쪽).
  - `kmcc-meeting-results-2026/native-p002-review.png`(`99.04%`), `seoul-west-delegation-rules-2023-script-free/native-p001-review.png`(`97.20%`) 직접 판독으로 문단 줄바꿈·쪽 번호·표지 가로선·기관 표장 배치 일치를 확인했다.
- **로컬 재검증** (`e1db2310a586`, macOS Apple Silicon):
  - `python3 -m unittest tools/oracle_public/tests/test_print_receipt_index.py`: **8 / 8 통과**.
  - `oracle_page_count_baseline` **17 / 17 통과**, `security_corpus_regression`(신규 표본 6건) **6 / 6 통과**, `ir_field_sweep_baseline` **4 / 4 통과**.
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`f62d3f3e695e`), `rust-test-suite-manifest.mjs --check` 통과.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 `#10209`에 한국어 존댓말로 병합 완료 코멘트(동기화·검증 요약 및 merge SHA 포함)를 게시한다.
