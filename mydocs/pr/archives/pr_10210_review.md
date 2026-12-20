# PR #10210 검토 — seo-rii 님의 조판·글꼴 PR 3건 통합 (#10190·#10199·#10203)

## 최종 판정

**승인** — 통합 PR [#10210](https://github.com/edwardkim/rhwp/pull/10210)은 `seo-rii` 님의 조판·글꼴 PR 3건(`#10190`, `#10199`, `#10203`)을 `upstream/devel`(`eff4f9b5ee5b58f423649dd866a2682d7ddcf11f`) 위에 오래된 번호순으로 충돌 없이 체리픽 적용했다. 검토자와 통합 브랜치 작성자는 `postmelee`다(collaborator self-review).

- 코드 후보 `3ad62c9c1501da420127a91de7901f0086cf4ba7` 및 개별 검토 기록 3건을 포함한 제출 헤드 `75520e9e4c45f7496f4299bac33e186949da6478`에서 GitHub Full CI (`Build & Test`, `Canvas visual diff`, `CI Impact Policy` 등 40/40 체크)가 모두 `SUCCESS`로 완료되었고 최신 `upstream/devel`(`eb2ed2bebfd9`) 기준 `MERGEABLE/CLEAN`을 확인했다.
- **merge 전 조건**: 이 통합 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 일반 병합하고, 원 PR 3건의 리뷰 요청 정리·완료 코멘트 게시·종료를 수행한다.

## 통합 구성 및 개별 검토 기록

| 순서 | 원 PR | 원 head SHA | 통합 적용 SHA | 핵심 변경 | 개별 검토 기록 |
| ---: | --- | --- | --- | --- | --- |
| 1 | [#10190](https://github.com/edwardkim/rhwp/pull/10190) | `12a93a6aac39` | `5b46d62de3f5`..`29add44b2df0` | 농식품부 과제제안요구서의 저장 HWPX 표 시작 분할 컷·닫는 줄 상자(`ClosingLineBox`) 및 이어받기 조각 빈 본문 띠 제거 | [pr_10190_review.md](pr_10190_review.md) |
| 2 | [#10199](https://github.com/edwardkim/rhwp/pull/10199) | `d43497a17a7f` | `b88313e79e10`..`f18cb0cf4893` | 한컴 11+ 저장본(`hancom_save_major >= 11`) 한양신명조 HFT 삼각 글머리표(`‣`, `U+2023`)의 한컴바탕 대체 전진폭(`477/1024em`) 복원 | [pr_10199_review.md](pr_10199_review.md) |
| 3 | [#10203](https://github.com/edwardkim/rhwp/pull/10203) | `d5d8473752d8` | `bd4fa5a56342`..`3ad62c9c1501` | 치유농업 시행계획의 절대 높이 1×1 저장 HWPX 요약 표 본체 높이(`stored_hwpx_inline_row_height`) 보존 및 하단 괘선 복원 | [pr_10203_review.md](pr_10203_review.md) |

## 로컬 및 GitHub 검증 요약

- **로컬 검증** (코드 후보 `3ad62c9c1501`, macOS Apple Silicon, 공용 `target/pr-review`):
  - Rust lint·정책 검사 묶음(`fmt`, native/WASM32/workspace Clippy `-D warnings`, workspace build, `rust-test-suite-manifest.mjs --check`, `rust-unit-test-tiers.mjs --check`) 전부 통과.
  - 전체 `release-test` 통합 회귀(신규 sample 보안 검사 포함): **14,911 / 14,911 통과** (실패 0건, 246.06s).
  - CI 동일 Native Skia 사전 검사: `--lib` 4,035건 + 21개 통합 모듈 218건 = **4,253 / 4,253 통과** (0건 모듈 없음).
  - 행정업무운영 편람 HWPX Native 383쪽 게이트(`--handbook-gate`): **`passed`** (383/383쪽, 최저 **99.97%** [130쪽], 382쪽 **100.00%**, 정본 대비 하락 0건).
  - 기여자 공통 보호 검사(`visual_sweep_contributor.py`, 4문서 Native·fresh WASM): **8/8 `passed`** (하락 0건).
  - 원 PR 3건 대상 4문서 전 페이지(Native 105쪽 + fresh WASM 105쪽 = 210쪽) TSV 대조: **90% 미만 0쪽, `devel`(`eff4f9b5ee5b`) 대비 하락 0쪽**, 비변경 페이지 전수 `devel`과 PNG SHA-256 동일 확인.
- **GitHub Full CI** (헤드 `75520e9e4c45f7496f4299bac33e186949da6478`):
  - `Build & Test`: `SUCCESS` ([run 48753798260](https://github.com/edwardkim/rhwp/actions/runs/48753798260/job/149893766132))
  - `Canvas visual diff`: `SUCCESS` ([run 48753798703](https://github.com/edwardkim/rhwp/actions/runs/48753798703/job/149876037265))
  - `CI Impact Policy`: `SUCCESS` ([run 48760042751](https://github.com/edwardkim/rhwp/actions/runs/48760042751))

## 병합 후 원 PR 정리 계획

- 병합 후 최신 `upstream/devel`로 동기화 상태를 확인한다.
- 원 PR 3건(`#10190`, `#10199`, `#10203`)에서 `postmelee` 리뷰 요청을 제거해 pending 리뷰가 남지 않게 한 뒤, 한국어 존댓말로 통합 PR `#10210` 링크·merge SHA·검증 요약을 게시하고 종료한다.
