# #11046 2단계 구현계획서 — 전체 표 경로의 두 거인

Issue: #11046 · 2026-12-28 · [수행계획서](../plans/task_m100_11046_impl.md) · [1단계 기록](task_m100_11046_stage1.md) · 코드 기준 `113d07adf5`(1단계 완료 head)

대상: `src/renderer/layout/table_layout.rs`의
**2A** `layout_horizontal_cell_paragraphs`(L8955, 3,915줄)와
**2B** `cell_units_uncached`(L18526, 4,332줄). 1단계와 같은 **동작 보존 리팩토링**이며,
1단계 단계말 게이트(fmt·Clippy 3종·정책·release 785쪽 해시·전체 회귀 16,381건)를 통과한
상태에서 출발한다.

## 1. 열린 PR hunk 재대조 (2026-12-28)

리팩토링으로 줄 번호가 밀렸으므로 열린 PR의 hunk는 분해 이전 좌표로 환산해 대조했다.

| PR | 분해 이전 hunk | 2단계 범위와의 관계 |
| --- | --- | --- |
| #11008 | 11719 | **2A 컨트롤 루프의 Table arm 내부** → Table arm 추출은 #11008 병합 후 |
| #11017 | 16895 / 21150 / 28050 | `cell_units_for_row_cut`·**`cell_units_uncached` 본문**·`advance_row_cut_inner` → **2B 전체를 #11017 병합 후 착수** |
| #11045 | 6695 / 7568 | 2단계 범위 밖 |
| #11014 | 5598 | 1단계 보류분(W10 캡션) — 2단계와 무관 |

