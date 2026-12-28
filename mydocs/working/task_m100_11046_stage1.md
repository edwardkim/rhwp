# #11046 1단계 구현계획서 — 파일럿 분해

Issue: #11046 · 2026-12-28 · [수행계획서](../plans/task_m100_11046_impl.md) · [0단계 기준](task_m100_11046_stage0.md) · 코드 기준 `9e96b23e11`

대상: `src/renderer/layout/table_layout.rs`의
`layout_table_cells`(L12528, 1,202줄)와 `layout_table_with_wrapper_margin`(L4381, 1,318줄).
**동작 보존 리팩토링** — 코드 이동과 호출 문맥 구조체 도입만 하고 조건·수치·순서를 바꾸지 않는다.

## 1. 열린 PR hunk 재대조 (2026-12-28)

`table_layout.rs`를 바꾸는 열린 PR 4건의 hunk 위치를 대조했다.

| PR | hunk(+줄) | 파일럿 범위와의 관계 |
| --- | --- | --- |
| #11017 | 1, 16895, 21150, 28050 | 16895는 `cell_units_for_row_cut`(2단계 대상) — 1단계 범위 밖 |
| #11014 | 5598 | **`wrapper_margin` §7 캡션 절(5578–5641) 내부** — 해당 절 추출 보류 |
| #11045 | 6695, 7568 | 범위 밖 |
| #11008 | 11719 | 범위 밖 |

