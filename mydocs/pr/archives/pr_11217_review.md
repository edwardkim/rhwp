# PR #11217 self-review — Native 화면 캐시 축출 원인 계측과 예산 유도 항목 상한(#11205 1라운드)

## 최종 판정

**승인(조건부)** — 출력 불변 증거(전 시나리오 RGBA 해시 147행 base와 전부 동일)와
전체 회귀·Native Skia 사전 검사 통과를 확인했다. 이 기록을 추가한 최종 trailing head의
required check와 mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md(4.3 + CI와 같은 Native Skia 사전 검사),
  review_only_fast_pass.md(A.0), post_merge.md
loaded documents: pr_review_workflow.md(3.2.1), pr_review/README.md,
  collaborator_self_merge.md, intake_and_review.md(2.7), local_validation.md(§952),
  review_only_fast_pass.md(A.0), post_merge.md(후속)
current head: code head (CI 절의 SHA) + 기록 trailing (작성 시점 참고)
~~~

## 접수 정보와 변경 범위

- [PR #11217](https://github.com/edwardkim/rhwp/pull/11217), edwardkim, `devel` 대상.
  Refs #11205(이슈 생성·assignee 지정 후 착수, 수행계획 승인 2026-12-31).
- 검증 base `1d9162a486`. PR 생성 직후 devel이 `32f5576018`(#11216 통합)로 전진 —
  merge-tree 무충돌이고 겹침은 `src/native_host/search.rs`뿐(우리 변경 파일과 비접촉),
  A.0대로 code head를 유지했다. 본 기록도 A.0 배치와 push 전 merge-tree 0을 따른다.
- 변경: `src/native_host/region_cache.rs`(원인 카운터 6종 + `EvictionCause`, 전체 쪽
  항목 상한을 예산 유도로), `tests/cases/issue_536_native_region_cache.rs`(LRU 계약
  테스트 2종, 머리 주석 갱신 기록). 커밋 6개(수행계획 → X1 → X3 → X5 → X6 fmt → 기록).
  조판·렌더링 수치의 의도적 변경 없음 — 캐시 계층은 픽셀 계약을 바꾸지 않는다
  (파일 머리 주석의 기존 계약 그대로).

## 조판 원칙 준수 검토(2.7)

조판 비접촉 변경이라 해당 축은 출력 불변 증거로 갈음하며, 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3: fmt·Clippy 3종·workspace 빌드·manifest `--base-ref 1d9162a486`·전체 회귀 16,634/16,634(43 skip) — `output/pr-review/11205/x5_gate.log`. 일반 Open PR | 충족 |
| Native 출력 경로 변경의 Skia 사전 검사 | 정본 §CI와 같은 Native Skia 사전 검사: bwrap 최소 글꼴 환경(노출 글꼴 `ttfs/opensource` 5개 확인), release-test `--features native-skia` 라이브러리 4묶음 3,857+15+165+2건, CI 목록 21개 통합 모듈 전부 ok, `issue_536_native_region_cache` **50건**(기존 48+신규 2 — 신규 테스트 실행 입증, 0건 실행 아님) — `skia_precheck.log` | 충족 |
| 구현 근거와 일반성 | 휴리스틱 수치 맞춤 아님 — X2 계측이 지배 원인(EntryCap)을 확정한 뒤의 최소 정책 변경이며, 기본 예산에서 역사적 상한 4를 보존(유도식의 바닥값)하고 상한 16으로 메타데이터 bound 목적을 유지. 모든 판정은 원인별 카운터로 재검증 가능 | 충족 |
| 출력 불변(핵심 증거) | X4: 전 시나리오(예산 3×순서 2×API 2 + 편람 13회 이동×2) 쪽별 RGBA 해시 147행 base와 전부 동일. 785쪽 export 해시 양 프로필 일치(안전망) | 충족 |
| 효과 입증 | 24 MiB 5쪽 재방문 적중 0→5(정순)·4→5(역순), 축출 0, 보유 17.8 MB(예산 내). 8 MiB·16 MiB·타일·편람 수치 불변 — 원장 `{base-x1,cand-x3}-*.tsv` | 충족 |
| 기준값 변경·회귀 추가·변경 | 시각 baseline 변경 없음. 새 테스트는 합성 LRU 계약(파일 머리 주석: 실물 시각 측정 비해당)이며 시각 선행 조건 비해당 | 충족 |
| fresh WASM | `native_host`는 Native 전용 경로(wasm32 비수집)라 비해당. wasm32 Clippy는 게이트에서 통과 | 비해당 |

## 검증 근거

- 커밋 단위: X1·X3 각각 clippy 무경고(원인 카운터는 X2 실측으로, 상한 유도는 X4
  재실측으로 각각 동작 검증). X5는 Skia 사전 검사에서 실행 입증.
- 전체 회귀: nextest release-test 16,634건 통과·43건 생략. 기본 게이트 nextest는
  native-skia cfg 테스트를 수집하지 않음(총 건수 불변이 신호)을 확인하고 사전 검사로
  보완 — 이 간극과 bwrap 함정 3건은 [수행계획 §6](../working/task_m100_11205_stage1.md)에 기록.

### 정확한 code head의 GitHub Actions

code head `cc34851140`. check-run 집계: 성공 28, 범위 외 skip 8, neutral 1(GHAS
CodeQL), 실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52858483099](https://github.com/edwardkim/rhwp/actions/runs/52858483099) | 완료 success. Lint(fmt, clippy, WASM check)·Native Skia tests·Archive A–E·Build & Test 집계 성공. |
| [CodeQL 52858483345](https://github.com/edwardkim/rhwp/actions/runs/52858483345) · [Proptest 52858483012](https://github.com/edwardkim/rhwp/actions/runs/52858483012) · [Adapter inter-diff 52858483042](https://github.com/edwardkim/rhwp/actions/runs/52858483042) | 완료 success. |
| CI Impact Policy Controller 52858483058 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성, 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 없음(0건)**.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
작업지시자의 병합 지시를 받은 뒤 head SHA·mergeable을 재확인해 병합한다. 병합 뒤
post_merge.md 7의 실행 순서를 따른다.
