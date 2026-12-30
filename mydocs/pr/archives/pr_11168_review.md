# PR #11168 self-review — 분할 표 셀 루프 전반부 판정 묶음 추출(3단계 3B)

## 최종 판정

**승인(조건부)** — 동작 보존 증거(양 프로필 785쪽 SVG 해시 전부 일치)와 전체 회귀
16,545건 통과를 확인했다. 이 기록을 추가한 최종 trailing head의 required check와
mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md,
  review_only_fast_pass.md(A.0), post_merge.md
loaded documents: pr_review_workflow.md(3.2.1), pr_review/README.md,
  collaborator_self_merge.md, intake_and_review.md(2.7), review_only_fast_pass.md(A.0),
  local_validation.md(4.3 적용), post_merge.md(후속)
current head: code head d72f432cb5 + 기록 trailing (작성 시점 참고)
~~~

## 접수 정보와 변경 범위

- [PR #11168](https://github.com/edwardkim/rhwp/pull/11168), edwardkim, `devel` 대상.
  Refs #11046(#11154 후속). 작업지시자 승인과 병합 지시: 2026-12-30.
- 검증 base `1914278813`(#11154 병합 반영). 이후 devel이 `8929f26835`(#11165)로
  전진했다 — 코드 두 파일은 auto-merge 무충돌(이동 구역과 비겹침)이고 공유 오늘할일만
  동일 EOF append 충돌이었다. **A.0에 따라 검증된 code head `d72f432cb5`를 유지**하고,
  기록 trailing 커밋의 오늘할일 항목 위치를 devel 미접촉 경계로 보정해 push 전
  `git merge-tree --write-tree` 종료 코드 0을 확인했다. (처음에 branch 전체를
  리베이스해 full CI 재실행을 유발한 것은 A.0 미숙지로 인한 절차 착오였고, 작업지시자
  지적으로 code head 유지 방식으로 교정했다.)
- 변경: `table_partial.rs` ±1,400 상당(수출 구조체 패턴 — 본문 무개명 이동), 재수출
  1줄, 3단계 기록 §6. 커밋 4개(T1·T2·기록·T3 rustfmt) + 기록 trailing 1개. 조판
  규칙·수치·분기 조건의 의도적 변경 없음.
- 결과: `layout_partial_table_cells` 3,948→**2,879줄**(3A 시작점 6,265 대비 −54%).
  `PartialCutFrameAlignment`(수출 23)·`PartialContentHeights`(수출 11) 도입.

## 조판 원칙 준수 검토(2.7)

판정 논리는 [#11154 self-review](pr_11154_review.md)와 동일하며 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3: fmt·Clippy 3종·workspace 빌드·manifest `--base-ref 1914278813`·전체 회귀 16,545/16,545(43 skip) — `output/pr-review/11046/stage3b_gate.log`. 일반 Open PR | 충족 |
| 구현 근거와 일반성 | 새 분기·휴리스틱 없음. 수출 구조체 패턴(이동 텍스트 무개명)이며 785쪽 해시로 입증. 클로저 수출 3종이 걸린 E3는 비범위로 분리하고 사유를 §6에 기록 | 충족 |
| 리베이스 반영 PR의 기능 보존 | A.0 적용으로 code head 불변(#11165와 코드 비겹침·auto-merge 무충돌 입증). 검증 base 기준 양 프로필 785쪽 재대조 일치 | 충족 |
| 기준값 변경·회귀 추가·변경 | 없음 | 비해당 |
| 90% 통과 후 확대 판독 | 산출물 바이트 동일로 base 시각 증적 이전(앞선 라운드와 동일 논리) | 충족(해시 동일성) |
| 주장과 검증 범위 | PR 본문 수치를 게이트 로그·§6과 대조. fresh WASM 재사용 판정 명시 | 충족 |

## 검증 근거

- 동작 보존: base(`1914278813`)·head 각각 빌드, 785쪽 SVG SHA-256 전부 일치(두 프로필,
  mtime 실빌드 확인: debug 02:13 전후, release 02:41:09).
- 커밋 단위: T1·T2 각각 clippy 무경고 + debug 785쪽 해시 일치. 기법·함정 5건은 §6.
- 전체 회귀: nextest release-test 16,545건 통과·43건 생략(빌드 잡 6, WSL 동결 없음).

### 정확한 code head의 GitHub Actions

code head `d72f432cb5`. check-run 집계: 성공 30, 범위 외 skip 8, neutral 1(GHAS
CodeQL), 실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52637248095](https://github.com/edwardkim/rhwp/actions/runs/52637248095) | 완료 success. Lint(fmt, clippy, WASM check)·Native Skia tests·Archive A–E·Build & Test 집계 성공. |
| [CodeQL 52637248008](https://github.com/edwardkim/rhwp/actions/runs/52637248008) | 완료 success. |
| [Render Diff 52637247993](https://github.com/edwardkim/rhwp/actions/runs/52637247993) | 완료 success. |
| [Proptest 52637248034](https://github.com/edwardkim/rhwp/actions/runs/52637248034) · [Adapter inter-diff 52637248023](https://github.com/edwardkim/rhwp/actions/runs/52637248023) | 완료 success. |
| CI Impact Policy Controller 52637247675 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성, #11072 기록과 동일한 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 없음(0건)**. 비-`let` 표현문 보존을
표지 검사로 전수 확인(수 균형)했고, `StoredMixedOpeningFrame` 재수출의 가시성 경로와
두 소비처의 해소, 기록 문서의 수치(수출 23·11, 수입 32·52)와 띄어쓰기 규칙 준수를
확인했다.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
merge 직전 head SHA·mergeable을 재확인한 뒤 병합한다. 병합 뒤 post_merge.md 7의 실행
순서를 따른다.