**작업 순서**: 2A-1(상태 구조체 + Picture/Shape/Equation arm) → 2A-2(앵커·TAC 보조 국면)
→ [#11008 병합 후] 2A-3(Table arm) → [#11017 병합 후] 2B. 각 착수 시점에 재대조한다.
병합으로 리베이스하면 동등성 기준(debug·release 원장)을 새 head에서 재생성한다.

## 2. 국면 지도

### 2A. `layout_horizontal_cell_paragraphs` (8955–12870)

| 국면 | 줄 범위 | 내용 |
| --- | --- | --- |
| S | 9011–9139 | 저장 프레임 조회·fragment cut units·square float 신호·커서 초기화 |
| P1~P3 | 9145–9276 | 문단 프레임·커서 전진·cell_context·reflow 그림 프레임 |
| P4 | 9277–9360 | 저장 문단 앵커 판정(`use_saved_cell_para_vpos`) |
| P5 | 9361–9532 | para_y 결정 사다리(sequential/stored host/단일열/저장 vpos/square stack) |
| P6 | 9533–9664 | TAC 행·줄별 폭 사전 계산(`unstored_tac_rows` 등) |
| P7 | 9665–9916 | X 원점·정렬·마진(블록 표 유무 분기 포함) |
| P8 | 9917–9992 | TAC·float 공유 가변 상태 초기화(10여 개 커서) |
| **P9** | **9993–12579** | **컨트롤 match 루프 ≈2,587줄** — Picture 9995–11193(≈1,199줄) · Shape 11194–11565(≈372줄) · Equation 11566–11643(≈78줄) · Table 11644–12578(≈935줄) |
| P10 | 12580–12752 | 조각 그림 높이·TAC 종료 간격·남은 텍스트 |
| P11~P12 | 12753–12855 | 표 컨트롤 후처리·블록 후속 흐름 |
| T | 12856–12868 | 테두리 그룹·스코프 복원 |

### 2B. `cell_units_uncached` (18526–22858)

| 국면 | 줄 범위 | 내용 |
| --- | --- | --- |
| U1 | 18538–18630 | 조기 반환 2건(단일열 흐름·빈 그림 프레임) |
| U2 | 18631–19091 | 패딩·폭·저장 프레임 판정자(≈460줄, 140줄 클로저 `is_stored_frame_rewind` 포함) |
| U3 | 19092–19273 | `append_*` helper 클로저(≈180줄) |
| **U4** | **19274–22556** | **문단 루프 ≈3,283줄** — 빈 spacer 판정 사다리(≈250줄) · 표+빈 문단 ≈1,220줄 · 표+텍스트 ≈475줄 · 일반 글줄 ≈485줄 |
| U5 | 22557–22858 | follower 정렬·저장 사다리 종점/스팬 정합(#5885/#5782)·tail frame·보존 units |

## 3. 추출 설계

### 공통 원칙 (1단계와 동일)

코드 이동과 상태의 시그니처화만 한다. 조건·수치·실행 순서를 바꾸지 않는다.
국면 간 암묵 공유(가변 지역변수)는 반환/상태 구조체로 드러낸다. 전부 같은 파일 `impl` 안.

### 3a. 2A 추출 목록 (작업 순서대로)

| 순서 | 추출(가칭) | 국면 | 비고 |
| --- | --- | --- | --- |
| 1 | `CellParaFlowState` 도입 | P8의 공유 가변 커서 | para_y·inline_x·tac_img_y·tac_seq_index·current_tac_line·prev_tac_text_pos·tac_flow_bottom·stored_tac_host_outgrown·prior_float_table_stacked·rendered_top_and_bottom_non_inline·cell_float_lanes·no_overlap placer 2종·picture_slots 등. 정확한 수집 목록은 추출 시 컴파일러 검증으로 확정 |
| 2 | `layout_cell_inline_equation` | Equation arm(78줄) | 파일럿 — 상태 구조체 소비 방식 확립 |
| 3 | `layout_cell_inline_shape` | Shape arm(372줄) | |
| 4 | `layout_cell_inline_picture` | Picture arm(1,199줄) | 2A 최대 덩어리 |
| 5 | `resolve_cell_para_anchor` | P4+P5(≈250줄) | 반환: para_y 보정·앵커 플래그 묶음 |
| 6 | `prepare_cell_tac_rows` | P6(≈130줄) | 반환: unstored_tac_rows·row_tops·line_widths |
| 보류 | `layout_cell_nested_table` | Table arm(935줄) | **#11008 병합 후** 같은 방식으로 추출 |

목표: 컨트롤 루프 본문을 `match ctrl { … => self.handler(…, &mut flow_state) }` 디스패치로
줄이고, 함수 전체를 1,000줄 미만(Table arm 추출 후 600줄대)으로 낮춘다.

### 3b. 2B 추출 목록 (#11017 병합 후 착수)

| 순서 | 추출(가칭) | 국면 |
| --- | --- | --- |
| 1 | U2 판정자 묶음을 명명 함수/구조체(`StoredCellFrameProbe`)로 승격 | U2 |
| 2 | `CellUnitProduction` 상태(units·누적 커서) 도입 + U3 클로저의 메서드화 | U3 |
| 3 | 빈 spacer 판정 사다리 추출 | U4 전반 |
| 4 | 문단 유형별 핸들러 3개(표+빈 / 표+텍스트 / 일반 글줄) | U4 |
| 5 | 저장 사다리 종점·스팬 정합(#5885/#5782) 등 후처리 추출 | U5 |

상세 경계·이름은 착수 시점의 코드로 확정하고 본 문서에 추가 기록한다.

## 3c. 2A 진행 기록 (2026-12-28)

커밋 A~E로 2A의 비보류 추출을 완료했다. 전부 동일 로직 이동이며, 커밋마다 19쪽 소형
corpus + 편람 2종 766쪽의 debug like-for-like 해시 동등성을 확인했다.

| 커밋 | 내용 |
| --- | --- |
| A `72eef23505` | 수식 arm → `layout_cell_inline_equation`, `CellParaCursors`(&mut 재차용 묶음) 도입 |
| B `c8c20aa6a2` | 도형 arm → `layout_cell_inline_shape`, `CellParaArmContext`(읽기 전용 문맥) 도입. `continue`→`return`(match가 루프 본문의 전부임을 확인) |
| C `68bf356db8` | 그림 arm(≈1,200줄) → `layout_cell_inline_picture_control`(기존 paragraph_layout 동명 메서드와 구분). 커서 5종·문맥 20종 확장, `ParagraphPictureBand` 재노출 |
| D `87641f8d52` | P4+P5 → `resolve_cell_para_anchor`(+`CellParaAnchorState` 7종) |
| E `ffde69b3c4` | P6 → `prepare_cell_tac_rows` |

- `layout_horizontal_cell_paragraphs`: **3,915 → 2,077줄** (남은 주 덩어리는 보류 중인
  Table arm 935줄 — #11008 병합 후 같은 방식으로 추출하면 1,100줄 안팎).
- 기계 이동의 함정과 대응을 기록한다: 경로 세그먼트(`::table::`)·구조체 필드 이름·범위
  `..end`·record-update `..inner_area`·클로저 매개변수 그림자(`|cell|`, `|ctx|`)·포맷
  문자열 인라인 캡처는 단순 개명으로 깨진다. 가드 정규식(콜론·점·`::` 제외), 문자열
  마스킹, DIAG 직전 지역 바인딩, 알파 개명으로 처리했고 전부 컴파일러와 해시 동등성이
  최종 검증했다.

## 3d. 리베이스와 제출 준비 (2026-12-28)

- `upstream/devel`이 #11051 통합(표·수식·쪽 나눔 6건 + 의존성 8건)으로 `525de9e056`까지
  전진해 리베이스했다. 충돌은 오늘할일 문서 1건뿐이고 **코드 커밋 21개는 전부 무충돌**
  적용됐다 — 보류 설계(Table arm·W10·2B를 열린 PR과 겹치지 않게 남긴 것)가 의도대로
  충돌을 차단했다.
- #11008·#11014·#11017·#11005가 통합 병합되어 보류 해제 조건이 충족됐다. Table arm·W10·
  2B는 이번 제출 범위에 넣지 않고 후속으로 진행한다.
- 제출 전 점검: 본인 열린 PR은 #11060(vscode) 1건 — CI 실패 없음, 새 devel 대상
  `git merge-tree --write-tree` 병합 시뮬레이션 통과.
- 새 base 기준 동등성: base를 임시 worktree에서 같은 조건으로 빌드해 debug·release
  기준 원장을 재생성하고 head와 전수 대조한다(`baseline-rebase/`,
  `stage2_gate.log`). fresh WASM 전쪽은 Native 전쪽 바이트 동일성을 근거로 재사용
  판정하며, PR 본문에 그 판정을 명시하고 reviewer 판단에 연다.

## 3e. 게이트 결함 사건 — 공유 target과 worktree의 mtime 함정 (2026-12-28)

리베이스 게이트 1차 실행에서 head 동등성 두 항목이 **무효 증거**로 판명되어 재실행했다.

- 증상: 5단계 head release 비교가 28초 만에 통과했고, release 바이너리 mtime이 base
  빌드 시각(17:04)에 머물러 있었다. 3단계 head debug도 같은 구조였다.
- 원인: base를 임시 worktree에서 공유 target으로 빌드하면 지문 시각이 빌드 시각이 되는데,
  main 작업공간 소스의 mtime은 리베이스 시각(더 과거)이라 cargo가 head 빌드를 최신으로
  오판해 no-op 처리했다. 결과적으로 "head" 비교가 **base 바이너리끼리의 비교**가 됐다.
- 유효/무효 구분: fmt·Clippy·manifest는 소스를 직접 읽으므로 head에 유효하고, 전체
  회귀는 release-test 지문이 더 오래되어 실제로 head를 재빌드·실행했으므로 유효하다
  (16,418건 통과, 43건 생략). 무효는 debug/release 동등성 두 항목뿐이다.
- 조치: 변경 파일 touch로 head를 강제 재빌드해 두 비교를 재실행하고, 바이너리 mtime을
  로그에 남겨 재발을 검출한다. **교훈: 공유 target에서 base(worktree)↔head(main)를
  오갈 때는 head 빌드 전에 변경 소스를 touch하거나 바이너리 mtime으로 실빌드를 확인한다.**

## 3f. 최종 게이트 재실행 — WSL 동결과 6단계 재개 (2026-12-28)

- devel이 `d02845265f`(#11071)로 전진해 리베이스(새 head `c54ca60d0b`) 후 전체 게이트를
  재실행했다. 1~5단계(기준 재생성 2종, head 785쪽 debug·release 전수 대조 — mtime으로
  실빌드 확인, lint·정책 체인)는 통과했으나 6단계 전체 회귀 중 WSL이 동결됐다.
- 원인 추정: dependabot 의존성 6건 교체로 release-test 프로필의 테스트 바이너리를
  대규모 재링크하는데, 병렬 14잡의 링크 메모리 합이 한도를 넘었다.
- 조치: 통과한 1~5단계 기록은 유지하고(소스·head 불변 확인) 6단계만
  `stage2_gate_phase6_resume.sh`로 재개하되 `CARGO_BUILD_JOBS=6`으로 낮췄다. 30초 간격
  메모리 추이를 `stage2_gate_mem.log`에 남겼고 최대 사용 약 6.6GB로 완주했다.
  결과 16,418건 통과·43건 생략, `ALL_GATES_PASSED`(20:48 KST).
- 이후 devel 선두 `68bab3e354`(#11070)와의 병합 시뮬레이션 무충돌을 확인하고 push했다.
  #11070의 `float_placement.rs` 변경은 본 작업의 재수출 1줄과 다른 구역이다.

## 4. 커밋 단위와 검증 (1단계 승계 + 사건 교훈 반영)

- 추출 1건 = 커밋 1개. 커밋마다 `cargo check`/`clippy -p rhwp` + **debug·기본 feature
  like-for-like** 소형 corpus 19쪽, 그리고 2단계에서는 처음부터 **편람 2종 766쪽**을
  커밋마다 대조한다(2A·2B 모두 편람이 주 소비 경로다).
- 동등성 비교는 1단계 사건 기록대로 **프로필·feature 집합이 같은 빌드끼리만** 수행한다.
- 단계말: release+native-skia 재빌드 → 0단계 785쪽 원장 전수 대조, fmt·Clippy 3종·정책
  검사, release-test 전체 회귀. 로그는 `output/pr-review/11046/stage2_gate.log`.
- 분해 전후 함수 길이를 측정 스크립트로 기록한다.

## 5. 중단·보류 조건

1단계와 동일: 원인 불명 해시 불일치 시 중단, 조건 복제가 필요해지면 해당 국면 이동 포기,
base 변경(#11008·#11017 병합) 시 재대조·기준 재생성 후 계속. Picture arm(1,199줄)은
내부가 추가로 쪼개질 수 있으나, 이번 단계에서는 arm 단위 이동까지만 하고 내부 세분화는
수치를 본 뒤 후속 판단한다.

## 3g. 2단계 완결 라운드 구현계획 (2026-12-29, PR #11072 병합 후)

보류 해제 조건이 모두 충족되어(#11008·#11014·#11017 병합 완료, #11072 병합) 남은
2단계 범위를 같은 방법론(순수 이동 + 시그니처화, 커밋당 추출 1건, 커밋별 debug
like-for-like 785쪽 해시 대조)으로 처리한다.

- base: `3142bedbc2`(#11094 표·앵커, #11095 의존성, #11113 통합 반영). 착수 시점
  재측정: `layout_horizontal_cell_paragraphs` 2,084줄(11197–13280),
  `cell_units_uncached` 4,335줄, `layout_table_with_wrapper_margin` 662줄.
- 커밋 K(2A-3): Table arm 938줄(12048–12987) → `layout_cell_nested_table`.
  기존 arm 3종과 동일한 `CellParaArmContext`/`CellParaCursors` 호출 규약.
  arm 수준 continue 없음(내부 run 루프의 continue 1건은 보존). 예상 결과: 함수
  본문 1,100줄 안팎.
- 커밋 L(W10): `layout_table_with_wrapper_margin`의 캡션 절 → 전용 메서드.
  1단계 보류분이며 경계는 착수 시점 코드로 재확정한다.
- 커밋 M~Q(2B, §3b 표의 순서): U2 `StoredCellFrameProbe` 승격 → U3
  `CellUnitProduction` 도입 → U4 빈 spacer 사다리 → U4 문단 유형별 핸들러 3개 →
  U5 저장 사다리 종점·후처리.
- 기준: base에서 debug 기준 원장(`baseline-s2b-hashes.tsv`, 785쪽)을 먼저 고정.
  기준 생성 중 소스 수정 금지(생성 시작 후 수정 시 중단·복원·재생성 — 본 라운드
  착수 시 1회 실수를 그렇게 교정했다).
- 단계말 게이트는 #11072와 동일 구성(기준 2종 재생성, head 양 프로필 785쪽 전수
  대조 + mtime 확인, lint·정책, 전체 회귀는 CARGO_BUILD_JOBS=6).

## 3h. 2단계 완결 라운드 진행 기록 (2026-12-29)

커밋과 결과(각 커밋에서 clippy 무경고·debug 785쪽 해시 일치 확인):

| 커밋 | 내용 | 수치 |
| --- | --- | --- |
| K | Table arm(938줄) → `layout_cell_nested_table` | 편람 함수 2,084→1,188줄 |
| L | W10 캡션 절(76줄) → `render_wrapper_table_caption` | wrapper 662→609줄 |
| M | U2 판정자 → `StoredCellFrameProbe`(+모듈 fn 1) | uncached 4,335→4,204줄 |
| N | U3 생산 클로저 → `CellUnitProduction`(메서드 6)+모듈 fn 5 | →3,976줄 |
| O | 빈 spacer 보존 사다리(147줄) → 메서드 | →3,840줄 |
| P1 | 표+빈 host 핸들러(1,218줄) → `produce_units_for_table_with_empty_host` | →2,654줄 |
| P2 | 표+텍스트 핸들러(476줄) → `produce_units_for_table_with_text` | →2,212줄 |
| P3 | 글줄 기본 생산 if/else → 메서드 2개(309+174줄) | →1,807줄 |
| Q | U5 후처리(299줄) → `finalize_cell_units` | →**1,519줄** |

기계 이동 함정 추가 수확(3c 카탈로그 연장):

- **조건부 말미 continue**: P1의 블록 끝 continue가 중첩 if 안(조건부)이어서, 호출부의
  무조건 `continue;`가 fall-through 경로(P2·P3로 계속)를 끊었다 — 785쪽 대조가
  편람 HWP 153·289·290쪽 차이로 즉시 검출. 핸들러를 `-> bool`(continue 신호)로
  바꿔 교정했다. **교훈: 블록 말미 continue는 들여쓰기(소속 깊이)로 조건부 여부를
  반드시 확인하고, 조건부면 신호 반환 패턴을 쓴다.**
- **if/else 쌍의 범위 오인**: 깊이 스캐너가 `} else {` 줄(한 줄에서 −1·+1)을
  통과해 if/else 전체를 한 블록으로 보고, 몸통만 잘라 `A } else { B`가 아이템
  레벨에 노출됐다("non-item in item list"). if/else는 분기별 메서드 2개로 추출했다.
- **클로저 본문 절단기의 중괄호 처리**: `rindex("};")` + 꼬리 `}` 제거 방식이
  while/if로 끝나는 본문의 닫는 괄호를 삼켰다("unclosed delimiter"). 깊이 추적으로
  헤더 줄을 찾아 `seg[header+1:-1]`을 취하는 방식으로 교정했다.

기타: 모듈 fn으로 승격한 순수 클로저(호출부 무변경)와 자리표시 타입 `()` 한 라운드로
실제 타입을 컴파일러에게 묻는 기법을 사용했다. `float_placement.rs`에
`StoredEmptySuccessorGeometry` 재수출 1줄을 추가했다(1단계 ParagraphPictureBand 선례).
기준 원장 재생성 중 소스 수정 1회는 §3g에 기록한 절차로 교정했다.

## 3i. E3 소형 프로브 라운드 (2026-12-30, 4단계 PR #11195 병합 후)

base `e530da59c3`(#11195 병합 devel 선두). 대상은 `layout_partial_table_cells`의
빈 문단 프로브 군집(≈7596..7690, 정의 6클로저+값 3)이다. 3B에서 "클로저는 수출
구조체 필드가 될 수 없다"는 사유로 비범위였던 구간을, **프로브 구조체 + 메서드화**로
해소한다.

- 캡처 없는 `unstored_shape_paragraph`는 모듈 fn으로 승격(선례: `measured_owns_block_row`).
- 수명 없는 구조체 `CellEmptyParagraphProbe { empty_paragraphs: Vec<bool>,
  empty_owners: Option<Vec<bool>>, whole_cell_cut: bool, cut_units: Option<(usize, usize)> }`
  를 엔진 빌더 `build_cell_empty_paragraph_probe(cell, table, styles, cut_units,
  &stored_empty_line_advances)`로 생성한다. cell·table·styles는 저장하지 않고 메서드
  인자로 받아 수명 주석을 피한다.
- 클로저 5종(control_owned·whole_cell_shape·overlay_rows_continue·owns·height)은
  프로브 메서드로 옮기고(캡처→필드 접근, 엔진 호출→`engine` 인자), 상호 호출은
  메서드 호출로 바꾼다. 본문은 이 치환 외 무변경.
- 3B의 E2 수입 지점(7803~7804, `&impl Fn` 2종)은 어댑터 클로저
  `&|pi| probe.owns…(self, …)`로 호환해 E2 시그니처를 건드리지 않는다.
- 후방 소비 9곳(empty_paragraphs 3·owns 4·기타)을 프로브 접근으로 개명한다.

커밋: W1(모듈 fn 승격) → W2(프로브 구조체·메서드화·호출부 개명). 검증은 기존과
동일(커밋별 clippy·debug 785쪽, 기준 `baseline-e3-hashes.tsv`, 단계말 게이트
base `e530da59c3`). 이 라운드는 순수 이동이 아니라 캡처→필드 치환을 포함하므로
785쪽 해시 일치가 필수 증거다.

### 3i 진행 기록 (2026-12-30)

| 커밋 | 내용 | 검증 |
| --- | --- | --- |
| W1 `995a376b30` | 캡처 없는 `unstored_shape_paragraph` 모듈 fn 승격(호출부 동명 무변경) | clippy 무경고·785쪽 일치 |
| W2 `55b19f8a2d` | 프로브 군집(≈95줄)을 `CellEmptyParagraphProbe` + 빌더 + 메서드 5종으로 이전, 후방 소비 9곳 개명, E2 수입 지점 어댑터 2건 | 동일 |

`layout_partial_table_cells` 2,843→2,769줄. 함정 수확: **도입 바인딩의 섀도잉** —
`let probe`가 함수 후반의 선재 지역 변수 `probe`(Option)를 가려 8254의
`probe.filter(...)`가 새 구조체로 해석됐다(E0599·E0282 4건). 타입이 달라 컴파일
오류로 드러났지만 타입 호환이면 조용한 오동작이 될 수 있었다. **새 바인딩 이름은
함수 전체의 선사용을 검색한 뒤 정한다** — `empty_probe`로 개명해 해소.

3i 보완(코드 검토 nit 반영): W3 `9ded81894d`는 단계말 게이트 4단계의 `cargo fmt --all`이
만든 기계 포맷 커밋이다(토큰 불변 — rustfmt는 토큰을 바꾸지 못한다). 게이트 체인에서
fmt 이후에 Clippy 3종·workspace 빌드·manifest(4단계), release 785쪽 대조(5단계),
전체 회귀 16,634건(6단계)이 **W3과 같은 트리에서** 실행·통과했고, debug 785쪽(3단계)은
fmt 이전 실행이지만 토큰 불변으로 유효하다. 게이트 결과: base `e530da59c3`에서
`ALL_GATES_PASSED`(23:22, `output/pr-review/11046/e3_gate.log`). 빌더가 함수 경계
너머에서 `stored_empty_line_advances[index]`를 읽게 된 점은 검토가 알린 참고 사항으로,
생산자(`stored_empty_line_advances_for_cut`)가 `cell.paragraphs.len()` 크기를 보장하는
기존 계약 그대로다.
