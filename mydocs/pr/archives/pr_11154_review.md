# PR #11154 self-review — 분할 표 컨트롤 arm 4종 추출(3단계 3A)

## 최종 판정

**승인(조건부)** — 동작 보존 증거(양 프로필 785쪽 SVG 해시 전부 일치)와 전체 회귀
16,545건 통과를 확인했다. 이 기록을 추가한 최종 trailing head의 required check와
mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, post_merge.md
loaded documents: pr_review_workflow.md, pr_review/README.md, collaborator_self_merge.md,
  intake_and_review.md(2.7), local_validation.md(4.3 적용), post_merge.md(후속)
current head: (작성 시점 참고 — code head는 아래 CI 절의 SHA)
~~~

## 접수 정보와 변경 범위

- [PR #11154](https://github.com/edwardkim/rhwp/pull/11154), edwardkim, `devel` 대상.
  Refs #11046(#11072·#11133 후속). 작업지시자 지시: 2026-12-29 "셀프 리뷰 후 머지까지 진행".
- base `7acbe9e8bf`(#11142 stored-layout 통합 반영 devel 선두).
- 변경: `table_partial.rs` ±4,200 상당(순수 이동·시그니처화·rustfmt),
  `table_layout.rs` +1(재수출), 3단계 기록 문서 1건. 커밋 7개(계획 → S1~S4 →
  기록 → S5 rustfmt). 조판 규칙·수치·분기 조건의 의도적 변경 없음.
- 결과: `layout_partial_table_cells` 6,265→**3,934줄(−37%)**. arm 4종이
  `layout_partial_cell_inline_{equation,shape,picture}` ·
  `layout_partial_cell_nested_table`로 이동, `PartialArmContext`(21필드)·
  `PartialArmCursors`(14필드) 도입.

## 리베이스 반영 PR의 기능 보존 (#11142)

리베이스 중 S3·S4 커밋이 충돌했다 — #11142가 arm 내부를 수정했기 때문이다. devel의
변경 4건(`picture_lines_own_columns` 줄별 단 필터, `picture_line_area` 줄 단 영역,
`object_area` 개체 기준 영역, `stored_split_row_opening_height` or_else)을 추출된
메서드 본문에 포팅했고 Picture 메서드에 파라미터 2개를 추가했다. **새 base 기준
785쪽 전수 해시 일치(두 프로필)가 포팅의 바이트 수준 정확성을 입증한다** — #11142의
동작이 base 기준에 포함되므로, head 일치는 반영 기능의 유지와 같다.

## 조판 원칙 준수 검토(2.7)

판정 논리는 [#11133 self-review](pr_11133_review.md)와 동일하며 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 4.3: fmt·Clippy 3종·workspace 빌드·manifest `--base-ref 7acbe9e8bf`·전체 회귀 16,545/16,545(43 skip) — `output/pr-review/11046/stage3_gate.log`. 일반 Open PR | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | 3단계 계획서(§1 측정·구조 지도) + #11142 통합 내용의 arm 겹침 분석(위 절) | 충족 |
| 구현 근거와 일반성 | 새 분기·휴리스틱 없음. 순수 이동 + 포팅이며 785쪽 해시로 입증 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 위 절 — 새 base 재생성 후 양 프로필 785쪽 재대조 일치 | 충족 |
| 기준값 변경·회귀 추가·변경 | 없음 | 비해당 |
| 90% 통과 후 확대 판독 | 산출물 바이트 동일로 base 시각 증적 이전(#11072·#11133과 동일 논리) | 충족(해시 동일성) |
| 주장과 검증 범위 | PR 본문 수치를 게이트 로그·3단계 기록 §5와 대조. fresh WASM 재사용 판정 명시 | 충족 |

## 검증 근거

- 동작 보존: base(`7acbe9e8bf`)·head 각각 빌드, 785쪽 SVG SHA-256 전부 일치(두 프로필,
  mtime 실빌드 확인: debug 22:50:29, release 23:17 이후).
- 커밋 단위: S1~S4 각각 clippy 무경고 + debug 785쪽 해시 일치(리베이스 전 base
  `00760157ba` 기준; 리베이스 후에는 위 전체 게이트로 재검증).
- 전체 회귀: nextest release-test 16,545건 통과·43건 생략(빌드 잡 6, WSL 동결 없음).

### 정확한 code head의 GitHub Actions

code head `f8a9e7e242`. check-run 집계: 성공 30, 범위 외 skip 8, neutral 1(GHAS CodeQL),
실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52546288030](https://github.com/edwardkim/rhwp/actions/runs/52546288030) | 완료 success. Lint(fmt, clippy, WASM check)·Native Skia tests·Archive A–E·Build & Test 집계 성공. |
| [CodeQL 52546288047](https://github.com/edwardkim/rhwp/actions/runs/52546288047) | 완료 success. |
| [Render Diff 52546287713](https://github.com/edwardkim/rhwp/actions/runs/52546287713) | 완료 success. |
| [Proptest 52546287925](https://github.com/edwardkim/rhwp/actions/runs/52546287925) · [Adapter inter-diff 52546287927](https://github.com/edwardkim/rhwp/actions/runs/52546287927) | 완료 success. |
| CI Impact Policy Controller 52546287394 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성, #11072 기록과 동일한 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 없음(0건)**. 추출을 실제 부모 커밋과
토큰 동등으로 재검증했고, 스코프·호출부·재수출 가시성 경로를 확인했다. 부수 지적
1건 — 3단계 계획서 §1의 base SHA가 리베이스 전 값(`00760157ba`)으로 남아 있던 것 —
은 본 기록 커밋에서 리베이스 주석으로 정정했다.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
merge 직전 head SHA·mergeable을 재확인한 뒤 병합한다. 병합 뒤 post_merge.md 7의 실행
순서를 따른다.
