# PR #11243 self-review — 일반 편집기 쪽 화면 캐시: 실측 규명과 키 연속 보존(#11238)

## 최종 판정

**승인(조건부)** — 출력 불변 증거(재사용 표면 = 강제 재그리기 RGBA 동일)와 효과
(재그리기 5→3회), rhwp-studio 범위 게이트 통과를 확인했다. 이 기록을 추가한 최종
trailing head의 required check와 mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md(범위표: rhwp-studio만 변경),
  review_only_fast_pass.md(A.0), post_merge.md
loaded documents: pr_review_workflow.md(3.2.1), pr_review/README.md,
  collaborator_self_merge.md, intake_and_review.md(2.7), local_validation.md,
  review_only_fast_pass.md(A.0), post_merge.md(후속), e2e-cdp.md(실측 수단)
current head: code head (CI 절의 SHA) + 기록 trailing (작성 시점 참고)
~~~

## 접수 정보와 변경 범위

- [PR #11243](https://github.com/edwardkim/rhwp/pull/11243), edwardkim, `devel` 대상.
  Refs #11238(이슈·assignee·수행계획 §6 승인, V2′ 선회 재승인 2026-12-31).
- 검증 base `d30c1f2120`(#11236 문서 반영 포함 devel 선두). push 시점 devel 전진 없음.
- 변경: `canvas-view.ts` 1파일(코드) + 작업 기록. 커밋 5개(계획 → 판정 기록 →
  §6 계획 → V2′ → §7 기록). Rust/WASM 비접촉.

## 조판 원칙 준수 검토(2.7)

조판·paint 코드 비접촉(그리기 생략 판정만 변경)이며 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 범위표: `tsc --noEmit`, `npm test` 3,141/3,141, CDP e2e 전부 PASS. 일반 Open PR | 충족 |
| 구현 근거와 일반성 | 휴리스틱 아님 — 보존 조건은 "화면 결정 인자 전수 불변의 증명"(WASM 문서·글꼴 세대 + 배율·DPR·뷰포트 + decisionKey의 비세대 성분 동일 + 전 표면 완성)이고, V1 실측이 그 성립(해당 흐름에서 WASM 세대 불변)을 먼저 입증했다. 원안(delta 소비)은 V1에서 delta full로 **기각**하고 더 좁은 V2′로 재승인받아 선회 | 충족 |
| 측정 우선과 판정 분리 | §5: 예산 무죄·그림 미완성 보호는 올바른 설계로 판정해 개선하지 않음(출력 안전 우선). 개선은 "화면이 같은데 키만 깨지는" 한 지점에 한정 | 충족 |
| 출력 불변(핵심 증거) | 재사용 표면과 강제 재그리기(배율 왕복)의 RGBA SHA-256 동일. 첫 비교 FAIL은 그림 재렌더 완료 전 digest의 측정 결함으로 판명(소화 대기 후 firstEqual까지 참) — 결함·측정 오류를 구분해 §7 기록 | 충족 |
| 반례 검증 | 배율 변경 → 보존 거부·재그리기·픽셀 상이(e2e). 문서·글꼴 세대·미완성 표면·뷰포트 등은 기존 issue-10356 경계 suite 15종이 보호 — 그 `image` 경계가 최초 전체 실행에서 본 변경의 과관용을 실제 검출했고, 표면 완성 가드를 추가해 **기존 계약을 존중**하는 쪽으로 교정(3,141 전부 통과) | 충족 |
| 기존 검사의 기대값 재검토 | issue-10356 계약은 정당한 보호로 판정해 유지하고 구현을 교정했다(기대값 완화 없음) | 충족 |
| Visual Sweep | 조판 비접촉 — 픽셀 SHA 동일성 검증으로 갈음 | 비해당 |

## 검증 근거

- 효과(워밍업 없는 7이동): 재그리기 5→3회, 인접 왕복 0회. 잔여 2회는 첫 방문·보호 경로.
- e2e 스크립트·보고서 7종(z1·z2·z2c·z2e·v1·v34) `output/pr-review/11238/` 보존,
  수치는 작업 기록 §5~§7과 PR 본문에 수록.

### 정확한 code head의 GitHub Actions

code head `774f8f5c15`(검토 보정 반영). check-run 집계: 성공 16, 범위 외 skip 23
(TS 전용), neutral 1(GHAS CodeQL), 실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52928833997](https://github.com/edwardkim/rhwp/actions/runs/52928833997) | 완료 success. frontend(tsc·테스트) 축 성공, Rust 축은 범위 외 skip. |
| [CodeQL 52928833970](https://github.com/edwardkim/rhwp/actions/runs/52928833970) · [Render Diff 52928833873](https://github.com/edwardkim/rhwp/actions/runs/52928833873) · [Proptest 52928833994](https://github.com/edwardkim/rhwp/actions/runs/52928833994) · [Adapter inter-diff 52928833889](https://github.com/edwardkim/rhwp/actions/runs/52928833889) | 완료 success. |
| CI Impact Policy Controller 52928832092 · Cancel stale PR runs 52928830817 | startup_failure — push 시각 이벤트 경합(비필수, 동명 run 성공 별도 존재, 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함)가 **중요 지적 2건**을 검출했고, 둘 다 실제 구멍으로
인정해 `774f8f5c15`로 보정했다(검토가 제 역할을 한 사례 — issue-10356 경계 검출에
이어 이 라운드 두 번째).

- **metrics 폴백 보존**: `prepareCanvasMetrics` 실패 폴백은 `invalidateCanvasMetrics()`
  가 글꼴 세대를 올리지 않아, 구 metrics로 그린 표면이 보존 가드를 통과할 수 있었다
  → `metricsIntact` opt-in 파라미터로 정상 경로(`!metricsChanged`)만 보존 허용,
  폴백·기타 호출처는 기본값 false로 금지.
- **effective backend 교차**: decisionKey의 `request:` 성분은 요청 backend라
  auto 고정(canvas2d)·복귀(CanvasKit)를 구분하지 못해, canvas2d 번들이 CanvasKit
  시대를 생존하고 축출 시 2d 컨텍스트 canvas가 공용 pool로 유입될 수 있었다
  → 보존을 selection·pageRenderer의 effective backend가 **모두 canvas2d**인 경우로
  한정(screenRevision 캡처 조건과도 일치).

보정 후 효과(재그리기 5→3)·반례 3종·픽셀 동일성·전체 3,141건 유지 재확인.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
작업지시자의 병합 지시를 받은 뒤 head SHA·mergeable을 재확인해 병합한다. 병합 뒤
post_merge.md 7의 실행 순서를 따른다.
