---
kind: pr-review
status: archived
canonical: mydocs/manual/pr_review/intake_and_review.md
last_verified: 2026-12-12
---

# PR #10228 리뷰 — 치유농업 시행계획 한양중고딕 위첨자 자간과 휴먼명조 한 점 리더 전진폭 보정

## 최종 판정

**승인** — 원 코드 head `571133d2e9c61d01957701fcf645b7eee39e1540` 기준 로컬 회귀·매니페스트 검증(11/11 PASS), 전쪽 TSV 및 대표 PNG 확대 판독, Full CI 통과를 확인했습니다. 리뷰 문서 trailing commit 반영 후 fast-pass CI 통과를 확인하고 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR·작성자·base | `#10228` / `seo-rii` / `devel` (`ec24089d7a36910cf952d6729e1d3dbad2ca4766`) |
| 원 head·검토 후보 | 원 코드 head `571133d2e9c61d01957701fcf645b7eee39e1540` / trailing 문서 추가 후보 |
| 관련 이슈 | `Refs #9695` |
| reviewer·작성 시점 상태 | `postmelee` / Open · `MERGEABLE` · Full CI `SUCCESS` ([CI run 48905352335](https://github.com/edwardkim/rhwp/actions/runs/48905352335), [CI Impact Policy 48909373730](https://github.com/edwardkim/rhwp/actions/runs/48909373730)) |

## 변경과 검토 범위

1. **한양중고딕 HFT 위첨자 자간 실제 첨자 크기 환산 (`src/renderer/layout/text_measurement.rs`)**:
   - 한양중고딕 HFT 위첨자 run에서 자간(`char_spacing`)을 기본 글자 크기가 아닌 실제 첨자 축소 크기 기준으로 환산해 치유농업 시행계획(`care-farming-plan-2023`, 6쪽 등) 각주·단위 위첨자의 누적 전진폭 과대 계산을 해소함.
   - 일반 본문 run과 비첨자 경로에는 영향을 주지 않으며 측정·실제 배치 경로가 동일한 `text_measurement` 전진폭 결과를 공유함.
2. **휴먼명조 TrueType 결측 한 점 리더(`U+2024`)의 한컴바탕 인쇄 공급자 전진폭 적용 (`src/renderer/font_metrics_data.rs`, `src/renderer/layout/text_measurement.rs`)**:
   - 휴먼명조 TrueType에 글리프가 결측된 `U+2024`에 대해 한컴 데스크톱 인쇄 대체 공급자인 한컴바탕(`Haansoft Batang`) 기준 `178/1024em` 전진폭을 적용해 26쪽 등 항목 구분 리더 뒤 줄 나눔과 글자 위치를 정합시킴.
   - 명시 글리프 보유 글꼴 체인과 한양신명조 HFT 전각 계약을 분리 보존함.

## 검증 입력과 결과

- **리베이스 여부**: 비해당 (원 base `ec24089d7a36` 및 최신 `upstream/devel` `eb7973b0e58e`와 `git merge-tree --write-tree` 무충돌 병합 확인, 직전 `#10225`의 `text_measurement.rs` 변경과도 겹치지 않는 독립 분기임을 확인).
- **매니페스트·단위 계층 및 집중 회귀 검증 (`571133d2e9c6`)**:
  - `node scripts/rust-test-suite-manifest.mjs --check --base-ref ec24089d7a36`: PASS
  - `node scripts/rust-unit-test-tiers.mjs --check --base-ref ec24089d7a36`: PASS
  - `CARGO_TARGET_DIR=target/pr-review cargo nextest run --locked --cargo-profile release-test --test regression_suite_001 -E 'test(issue_7737_decree_superscript_flow)'`: 5/5 PASS
  - `CARGO_TARGET_DIR=target/pr-review cargo nextest run --locked --cargo-profile release-test --test regression_suite_028 -E 'test(qualified_typography_print_positions)'`: 6/6 PASS
- **전쪽 TSV 및 정본 대조 (`mydocs/pr/assets/issue_9695_care_farming_font_advances/`)**:
  - `care-farming-plan-2023` (37쪽, 데스크톱 한컴 `Hancom PDF` 인쇄 기준본 대조):
    - **Native**: 37쪽 전쪽 `98.38%`~`100.00%` (`90%` 미만 0쪽, `devel` 대비 하락 0쪽). 6쪽 `97.71% → 99.06%`(`+1.35%p`), 26쪽 `95.68% → 99.13%`(`+3.45%p`) 개선.
    - **fresh WASM**: 37쪽 중 36쪽 `99.18%`~`100.00%`, 1쪽(표지 미공급 제목 글꼴 획 두께 차이, `devel` `96.65%`와 동일) `96.65%` (`90%` 미만 0쪽, `devel` 대비 하락 0쪽). 6쪽 `98.38% → 99.70%`(`+1.32%p`) 개선.
  - 행정업무운영 편람 HWPX Native 383쪽(`handbook-candidate-native-silhouette.tsv`): 383쪽 전쪽 `100.00%`, 하락 0쪽.
  - 보조 대조군(`contributor/{angle-2400,latin-only,picture-crop,shape-group}-{native,wasm}-silhouette.tsv`): 전 항목 `100.00%`.

## 시각 증적과 남은 차이

- `mydocs/pr/assets/issue_9695_care_farming_font_advances/care-farming-p006-native-review.png` (`99.06%`) 및 `care-farming-p006-wasm-review.png` (`99.70%`): 한양중고딕 위첨자 뒤 이어지는 본문 글자 간격과 줄 끝 정렬이 한컴 인쇄 PDF와 일치함을 확대 판독으로 확인.
- `mydocs/pr/assets/issue_9695_care_farming_font_advances/care-farming-p026-native-review.png` (`99.13%`) 및 `care-farming-p026-wasm-review.png` (`99.87%`): 휴먼명조 문단의 `U+2024` 뒤 항목 텍스트 시작 위치와 줄 바꿈이 한컴 인쇄 PDF와 일치함을 확인.
- `mydocs/pr/assets/issue_9695_care_farming_font_advances/care-farming-p001-wasm-review.png` (`96.65%`): 표지 제목 전용 글꼴 미공급에 따른 획 두께 차이만 존재하며 줄 나눔·구분선·날짜·기관 로고 배치는 기준 PDF와 일치하고 `devel` 대비 변동 없음(`0.00%p`).

## Merge 후 contributor PR comment 계획

- 병합 완료 후 최종 merge commit SHA와 핵심 보정 내용을 정리한 감사 인사 코멘트 초안을 작업지시자 확인 후 UTF-8 `--body-file`로 게시하고 API로 재조회한다.
