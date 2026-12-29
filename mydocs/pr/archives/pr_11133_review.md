# PR #11133 self-review — 표 레이아웃 2단계 완결(중첩 표 arm·캡션·cell_units_uncached)

## 최종 판정

**승인(조건부)** — 동작 보존 증거(양 프로필 785쪽 SVG 해시 전부 일치)와 전체 회귀
16,490건 통과를 확인했다. 이 기록을 추가한 최종 trailing head의 required check와
mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, post_merge.md
loaded documents: pr_review_workflow.md, pr_review/README.md, collaborator_self_merge.md,
  intake_and_review.md(2.7), local_validation.md(4.3 적용), post_merge.md(후속)
current head: e9564b4215 (작성 시점 참고)
~~~

## 접수 정보와 변경 범위

- [PR #11133](https://github.com/edwardkim/rhwp/pull/11133), edwardkim, `devel` 대상.
  Refs #11046(#11072 후속). 작업지시자 지시: 2026-12-29 "셀프 리뷰 후 머지까지 진행".
- 검증 code head `e9564b4215`, base `61eb762bc3`(devel 선두와 동일 — 리베이스 불요).
- 변경: `table_layout.rs` +6,917/−6,256 상당(순수 코드 이동·시그니처화·rustfmt 정렬),
  `float_placement.rs` +1(타입 재수출), 2단계 기록 문서 1건. 조판 규칙·수치·분기
  조건의 의도적 변경 없음. 커밋 12개: 계획 §3g → K(Table arm 938줄) → L(W10 캡션
  76줄) → M(U2 `StoredCellFrameProbe`) → N(U3 `CellUnitProduction`+모듈 fn 5) →
  O(빈 spacer 사다리 147줄) → P1·P2·P3(문단 유형별 핸들러 4메서드) → Q(U5 후처리
  299줄) → 기록 §3h → R(rustfmt, 토큰 불변).
- 결과 수치: `cell_units_uncached` 4,335→1,519줄(−65%),
  `layout_horizontal_cell_paragraphs` 2,084→1,188줄,
  `layout_table_with_wrapper_margin` 662→609줄.

## 조판 원칙 준수 검토(2.7)

판정 논리는 [#11072 self-review](pr_11072_review.md)와 동일하다 — 동작 보존
리팩토링으로, base와 head가 같은 빌드 조건에서 **785쪽 SVG SHA-256 전부 일치**
(release+native-skia·debug 기본 feature 각각, head 빌드 실재성 mtime 확인)임을 핵심
증거로 한다. 차이가 있는 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3 해당 절차: fmt·CI 동일 Clippy 3종·workspace 빌드·manifest `--check --base-ref 61eb762bc3`·전체 회귀 16,490/16,490(43 skip) — `output/pr-review/11046/stage2b_gate.log`. 일반 Open PR | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #11072에서 보류한 세 묶음의 해제 조건(#11008·#11014·#11017 병합)을 착수 시점에 재확인, 2단계 기록 §3g | 충족 |
| 구현 근거와 일반성 | 새 분기·휴리스틱 없음. **1차안의 동작 변경 1건을 커밋 단위 검증이 검출**(P1 조건부 말미 continue → 무조건 continue 치환 실수, 편람 HWP 153·289·290쪽 해시 차이) — bool 신호 반환으로 교정 후 785쪽 재일치. §3h 기록 | 충족(교정 완료) |
| 리베이스 반영 PR의 기능 보존 | base가 devel 선두와 동일해 비해당. 착수 시 base(3142bedbc2→61eb762bc3)는 문서·워크플로 전용 전진이라 렌더 영향 없음 | 충족 |
| 기준값 변경·회귀 추가·변경 | 없음 | 비해당 |
| 90% 통과 후 확대 판독 | 산출물 바이트 동일로 base 시각 증적 이전(#11072와 동일 논리) | 충족(해시 동일성) |
| 주장과 검증 범위 | PR 본문 수치를 게이트 로그·§3h와 대조. fresh WASM 재사용 판정을 본문에 명시 | 충족 |

## 검증 근거

- 동작 보존: base·head 각각 빌드, 785쪽 SVG SHA-256 전부 일치(두 프로필). debug
  mtime 13:43:43, release mtime 14:21:03 — 실빌드 확인.
- 커밋 단위: 추출 1건=커밋 1개, 커밋마다 clippy 무경고 + debug 785쪽 해시 일치.
  검출·교정 사건 1건과 기계 이동 함정 3건(조건부 말미 continue, if/else 범위 오인,
  클로저 절단기 괄호 처리)은 §3h에 기록.
- 전체 회귀: nextest release-test 16,490건 통과·43건 생략(빌드 잡 6, WSL 동결 없음,
  메모리 추이 `stage2b_gate_mem.log`).

### 정확한 code head의 GitHub Actions

check-run 집계: 성공 30, 범위 외 skip 8, neutral 1(GHAS CodeQL), 실패 0.
조회 시점 mergeable=true.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52474723147](https://github.com/edwardkim/rhwp/actions/runs/52474723147) | 완료 success. Lint(fmt, clippy, WASM check), Native Skia tests, 기본 feature 테스트 Archive A–E, Build & Test 집계 성공. Frontend 계열은 변경 범위 비해당 skip. |
| [CodeQL 52474723072](https://github.com/edwardkim/rhwp/actions/runs/52474723072) | 완료 success. GHAS check neutral. |
| [Proptest 52474723152](https://github.com/edwardkim/rhwp/actions/runs/52474723152) | 완료 success. |
| [Render Diff 52474723039](https://github.com/edwardkim/rhwp/actions/runs/52474723039) | 완료 success. |
| [Adapter inter-diff 52474722992](https://github.com/edwardkim/rhwp/actions/runs/52474722992) | 완료 success. |
| CI Impact Policy Controller 52474721344 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성). #11072에서 기록한 기지 현상과 동일하며 required·범위상 필요한 검사는 위 표로 전부 성공. |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 없음(0건)**. 추출 이음매를 전수
재검사했다:

- `layout_cell_nested_table` 머리·꼬리와 base Table arm 대조 — 일치.
  `CellParaArmContext` 구조체·`arm_ctx` 구성은 base와 바이트 동일.
- 핸들러들의 fall-through 의미 보존 확인 — `produce_units_for_table_with_text`의
  false 반환은 신호 판정 앞에 부작용이 없어 이동 전 fall-through와 정확히 같다.
- 공통 꼬리의 호출 순서(attach → picture band → append → tag → order_reflow →
  parallel band) 불변. 새 구조체 필드는 전부 소비 확인(고아 필드 없음).
- `float_placement.rs` 재수출의 소비처 2곳 확인. 작업 기록 문서의 띄어쓰기·명명
  규약 준수 확인.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
merge 직전 head SHA·mergeable을 재확인한 뒤 병합한다. 병합 뒤 post_merge.md 7의 실행
순서를 따른다.
