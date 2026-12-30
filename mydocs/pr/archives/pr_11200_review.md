# PR #11200 self-review — 빈 문단 프로브 클로저 군집의 구조체화(E3)

## 최종 판정

**승인(조건부)** — 동작 보존 증거(양 프로필 785쪽 SVG 해시 전부 일치)와 전체 회귀
16,634건 통과를 확인했다. 이 기록을 추가한 최종 trailing head의 required check와
mergeability를 재확인한 뒤 병합한다. 병합 시 #11046 승인 범위(1~4단계+E3)가 완결된다.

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

- [PR #11200](https://github.com/edwardkim/rhwp/pull/11200), edwardkim, `devel` 대상.
  Refs #11046(#11195 후속, 2단계 2B 잔여 E3). 작업지시자 승인: 2026-12-30(병합은
  별도 지시 대기).
- 검증 base `e530da59c3`(#11195 병합 devel 선두). 게이트·push 시점 devel 전진 없음 —
  본 기록도 A.0대로 배치하고 push 전 merge-tree 0을 확인한다.
- 변경: `table_partial.rs` 단일 파일. 모듈 fn 1종 승격(W1) + 수명 없는
  `CellEmptyParagraphProbe` 구조체·엔진 빌더·판정 메서드 5종(W2, 후방 소비 9곳 개명,
  E2 `&impl Fn` 수입 지점 2곳 어댑터 호환). 커밋 5개(계획 §3i → W1·W2 → 기록 → W3
  rustfmt). `layout_partial_table_cells` 2,843→2,769줄. 조판 규칙·수치·분기 조건의
  의도적 변경 없음.

## 조판 원칙 준수 검토(2.7)

판정 논리는 [#11195 self-review](pr_11195_review.md)와 동일하며 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3: fmt·Clippy 3종·workspace 빌드·manifest `--base-ref e530da59c3`·전체 회귀 16,634/16,634(43 skip) — `output/pr-review/11046/e3_gate.log`. 일반 Open PR | 충족 |
| 구현 근거와 일반성 | 새 분기·휴리스틱 없음. 이 라운드는 순수 이동이 아니라 캡처→필드·엔진 호출→`engine` 인자 치환을 포함하므로, 양 프로필 785쪽 해시 전수 일치를 필수 증거로 확보 | 충족 |
| 섀도잉 사건의 처리 | 도입 바인딩 `probe`가 후반의 선재 지역 변수 `probe`(Option)를 가려 E0599 4건으로 검출 — `empty_probe` 개명으로 해소하고 §3i에 함정 규칙("바인딩 이름은 함수 전역 선사용 검색 후 결정")을 기록. 타입 상이로 컴파일 단계에서 전량 차단됨 | 충족 |
| 기준값 변경·회귀 추가·변경 | 없음 | 비해당 |
| 90% 통과 후 확대 판독 | 산출물 바이트 동일로 base 시각 증적 이전(앞선 라운드와 동일 논리) | 충족(해시 동일성) |
| 주장과 검증 범위 | PR 본문 수치를 게이트 로그·§3i와 대조. fresh WASM 재사용 판정 명시 | 충족 |

## 검증 근거

- 동작 보존: base(`e530da59c3`)·head 각각 빌드, 785쪽 SVG SHA-256 전부 일치(두 프로필,
  mtime 실빌드 확인: debug 22:17, release 22:55).
- 커밋 단위: W1·W2 각각 clippy 무경고 + debug 785쪽 해시 일치.
- 전체 회귀: nextest release-test 16,634건 통과·43건 생략(빌드 잡 6, WSL 동결 없음).

### 정확한 code head의 GitHub Actions

code head `9ded81894d`. check-run 집계: 성공 30, 범위 외 skip 8, neutral 1(GHAS
CodeQL), 실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52775092946](https://github.com/edwardkim/rhwp/actions/runs/52775092946) | 완료 success. Lint(fmt, clippy, WASM check)·Native Skia tests·Archive A–E·Build & Test 집계 성공. |
| [CodeQL 52775092824](https://github.com/edwardkim/rhwp/actions/runs/52775092824) | 완료 success. |
| [Render Diff 52775092830](https://github.com/edwardkim/rhwp/actions/runs/52775092830) | 완료 success. |
| [Proptest 52775092811](https://github.com/edwardkim/rhwp/actions/runs/52775092811) · [Adapter inter-diff 52775092840](https://github.com/edwardkim/rhwp/actions/runs/52775092840) | 완료 success. |
| CI Impact Policy Controller 52775092613 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성, 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 0건**. `resolve_partial_content_heights`
호출자 1곳 확인(다른 호출부 보정 불요), `cell_cut_empty_paragraph_owners`의
`cell.paragraphs.len()` 크기 보장으로 `owners[pi]` 인덱싱 안전, `stored_empty_line_advances`
후방 사용처(8859) 보존을 재증명했다.

- **nit(기록 보완)**: §3i가 W2까지만 기록하고 W3(rustfmt)·게이트 결과를 누락 —
  타당하여 §3i 보완 문단을 추가했다(게이트 체인에서 fmt 이후 단계들이 W3 트리에서
  실행·통과했음과 debug 785쪽의 토큰 불변 유효성 명시).
- **참고**: 빌더가 `stored_empty_line_advances[index]`를 함수 경계 너머에서 읽게 된
  점은 생산자의 크기 계약(`cell.paragraphs.len()`) 그대로이며 결함 아님 — §3i에 기록.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
작업지시자의 병합 지시를 받은 뒤 head SHA·mergeable을 재확인해 병합한다. 병합 뒤
post_merge.md 7의 실행 순서를 따른다.
