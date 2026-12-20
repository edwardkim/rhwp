# PR #10199 리뷰 — 한컴 11+ HFT 삼각 글머리표 대체 글리프 전진폭 복원

## 최종 판정

**승인** — 통합 브랜치 `review/integration-20261211-seo-rii-layout`(코드 후보 `3ad62c9c1501`)에 체리픽 적용(`b88313e79e10`..`f18cb0cf4893`)한 변경이 주장 범위, Rust lint·전체 `release-test`·Native Skia 사전 검사·편람 383쪽·기여자 공통 보호 검사·대상 문서 시각 검증을 모두 충족한다.

- **merge 전 조건**: 통합 PR 생성 후 최신 head의 GitHub Full CI 통과, 통합 PR 검토·오늘할일 trailing commit 확인, 작업지시자의 push·PR 생성·merge 승인.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, multi_pr_update_branch.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/multi_pr_update_branch.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: d43497a17a7fb99acee8f64bdfc170ec1747ec0a (통합 적용 SHA: b88313e79e10..f18cb0cf4893, 통합 코드 후보: 3ad62c9c1501)
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10199](https://github.com/edwardkim/rhwp/pull/10199) / `seo-rii` / `devel` (`0e3468cf6d98`) |
| 원 head · 체리픽 순서 | `d43497a17a7f` (5커밋) / 통합 2번 (`b88313e79e10`..`f18cb0cf4893`, 충돌 없음) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 34/34 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/model/provenance.rs`, `src/document_core/commands/document.rs`, `src/parser/{mod.rs,hwpx/mod.rs,hml/adapter.rs}`: `SourceProvenance::hancom_save_major: Option<u32>`를 기록하고 확인 불가 시 추정하지 않는다(`None`).
- `src/renderer/{mod.rs,style_resolver.rs,style_resolver/resolved.rs,layout/text_measurement.rs}`: 저장 주 버전이 한컴 11 이상(`major >= 11`)이고 원본 글꼴 프로그램을 직접 공급하지 않은 한양신명조 HFT 슬롯의 `U+2023`(`‣`)에 한컴 2020·2024 Print가 공급하는 한컴바탕(`Haansoft Batang`, `477/1024em`) 전진폭과 원본 장평·자간을 적용한다. 표시용 `glyphFallbacks`가 지정된 Native에서도 fresh WASM과 동일한 조판 전진폭을 유지하며, 구형 저장본(`#9833` 609쪽 보고서 274쪽 11.36px 전각)은 기존 전각 계약을 보존한다.
- `tests/cases/hft_triangular_bullet_advance.rs`, `tests/fixtures/hft-triangular-bullet/modern.hwpx`, `pdf/hft-triangular-bullet/modern-2020.pdf`, `pdf/hwpx/crop-protection/rda-pest-scouting-manual-2025-hwpx-2024.pdf`: 16문단·32개 기호 조합 합성 대조군, 표시용 대체 글꼴 일관성, `#9833` 609쪽 구형 보호 회귀 3건을 추가했다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 통합 후보 `3ad62c9c1501`에서 Rust lint·unit-tier 정책 전체, `release-test` 14,911/14,911, Native Skia 4,253/4,253, 편람 383쪽(`passed`), 공통 보호 8/8(`passed`) 통과 | 충족 |
| 기존 이슈·해결 PR 선행 분석 | `#9833` 구형 전각 보호(`7a59ac3f064`)와 `#10176`(`0e3468cf6d98`) 예찰방제 매뉴얼 기반을 추적해 버전 경계를 `hancom_save_major >= 11`로 분리 | 충족 |
| 구현 근거와 일반성 | 한컴 2020(`11.0.0.9172`)·2024(`13.0.0.4225`) 독립 Print의 한컴바탕 `465/1000em` 실측과 16문단 조합 대조군에 근거, 원본 글꼴 직접 공급 시 해당 프로그램 유지 | 충족 |
| 측정·배치·백엔드 일관성 | `measure_scalar_advance` 공통 경로에서 Native(표시용 fallback 포함)와 fresh WASM이 동일한 전진폭 소비 | 충족 |
| 회귀 추가 선행 조건 및 확대 판독 | `modern.hwpx` Native 99.71% / WASM 100.00%, 예찰 매뉴얼 38쪽 전쪽 90% 이상(원 PR Linux WASM 23쪽 89.92%는 `HY헤드라인M` 정식 `p23-font-evidence.json` 확인, 로컬 macOS WASM 23쪽 91.60%), `original-native-review.png`·`calibration-native-review.png` 직접 판독 완료 | 충족 |

## 통합 후보 시각 검증 및 원 PR TSV 대조 (`3ad62c9c1501` vs `devel` `eff4f9b5ee5b`)

- `tests/fixtures/hft-triangular-bullet/modern.hwpx` (1/1쪽): Native `77.38% → 99.71%`, fresh WASM `75.25% → 100.00%`.
- `samples/hwpx/crop-protection/rda-pest-scouting-manual-2025.hwpx` (38/38쪽):
  - **Native**: 최저 **93.27%**(23쪽, `<90=0`), 10쪽 `95.61% → 98.16%`, 나머지 37쪽은 `devel`과 PNG SHA-256 100% 일치(`devel` 대비 하락 0쪽).
  - **fresh WASM**: 최저 **91.60%**(23쪽, `<90=0`), 10쪽 `95.01% → 98.07%`, 나머지 37쪽은 `devel`과 PNG SHA-256 100% 일치(`devel` 대비 하락 0쪽).
  - **원 PR 제출 TSV 대조**: 10쪽 외의 모든 쪽이 `devel`과 PNG 바이트 동일하여 타 통합 PR(`#10190`·`#10203`)과의 간섭 및 후퇴가 없음을 확인했다(원 PR Linux TSV와의 미세 수치 차이는 호스트 시스템 글꼴 차이에 기인).

## Merge 후 contributor PR comment 계획

통합 PR 병합 후 `#10199`에 한국어 존댓말로 통합 PR 링크·merge SHA·예찰방제 매뉴얼 10쪽 및 16행 대조군 검증 요약을 게시하고 리뷰 요청을 제거한 뒤 원 PR을 종료한다.
