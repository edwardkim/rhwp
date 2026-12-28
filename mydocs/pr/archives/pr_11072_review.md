# PR #11072 self-review — 표 레이아웃 초대형 함수 1·2단계 분해

## 최종 판정

**승인(조건부)** — 동작 보존 증거(양 프로필 785쪽 SVG 해시 전부 일치)와 전체 회귀
16,418건 통과를 확인했다. 이 기록을 추가한 최종 trailing head의 required check와
mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, post_merge.md
loaded documents: pr_review_workflow.md, pr_review/README.md, collaborator_self_merge.md,
  intake_and_review.md(2.7), local_validation.md(세션 내 4.3 적용), post_merge.md(후속)
current head: c54ca60d0b74c3ab40e5784a2025c9ba98ba79c7 (작성 시점 참고)
~~~

## 접수 정보와 변경 범위

- [PR #11072](https://github.com/edwardkim/rhwp/pull/11072), edwardkim, `devel` 대상.
  Refs #11046(#11012 선행 작업). 작업지시자 self-review·merge 지시: 2026-12-28 KST.
- 검증 code head `c54ca60d0b74c3ab40e5784a2025c9ba98ba79c7`,
  base `d02845265f1f981cf8e62c12b970fc59003c81d1`(#11071 통합 반영).
  devel 선두 `68bab3e354`(#11070)와의 `git merge-tree --write-tree` 무충돌 확인.
  #11070이 수정한 `float_placement.rs` 구역은 본 PR의 재수출 1줄과 겹치지 않고
  `table_layout.rs`는 #11070에서 무접촉. 조회 시점 Open, mergeable=true, reviewer 없음.
- 변경: `src/renderer/layout/table_layout.rs` +5,234/−4,325(순수 코드 이동과 상태
  시그니처화 — 구조체 `TableRowFrame`·`CellParaAnchorState`·`CellParaArmContext`·
  `CellParaCursors` 등과 메서드 추출), `src/renderer/float_placement.rs` +1(타입 재수출),
  나머지는 계획·단계 기록 문서 4건과 오늘할일. 조판 규칙·수치·분기 조건의 의도적 변경 없음.
  1단계: `layout_table_cells` 1,202→363줄, `layout_table_with_wrapper_margin` 1,318→649줄.
  2단계: `layout_horizontal_cell_paragraphs` 3,915→2,077줄(수식·도형·그림 컨트롤 arm,
  앵커 사다리, TAC 사전 계산 추출). Table arm·W10 캡션·`cell_units_uncached`는 선행
  이슈(#11008·#11014·#11017)와의 중복 회피로 이번 범위에서 제외를 기록했다.

## 조판 원칙 준수 검토(2.7)

동작 보존 리팩토링으로, base와 head가 동일 빌드 조건에서 **785쪽 SVG SHA-256 전부
일치**(release+native-skia와 debug+기본 feature 각각)임을 핵심 증거로 한다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3 해당 절차: fmt·CI 동일 Clippy 3종·workspace 빌드·suite manifest `--check --base-ref d02845265f`·전체 회귀 16,418/16,418(43 skip) — `output/pr-review/11046/stage2_gate.log`. 일반 Open PR로 제출 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #11046 0단계 기록(측정·호출 사슬·결정론 확인), #11018 설계와 #11008/#11014/#11017 범위 중복 회피를 2단계 계획서에 기록 | 충족 |
| 구현 근거와 일반성 | 새 분기·휴리스틱·수치 보정 없음. 추출된 메서드는 기존 로직의 자리 이동이며 해시 동일성으로 입증 | 충족 |
| 측정·배치 일관성 | 측정·배치 코드의 소비 관계 불변(코드 이동만). 공급 경로 변경 없음 | 비해당(변경 없음) |
| 리베이스 반영 PR의 기능 보존 | base d028 리베이스 후 기준을 base에서 재생성해 head와 785쪽 재대조(두 프로필 모두 일치). #11070은 base에 미포함이므로 병합 시뮬레이션 무충돌로 확인 | 충족 |
| 최종 출력 소비 계약 | backend 코드 무변경. SVG 경로는 785쪽 해시로, 기타 backend는 공통 레이아웃 결과 소비 구조 불변으로 판단 | 충족 |
| 분할·이어받기 계약 | 분할 로직(`table_partial.rs` 등) 무변경. 분할 포함 corpus(편람 2종 766쪽 포함) 해시 일치 | 비해당(변경 없음) |
| 줄 소속과 점유 높이 | 계산 규칙 무변경(코드 이동만) | 비해당(변경 없음) |
| 사례와 증거의 독립성 | corpus 7종(HWPX·HWP·HWP3 혼합, 785쪽)은 구현과 독립인 실물 저장본. 결정론 사전 확인(0단계) | 충족 |
| 기준값 변경 | baseline·golden·래칫 변경 없음 | 비해당 |
| 회귀 추가·변경의 선행 조건 | 회귀 테스트 추가·변경 없음 | 비해당 |
| 90% 통과 후 확대 판독 | 산출물이 base와 바이트 동일이므로 base에서 성립한 시각 증적(#11051 병합 검증)이 이전됨. 신규 판독 대상 차이 없음 | 충족(해시 동일성으로 대체) |
| 주장과 검증 범위 | PR 본문 수치와 게이트 로그·단계 기록 문서를 대조. fresh WASM 전쪽 재실행은 재사용 판정(소스 동일·Native 해시 동일)으로 생략했음을 PR 본문에 명시 | 충족 |

## 검증 근거

- 동작 보존: base·head를 같은 빌드 조건으로 각각 빌드해 785쪽(편람 HWPX 383 + 편람 HWP
  383 + 소형 6종 19쪽) SVG SHA-256 전부 일치. release(native-skia)와 debug(기본 feature)
  두 경로 모두. head 빌드 실재성은 바이너리 mtime 로그로 확인(mtime 함정 재발 방지 조치
  포함, 사건 기록은 stage2 문서 §3e).
- 커밋 단위: 추출 1건=커밋 1개, 각 커밋에서 Clippy와 debug like-for-like 전쪽 해시
  동등성 확인(1·2단계 기록 문서).
- 전체 회귀: nextest release-test 16,418건 통과·43건 생략(WSL 동결로 1회 중단 후
  빌드 병렬도 6으로 재실행 완료, 20:48 KST).
- 코드 검토: 본 리뷰에서 diff 전체를 자동 검토(high)로 재검사했다. 결과는 아래
  "코드 검토 결과"에 기록.

### 정확한 code head의 GitHub Actions

check-run 집계: 성공 31, 범위 외 skip 8, neutral 1(GHAS CodeQL), 실패 0.
조회 시점 mergeable=true, mergeable_state=clean.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52288864126](https://github.com/edwardkim/rhwp/actions/runs/52288864126) | 완료 success. Lint(fmt, clippy, WASM check), Native Skia tests, 기본 feature 테스트 Archive A–E, Build & Test 집계, trusted_postmerge_reuse 모두 성공. Frontend·AppKit·native-host·WASM Build는 변경 범위 비해당 skip. |
| [CodeQL 52288864130](https://github.com/edwardkim/rhwp/actions/runs/52288864130) | 완료 success. Python Analyze 성공, GHAS check neutral. |
| [Proptest 52288864108](https://github.com/edwardkim/rhwp/actions/runs/52288864108) | 완료 success. |
| [Render Diff 52288864034](https://github.com/edwardkim/rhwp/actions/runs/52288864034) | 완료 success. |
| [Adapter inter-diff 52288864133](https://github.com/edwardkim/rhwp/actions/runs/52288864133) | 완료 success. |
| [Cancel stale PR runs 52288863886](https://github.com/edwardkim/rhwp/actions/runs/52288863886) | 완료 success. 같은 push의 중복 기동분 [52288857610](https://github.com/edwardkim/rhwp/actions/runs/52288857610)은 startup_failure. |
| [CI Impact Policy Controller 52288859513](https://github.com/edwardkim/rhwp/actions/runs/52288859513) | startup_failure. force-push 시각(11:50:08Z)과 일치하는 이벤트 경합으로 판단. required check 아님(check-run 미생성), GitHub가 startup_failure run의 rerun을 거부. 같은 워크플로의 전후 main 이벤트 run은 success. 필수·범위상 필요한 검사는 위 표로 전부 성공. |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 없음(0건)**. 이동 외 구역의 무결성을
호출자 단위 토큰 diff(이동 구역 절제 후 비교)로 재검증했다.

- `layout_horizontal_cell_paragraphs` 본문: P4~P6·추출 arm 3종을 절제하면 토큰 동일,
  문장 순서 보존(잔존 Table arm 포함).
- `layout_table_cells`: helper 호출 삽입 4건만 존재, 삭제·치환 0건.
  `layout_table_with_wrapper_margin`: 호출 삽입 2건과 attribute 정렬 외 동일.
- `render_cellzone_backgrounds` 소비자: 대각선 노드의 채움·전달·`table_node` 합류
  지점이 base와 동일 위치로 z-order 불변. 이동 코드의 `er - 1` 인덱스는 base와 동일한
  도달 불가 조건(verbatim 이동).
- `float_placement.rs` 재수출: 기존 grouped 재수출과 중복 없음. 유일한 소비자는
  신규 `CellParaArmContext` 필드 타입.
- `try_layout_unwrapped_single_wrapper`: 트리 변형은 전부 `return Some(...)`으로 끝나는
  최내부 분기 안에 있고, `None` 경로는 읽기 전용(base와 동일).

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
merge 직전 head SHA·mergeable을 재확인한 뒤 병합한다. 병합 뒤 post_merge.md 7의 실행
순서(병합 SHA nextest 실행 시간 자료 게시 확인 → 후속 기록 → 정리)를 따른다.
