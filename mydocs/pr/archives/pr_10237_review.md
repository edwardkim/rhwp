# PR #10237 리뷰 — 공개기관 HWPX 28건과 한컴 인쇄본 119쪽 추가

## 최종 판정

**승인** — 공공누리 제1유형 공개기관 10곳의 HWPX 표본 28건(표 230개)과 한컴 2020/2024 Print 기준 PDF 119쪽·영수증(`test_print_receipt_index.py` 통과), `oracle_page_count_baseline`(17/17 통과)·`ir_field_sweep_baseline`(4/4 통과)·신규 표본 28건 보안 검사(`security_corpus_regression` 6/6 통과), 전쪽 시각 증적(최저 Native `98.03%`·fresh WASM `98.64%`) 및 원 PR Full CI(38/38 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/visual_fixture_evidence.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 0d54d5b5c3ea4d6652491b41e947119069bc1c81
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10237](https://github.com/edwardkim/rhwp/pull/10237) / `seo-rii` / `devel` (`79a41d31a336`) |
| 원 head · 커밋 수 | `0d54d5b5c3ea4d6652491b41e947119069bc1c81` |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`Check registered Print receipts`·`CI Impact Policy` 등 38/38 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `samples/hwpx/korean-public-institutions/*` (28건), `pdf/hwpx/korean-public-institutions/*` (28건, 총 119쪽): 정부·지자체 10건(46쪽), 교육기관 7건(35쪽), 연구기관 11건(38쪽)의 공공누리 제1유형 HWPX 원본과 Windows 한컴오피스 2020(`11.0.0.9172`, 24건)·2024(`13.0.0.4225`, 4건) `Hancom PDF` 1-up 기준 PDF를 등록했다.
- `tools/oracle_public/print_receipt_index.json`, `mydocs/pr/assets/institution-print-expansion/print-receipts.json`: 28건 인쇄 영수증을 `cases-v1` 형식으로 등록했다.
- `tests/fixtures/{oracle_page_count_baseline,ir_field_sweep_baseline,text_overlap_baseline}.tsv`: 28건 쪽수 원장, 신규 HWPX `raw_header_extra` 초기 기준값 72행, 원본 자체 자동 쪽 번호와 꼬리말 번호가 한컴 인쇄본에서도 겹치는 `mogef-gender-budget-forum-2026.hwpx` 4건만 등록했다(기존 문서 허용치 변경 0건, 엔진·렌더러 코드 변경 0건).

## 시각 증적 및 로컬 재검증 요약

- **시각 증적 직접 확인**:
  - 28문서 119쪽 전쪽 기준 PDF와 쪽수 100% 일치, Native 최저 **98.03%**(구미시 공고문 1쪽), fresh WASM 최저 **98.64%**(행안부 임팩트 어워드 2쪽) — 전쪽 98% 이상.
  - `gumi-public-work-notice-2026/native-p010-review.png`(`99.93%`), `moe-high-tech-colleges-2026/native-p004-review.png`(`99.92%`) 직접 판독으로 가로 모집 표 및 다단 병합 표 테두리·줄바꿈 일치를 확인했다.
- **로컬 재검증** (`0d54d5b5c3ea`, macOS Apple Silicon):
  - `python3 -m unittest tools/oracle_public/tests/test_print_receipt_index.py` 통과.
  - `security_corpus_regression`(신규 표본 28건 전수 지정) **6 / 6 통과**, `oracle_page_count_baseline` **17 / 17 통과**, `ir_field_sweep_baseline` **4 / 4 통과**.
  - `git diff --check`, `git diff --check upstream/devel...HEAD`, `git merge-tree --write-tree upstream/devel HEAD`, `rust-test-suite-manifest.mjs --check` 통과.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후, 작업지시자 확인을 거친 감사 코멘트를 `#10237`에 게시한다.
