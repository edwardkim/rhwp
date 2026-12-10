# PR #10173 검토 — planet6897 님의 조판·글꼴 PR 5건 통합 (#10132·#10141·#10152·#10155·#10165)

## 최종 판정

**승인** — 통합 PR [#10173](https://github.com/edwardkim/rhwp/pull/10173)은 `planet6897` 님의 조판·글꼴 PR 5건을 최신 `upstream/devel`(`3e53eba9f0`) 위에 오래된 번호순으로 충돌 없이 체리픽 적용했다. 검토자와 통합 브랜치 작성자는 `postmelee`다(collaborator self-review).

- 코드 후보 `e481186c18884bf1208edbc8cd564c39f8b15742`(개별 검토 기록 5건 포함)에서 GitHub Full CI (`Build & Test`, `Canvas visual diff`, `CI Impact Policy`)가 모두 `SUCCESS`로 완료되었다.
- **merge 전 조건**: 이 통합 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 일반 병합하고, 원 PR 5건의 리뷰 요청 정리·완료 코멘트 게시·종료를 수행한다.

## 통합 구성 및 개별 검토 기록

| 순서 | 원 PR | 원 head SHA | 통합 적용 SHA | 관련 이슈 | 개별 검토 기록 |
| ---: | --- | --- | --- | --- | --- |
| 1 | [#10132](https://github.com/edwardkim/rhwp/pull/10132) | `98d407edc5e8` | `3465b8c09b38` | [#10127](https://github.com/edwardkim/rhwp/issues/10127) | [pr_10132_review.md](pr_10132_review.md) |
| 2 | [#10141](https://github.com/edwardkim/rhwp/pull/10141) | `36d03a42159e` | `7c993fe28db8`..`04413254e074` | [#10129](https://github.com/edwardkim/rhwp/issues/10129) | [pr_10141_review.md](pr_10141_review.md) |
| 3 | [#10152](https://github.com/edwardkim/rhwp/pull/10152) | `fc6123cb97b6` | `ad9a213cd10e`..`a3e7a12d5e8a` | [#10151](https://github.com/edwardkim/rhwp/issues/10151) | [pr_10152_review.md](pr_10152_review.md) |
| 4 | [#10155](https://github.com/edwardkim/rhwp/pull/10155) | `838c42615730` | `a297338f8068`..`7d65fec59a94` | [#10142](https://github.com/edwardkim/rhwp/issues/10142) | [pr_10155_review.md](pr_10155_review.md) |
| 5 | [#10165](https://github.com/edwardkim/rhwp/pull/10165) | `c49fb0e44ddb` | `a8e272852608`..`9ef2476b7524` | [#10157](https://github.com/edwardkim/rhwp/issues/10157) | [pr_10165_review.md](pr_10165_review.md) |

## 로컬 및 GitHub 검증 요약

- **로컬 검증** (코드 후보 `9ef2476b7524`, macOS Apple Silicon, 공용 `target/pr-review`):
  - Rust lint 묶음(`fmt`, native/WASM32/workspace Clippy `-D warnings`, workspace build, suite manifest `--check`) 전부 통과.
  - 전체 `release-test` 통합 회귀: **14,874 / 14,874 통과** (실패 0건).
  - CI 동일 Native Skia 사전 검사: `--lib` 4,035건 + 21개 통합 모듈 218건 = **4,253 / 4,253 통과** (0건 모듈 없음).
  - 행정업무운영 편람 HWPX Native 383쪽 게이트(`--handbook-gate`): **`passed`** (383/383쪽, 최저 99.97%, 368쪽 100.00%, 정본 대비 하락 0건).
  - 기여자 공통 보호 검사(`visual_sweep_contributor.py`, 4문서 Native·fresh WASM): **8/8 `passed`** (전부 100.00%, 하락 0건).
  - 원 PR 5건 대상 문서 Native/fresh WASM 재검증 완료 (상세 수치는 각 개별 검토 기록에 기재).
- **GitHub Full CI** (코드 헤드 `e481186c1888`):
  - `Build & Test`: `SUCCESS`
  - `Canvas visual diff`: `SUCCESS` (1차 실행의 일시적 `binaryen` 다운로드 실패 후 실패 job 재실행 통과)
  - `CI Impact Policy`: `SUCCESS`

## 병합 후 원 PR·이슈 정리 계획

- 병합 후 최신 `upstream/devel`로 로컬 `devel`을 동기화한다.
- 원 PR 5건(`#10132`, `#10141`, `#10152`, `#10155`, `#10165`)에 한국어 존댓말로 통합 PR `#10173` 링크·merge SHA·검증 요약을 게시하고 리뷰 요청을 제거한 뒤 종료한다.
- 관련 이슈 5건(`#10127`, `#10129`, `#10151`, `#10142`, `#10157`)의 종료 상태를 확인한다.
