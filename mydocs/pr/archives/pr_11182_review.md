# PR #11182 self-review — layout_partial_table_resolved 판정 묶음 추출(3단계 3C)

## 최종 판정

**승인(조건부)** — 동작 보존 증거(양 프로필 785쪽 SVG 해시 전부 일치)와 전체 회귀
16,610건 통과를 확인했다. 이 기록을 추가한 최종 trailing head의 required check와
mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md,
  review_only_fast_pass.md(A.0), post_merge.md
loaded documents: pr_review_workflow.md(3.2.1), pr_review/README.md,
  collaborator_self_merge.md, intake_and_review.md(2.7), review_only_fast_pass.md(A.0),
  local_validation.md(4.3 적용), post_merge.md(후속)
current head: code head (CI 절의 SHA) + 기록 trailing (작성 시점 참고)
~~~

## 접수 정보와 변경 범위

- [PR #11182](https://github.com/edwardkim/rhwp/pull/11182), edwardkim, `devel` 대상.
  Refs #11046(#11168 후속). 작업지시자 승인·병합 지시: 2026-12-30.
- 검증 base `d78be20395`(#11168 병합 반영). 작업 중 전진한 devel `4eecc36cee`(#11179)
  와 코드 비겹침·merge-tree 무충돌 — A.0에 따라 code head를 유지했고, 본 기록도
  A.0대로 devel 미접촉 경계에 배치하고 push 전 merge-tree 0을 확인한다.
- 변경: `table_partial.rs` ±1,900 상당(수출 구조체 패턴 — 본문 무개명 이동), 3단계
  기록 §7·§8. 커밋 8개(계획 §7 → U1~U5 → 기록 §8 → U6 rustfmt). 조판 규칙·수치·분기
  조건의 의도적 변경 없음.
- 결과: `layout_partial_table_resolved` 2,810→**1,156줄(−59%)**. 구조체 4종
  (`PartialResolvedOpening`·`PartialRowGeometry`·`PartialCenterFrames`·
  `PartialSavedOpeningFrames`)과 모듈 fn 1종(`measured_owns_block_row`) 도입.

## 조판 원칙 준수 검토(2.7)

판정 논리는 [#11168 self-review](pr_11168_review.md)와 동일하며 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3: fmt·Clippy 3종·workspace 빌드·manifest `--base-ref d78be20395`·전체 회귀 16,610/16,610(43 skip) — `output/pr-review/11046/stage3c_gate.log`. 일반 Open PR | 충족 |
| 구현 근거와 일반성 | 새 분기·휴리스틱 없음. 순수 이동(수출 구조체 패턴)이며 785쪽 해시로 입증. `owns_block_row` 클로저는 캡처 1개라 모듈 fn으로 승격하고 호출부 6곳을 개명 — 판정 본문은 그대로다 | 충족 |
| 리베이스 반영 PR의 기능 보존 | A.0 적용으로 code head 불변(#11179와 코드 비겹침·무충돌 입증). 검증 base 기준 양 프로필 785쪽 재대조 일치 | 충족 |
| 기준값 변경·회귀 추가·변경 | 없음 | 비해당 |
| 90% 통과 후 확대 판독 | 산출물 바이트 동일로 base 시각 증적 이전(앞선 라운드와 동일 논리) | 충족(해시 동일성) |
| 주장과 검증 범위 | PR 본문 수치를 게이트 로그·§8과 대조. fresh WASM 재사용 판정 명시 | 충족 |

## 검증 근거

- 동작 보존: base(`d78be20395`)·head 각각 빌드, 785쪽 SVG SHA-256 전부 일치(두 프로필,
  mtime 실빌드 확인: debug 16:11 전후, release 16:33 전후).
- 커밋 단위: U1~U5 각각 clippy 무경고 + debug 785쪽 해시 일치(U5는 불필요 &mut 전달
  경고 2건을 교정해 amend 후 재검증). 기법 수확(파라미터 shadow 수출, 캡처 1개
  클로저의 fn 승격, &mut 재참조 양방향 판별)은 §8에 기록.
- 전체 회귀: nextest release-test 16,610건 통과·43건 생략(빌드 잡 6, WSL 동결 없음).

### 정확한 code head의 GitHub Actions

code head `3f14cae9bf`. check-run 집계: 성공 30, 범위 외 skip 8, neutral 1(GHAS
CodeQL), 실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52709907452](https://github.com/edwardkim/rhwp/actions/runs/52709907452) | 완료 success. Lint(fmt, clippy, WASM check)·Native Skia tests·Archive A–E·Build & Test 집계 성공. |
| [CodeQL 52709907361](https://github.com/edwardkim/rhwp/actions/runs/52709907361) | 완료 success. |
| [Render Diff 52709907335](https://github.com/edwardkim/rhwp/actions/runs/52709907335) | 완료 success. |
| [Proptest 52709907380](https://github.com/edwardkim/rhwp/actions/runs/52709907380) · [Adapter inter-diff 52709907476](https://github.com/edwardkim/rhwp/actions/runs/52709907476) | 완료 success. |
| CI Impact Policy Controller 52709907143 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성, 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 없음(0건)**. 추출·꼬리 구역이 base와
토큰 동일함을 재증명했고, 경계 상태가 전부 `&mut` 참조 또는 수출 구조체 필드로
흐르며 해체는 전수·인자는 이름 일치, helper로 새어 나간 return이 없음을 확인했다.
승격 fn(`measured_owns_block_row`)은 클로저 본문과 정확히 일치하고,
`layout_partial_table_resolved`의 두 호출자는 같은 파일에서 불변 시그니처를 쓴다.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
merge 직전 head SHA·mergeable을 재확인한 뒤 병합한다. 병합 뒤 post_merge.md 7의 실행
순서를 따른다.
