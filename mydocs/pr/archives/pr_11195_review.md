# PR #11195 self-review — 일반·분할 경로 교차 중복 규칙의 공통 helper 통합(4단계)

## 최종 판정

**승인(조건부)** — 동작 보존 증거(양 프로필 785쪽 SVG 해시 전부 일치)와 전체 회귀
16,634건 통과를 확인했다. 이 기록을 추가한 최종 trailing head의 required check와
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

- [PR #11195](https://github.com/edwardkim/rhwp/pull/11195), edwardkim, `devel` 대상.
  Refs #11046(#11182 후속, 4단계). 작업지시자 승인·병합 지시: 2026-12-30.
- 검증 base `b0540a9e58`(#11182 병합 devel 선두). 게이트 시작·종료와 push 직전 모두
  devel 전진 없음 — 본 기록도 A.0대로 배치하고 push 전 merge-tree 0을 확인한다.
- 변경: 공통 helper 4종 신설(`build_cell_equation_node`·`collect_unstored_tac_rows`·
  `should_collapse_stored_wrap_spacers`·`caption_height_and_spacing`, 모두
  `table_layout.rs`의 `impl LayoutEngine`), 두 파일의 토큰 동일 사본 8곳을 호출로
  교체. 커밋 7개(계획 → V1·V2·V4·V5 → 기록 §5 → V7 rustfmt). 조판 규칙·수치·분기
  조건의 의도적 변경 없음.

## 조판 원칙 준수 검토(2.7)

판정 논리는 [#11182 self-review](pr_11182_review.md)와 동일하며 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3: fmt·Clippy 3종·workspace 빌드·manifest `--base-ref b0540a9e58`·전체 회귀 16,634/16,634(43 skip) — `output/pr-review/11046/stage4_gate.log`. 일반 Open PR | 충족 |
| 구현 근거와 일반성 | 새 분기·휴리스틱 없음. 토큰 동일 사본만 통합하고, 차이가 있는 부분(V1 para_index 공급원 파라미터화, V2 폭 합산, V5 가드)은 호출부에 보존해 의미 변화를 차단. "같은 규칙은 공통 결과를 소비" 원칙을 코드로 집행하는 방향의 변경 | 충족 |
| 사본 차이의 처리 | V3·V6은 이미 공통 메서드를 소비하는 호출 배관으로 확인되어 비범위 재분류(계획서 §3). 가드 상이(일반 `end_line > start_line` 유무 등)를 통합하지 않은 근거를 기록 | 충족 |
| 기준값 변경·회귀 추가·변경 | 없음 | 비해당 |
| 90% 통과 후 확대 판독 | 산출물 바이트 동일로 base 시각 증적 이전(앞선 라운드와 동일 논리) | 충족(해시 동일성) |
| 주장과 검증 범위 | PR 본문 수치를 게이트 로그·§5와 대조. fresh WASM 재사용 판정 명시 | 충족 |

## 검증 근거

- 동작 보존: base(`b0540a9e58`)·head 각각 빌드, 785쪽 SVG SHA-256 전부 일치(두 프로필,
  mtime 실빌드 확인: debug 19:14, release 19:53).
- 커밋 단위: V1·V2·V4·V5 각각 clippy 무경고 + debug 785쪽 해시 일치.
- 전체 회귀: nextest release-test 16,634건 통과·43건 생략(빌드 잡 6, WSL 동결 없음).

### 정확한 code head의 GitHub Actions

code head `48ccfb2261`. check-run 집계: 성공 30, 범위 외 skip 8, neutral 1(GHAS
CodeQL), 실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52740098085](https://github.com/edwardkim/rhwp/actions/runs/52740098085) | 완료 success. Lint(fmt, clippy, WASM check)·Native Skia tests·Archive A–E·Build & Test 집계 성공. |
| [CodeQL 52740097974](https://github.com/edwardkim/rhwp/actions/runs/52740097974) | 완료 success. |
| [Render Diff 52740097959](https://github.com/edwardkim/rhwp/actions/runs/52740097959) | 완료 success. |
| [Proptest 52740097964](https://github.com/edwardkim/rhwp/actions/runs/52740097964) · [Adapter inter-diff 52740098029](https://github.com/edwardkim/rhwp/actions/runs/52740098029) | 완료 success. |
| CI Impact Policy Controller 52740097812 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성, 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과: helper 4종의 호출부가 원본과 토큰 일치함을
재증명했고 `control_lines` 소비자 보존도 확인했다. 지적 2건은 실측으로 기각했다.

- **`prepare_cell_tac_rows`의 `#[allow(too_many_arguments)]` 분리로 clippy 게이트가
  실패한다는 주장(important)**: 사실과 다르다. `Cargo.toml:470` workspace lint
  테이블이 `too_many_arguments = "allow"`로 전역 허용이라 이 lint는 발화하지 않으며,
  실제로 이 head에서 게이트 4단계의 `-D warnings` Clippy 3종이 모두 통과했다
  (19:18~19:30 `lint/policy OK`, `output/pr-review/11046/stage4_gate.log`). V2 삽입으로
  attr가 `caption_height_and_spacing` 쪽에 붙게 된 것은 사실이나, 전역 allow 아래서
  기존 per-fn attr 자체가 중복 방어라 동작 차이가 없다. 위생 정돈은 코드 head를
  바꿔 전체 CI를 재실행시키므로 이번 PR에서는 하지 않고, 추후 라운드에서 처리한다.
- **기록 `clippy 무경고` 주장 모순(nit)**: 위 기각에 따라 성립하지 않는다. 커밋별
  `clippy -p rhwp` 무경고와 게이트 Clippy 3종 통과는 모두 실제 실행 결과다.

검토가 추가로 알린 참고 2건: `table_layout.rs`의 캡션 쌍 3번째 인라인 사본(1곳 잔존,
후속 정리 후보), 일반 경로(열 축소 폭)와 partial 경로(셀 전체 폭)의 기존 폭 차이를
V2 helper가 코드화한 것 — 둘 다 기존 동작 보존이며 이번 범위의 결함이 아니다.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
merge 직전 head SHA·mergeable을 재확인한 뒤 병합한다. 병합 뒤 post_merge.md 7의 실행
순서를 따른다.