`layout_table_cells` 본문(12528–13729)에는 hunk가 없다. 따라서 **작업 순서는
`layout_table_cells` 먼저, `wrapper_margin`은 캡션 절을 제자리에 남기고 분해**한다.
각 커밋 전후로 base가 바뀌면(#11014 병합 등) 재대조한다.

## 2. 국면 지도

### `layout_table_cells` (12528–13729) — 셀 루프 본문의 국면

| 국면 | 줄 범위 | 내용 |
| --- | --- | --- |
| C1 | 12573–12598 | 행 필터·프레임 행 범위 |
| C2 | 12600–12639 | 셀 기하(x/y/w/h·content_cell_y) |
| C3 | 12641–12691 | 저장 조각 선택(#4698) |
| C4 | 12693–12736 | 셀 노드 생성·배경 |
| C5 | 12738–12792 | 패딩 해석·overflow 축소 |
| C6 | 12794–12881 | compose·NO-LS 재구성·AutoNumber 치환·프레임 투영 |
| C7 | 12883–13052 | 콘텐츠 높이 A(composed)·B(vpos)·nested/wrap 바닥 |
| C8 | 13054–13118 | 부모/페이지 viewport 잘림 판정·상단 clip 예약 |
| C9 | 13119–13397 | 저장 흐름 신뢰 사다리(trust_stored_cell_flow)와 높이 확정 |
| C10 | 13398–13443 | row-filter 잘림·유효 정렬(effective_valign) |
| C11 | 13444–13582 | text_y_start 결정(4중 덮어쓰기 사다리 포함) |
| C12 | 13584–13655 | 세로/가로 분기 → 하위 호출(`HorizontalCellVars` 기존 선례) |
| C13 | 13657–13724 | 각주 윗첨자·테두리 수집·대각선 |

### `layout_table_with_wrapper_margin` (4381–5698) — 기존 `── N ──` 주석 구획

| 국면 | 줄 범위 | 내용 |
| --- | --- | --- |
| W1 | 4412–4439 | 진입 상태·viewport 확정·측정 확보·빈 표 반환 |
| W2 | 4440–4780 | **1×1 래퍼 펼침**(자기 재귀 L4658, 독립 return) — 최대 블록 |
| W3 | 4782–4853 | 열 폭·행 높이·누적 좌표(기존 ──1/2──) |
| W4 | 4855–4962 | 중첩 분할 추론·row_y 시프트·scalar 플래그 |
| W5 | 4963–5103 | row_col_x 격자·표 폭 fit(#4042) |
| W6 | 5104–5219 | 표 높이·위치(──3──) |
| W7 | 5221–5361 | 표 노드·배경·cellzone 배경(──4──) |
| W8 | 5363–5432 | 테두리 격자 준비·`layout_table_cells` 호출(──5──, 인자 40개) |
| W9 | 5434–5560 | 안내문 행 성장·테두리 오버라이드·테두리 렌더(──6──) |
| W10 | 5578–5641 | 캡션(──7──) — **#11014 병합 전 추출 보류** |
| W11 | 5643–5697 | 반환값(──8──) — 소형, 제자리 유지 |

## 3. 분해 설계

### 공통 원칙

- 추출은 **코드 이동**이다. 조건식·수치·실행 순서·가변 상태의 갱신 시점을 바꾸지 않는다.
- 국면 간에 흐르는 값은 반환 구조체로 명시한다. 암묵 공유(가변 지역변수 재사용)를
  시그니처로 드러내는 것이 이번 단계의 산출물이다.
- 기존 선례를 따른다: 호출 문맥 묶음은 `HorizontalCellVars`(L13624) 패턴, 구획은 기존
  `── N ──` 주석 경계.
- 새 함수는 같은 파일의 `impl` 안에 두고 `#[allow(clippy::too_many_arguments)]`의 신규
  추가 없이 컨텍스트 구조체로 인자를 줄인다.

### 3a. `layout_table_cells` 추출 목록 (작업 순서대로)

| 순서 | 추출 함수(가칭) | 국면 | 반환 |
| --- | --- | --- | --- |
| 1 | `CellPassContext<'a>` 도입 | 루프 불변 인자 묶음 | — (구조체) |
| 2 | `select_stored_cell_fragment` | C3 | `Option<(usize,usize)>` |
| 3 | `compose_cell_paragraphs_for_layout` | C6 | `Vec<ComposedParagraph>`+stale 플래그 |
| 4 | `cell_alignment_metrics` | C7+C9 | `CellAlignmentMetrics { total_content_height, trust_stored_cell_flow, stored_flow_extent, first_line_vpos, has_nested_table, … }` |
| 5 | `cell_viewport_clip_state` | C8 | `CellClipState { parent, page, upper_line_reservation }` |
| 6 | `cell_text_origin` | C10+C11 | `(VerticalAlign, f64 /*text_y_start*/)` |
| 7 | `collect_cell_frame_borders` | C13 후반 | — (edges 가변 인자) |

C1·C2·C4·C5·C12는 루프 골격으로 남긴다. 목표: 루프 본문을 국면 호출의 나열로 줄여
`layout_table_cells` 전체가 300줄 이하가 되게 한다.

### 3b. `layout_table_with_wrapper_margin` 추출 목록

| 순서 | 추출 함수(가칭) | 국면 | 반환 |
| --- | --- | --- | --- |
| 1 | `try_layout_unwrapped_single_wrapper` | W2 | `Option<f64>` (Some이면 조기 반환) |
| 2 | `resolve_table_grid_frame` | W3+W5 | `TableGridFrame { col_widths, row_heights, col_x, row_y, row_col_x, table_width, source_reservation_height }` |
| 3 | `resolve_nested_split_frame` | W4 | `NestedSplitFrame { row_y_shift, split_row_range, split_y_offset, scalar_* , split_terminal }` |
| 4 | `render_cellzone_backgrounds` | W7 후반 | 대각선 노드·커버리지 |
| — | W10 캡션 | 보류 | #11014 병합 후 별도 커밋 |

자기 재귀(L4658)는 W2 추출 함수 내부에서 `layout_table_with_wrapper_margin`을 그대로
호출한다 — 재귀 대상 함수가 바뀌지 않으므로 의미 불변이다.

## 4. 커밋 단위와 검증

- **커밋 단위**: 위 표의 추출 1건 = 커밋 1개. 커밋마다
  `cargo check -p rhwp` + `cargo clippy --locked -p rhwp` 통과를 확인한다.
- **내부 루프 동등성**(커밋마다): debug 프로필로 바이너리를 증분 빌드해 소형 corpus
  (hwp_table_test·hwp3 표 4종·보건소 별표, 19쪽)의 SVG 해시를 같은 프로필 기준과
  대조한다. 기준은 분해 시작 직전 HEAD에서 debug 프로필로 1회 생성해 고정한다.
- **단계말 검증**: release 재빌드 후 0단계 785쪽 전체 해시 대조(`baseline-hashes.tsv`),
  CI와 같은 Clippy 3종 + workspace 빌드, `cargo fmt --check`, release-test 전체 회귀.
  해시 불일치가 하나라도 나오면 해당 커밋을 찾아 원인 보정 전 진행을 멈춘다.
- 측정 스크립트를 재실행해 분해 후 함수 길이를 0단계 수치와 대조해 기록한다.

## 4a. 동등성 검증 사건 기록 (2026-12-28)

커밋 A~G 완료 시점에 release 기준 원장과 debug 후보를 편람 전쪽으로 교차 대조하다
`handbook.hwp` 6쪽(138~140·149~150 등)에서 특정 텍스트 블록의 x가 −5.49px 이동한
불일치를 발견해 계획서 중단 조건에 따라 추출을 멈췄다. 판정 결과:

- 커밋 A~G를 138쪽 해시로 선형 탐색한 결과 **첫 커밋(A)부터 동일 불일치**가 나왔고,
  **분해 이전 소스(0단계 커밋)의 debug 빌드도 같은 해시**를 냈다. 즉 리팩토링 커밋은
  원인이 아니다.
- 실제 원인은 **비교 양쪽의 feature 집합 차이**다. 기준 원장은 release
  `--features native-skia` 빌드, 내부 루프 후보는 debug 기본 feature 빌드였다.
  차이가 난 줄은 latin 글자 run(`textLength` 측정값 동반)으로, skia 유무에 따라
  글꼴 측정이 달라 가로 원점이 이동한다. 한글 전용 19쪽 소형 corpus 에서는 두 빌드가
  바이트 동일해 드러나지 않았다.
- **교훈**: 동등성 비교는 프로필뿐 아니라 feature 집합까지 같은 빌드끼리만 유효하다.
- **조치**: 내부 루프는 debug·기본 feature끼리의 like-for-like 로 유지하되, 분해 이전
  소스의 debug 빌드로 편람 2종 766쪽 기준(`baseline-debug/handbook-hashes.tsv`)을
  추가 고정하고 HEAD 를 같은 조건으로 전수 대조한다. 단계말 release+native-skia
  785쪽 대조(0단계 원장)는 그대로 유지한다.

## 4b. 추출 결과 (2026-12-28)

커밋 A~J 10건으로 §3의 추출을 완료했다. 전부 동일 로직 이동이며, 커밋마다
19쪽 소형 corpus, H부터는 편람 2종 766쪽의 like-for-like 해시 동등성을 확인했다.

| 함수 | 분해 전 | 분해 후 |
| --- | ---: | ---: |
| `layout_table_cells` | 1,202줄 | **363줄** |
| `layout_table_with_wrapper_margin` | 1,318줄 | **649줄** |

- 새 단위: `select_stored_cell_fragment`, `compose_cell_paragraphs_for_layout`(+`CellParagraphComposition`),
  `cell_viewport_clip_state`(+`CellViewportClipState`), `cell_alignment_metrics`(466줄, +`CellAlignmentMetrics`),
  `cell_text_origin`, `collect_cell_frame_borders`, `try_layout_unwrapped_single_wrapper`,
  `resolve_table_row_frame`(+`TableRowFrame`), `resolve_table_grid_width`, `render_cellzone_backgrounds`.
- 계획 대비 조정 2건: ① 부작용 없는 C8 호출을 metrics 뒤(최초 소비 지점 앞)로 이동,
  ② W10 캡션 절은 #11014 병합 전까지 보류(계획 그대로). `CellPassContext` 단일 구조체
  대신 국면별 반환 구조체로 흐름을 명시했다 — 목적(암묵 공유의 시그니처화)은 동일하다.
- W2 추출에서 `enclosing_cell_ctx`를 참조로 받아 비적용 경로의 복제를 피했고, 펼침
  재귀 인자에서만 clone한다(원래 의미와 동일, 적용 경로 1회 clone 추가).
- 단계말 게이트 결과(15:04 완료, `output/pr-review/11046/stage1_gate.log`):
  fmt·Clippy 3종(48개 통합 타깃 포함)·정책 검사 통과, release+native-skia 재빌드 후
  **0단계 원장 785쪽 해시 전수 일치**, release-test 전체 회귀 **16,381건 전부 통과**
  (43건 생략). 1단계는 제출 후보 자격을 충족한다.

## 5. 중단·보류 조건

- 동등성 해시 불일치의 원인이 코드 이동 밖(기존 미정의 동작 노출 등)으로 판명되면
  해당 추출을 되돌리고 기록한다.
- `upstream/devel`에 #11014·#11017 등이 병합되면 리베이스 후 hunk 재대조·동등성 기준
  재생성 뒤 계속한다.
- 추출이 조건 복제나 새 분기 추가를 요구하면 그 국면은 이동하지 않고 사유를 남긴다.
