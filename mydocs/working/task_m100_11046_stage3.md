# #11046 3단계 구현계획 — table_partial.rs 초대형 함수 분해

2026-12-29, base `00760157ba`(#11133 병합 devel 선두, 로컬·origin·upstream 동기 확인).
(제출 전 리베이스로 최종 base는 `7acbe9e8bf`(#11142 통합 반영) — §5 참조.)

## 1. 착수 시점 측정

- `layout_partial_table_cells`: 1101–7365, **6,265줄**
- `layout_partial_table_resolved`: 7561–10370, **2,810줄**
- 두 함수가 파일(10,495줄)의 86%. 상호 재귀(cells↔resolved)는 0단계 기록과 동일하게
  유지된다 — 순수 이동으로 호출 관계를 바꾸지 않는다.

구조: cells는 셀 루프(1167~) → 문단 루프(3351–7133, 3,783줄) →
`if !is_repeated_header_cell`(4085–6886) → **컨트롤 match 루프(4227–6779, 2,553줄)**.
arm 크기: Picture 936 · Shape 245 · Equation 67 · Table 1,300. 2단계
`layout_horizontal_cell_paragraphs`와 동형 구조다.

## 2. 3A 범위 — 컨트롤 arm 4종 추출

2단계와 같은 계약으로 진행한다: 순수 코드 이동 + 상태 시그니처화, 커밋당 추출 1건,
커밋별 clippy·debug 785쪽 해시 대조(기준 `baseline-s3-hashes.tsv`, base에서 생성).

- 자유 변수 합집합 97개(쓰기 23개) 스캔 결과로 설계: 공유 읽기(~45)는
  `PartialArmContext<'a>`, 공유 &mut 커서(~13: para_y·inline_x·has_preceding_text·
  rendered_top_and_bottom_non_inline·inline_line_start·inline_tac_line·inline_tac_y·
  empty_tac_{current_line,seq_index,x,y}·wrapped_tac_flow_bottom·first_new_child)는
  `PartialArmCursors<'a>`. **arm 한 곳만 쓰는 값(특히 Table 전용 nested_*·stored_*와
  Picture 전용 slot류)은 구조체에 넣지 않고 해당 메서드의 명시 파라미터로 둔다.**
- 커밋 순서(작은 arm부터): S1 Equation(+구조체 도입) → S2 Shape → S3 Picture →
  S4 Table. 이름은 `layout_partial_cell_inline_equation` 등 2단계 명명을 따른다.
- 세부 경계·파라미터는 컴파일러 반복(E0425/E0308)으로 확정하고, 타입이 불확실한
  파라미터는 자리표시 `()` 한 라운드로 실제 타입을 묻는다(2단계 §3h 기법).

함정 점검표(§3h 카탈로그 적용): ① arm 말미 continue의 조건부 여부를 들여쓰기로
확인 — 조건부면 bool 신호 반환, 전 경로 continue면 호출부 무조건 continue.
② 깊이 스캐너의 `} else {` 통과 주의 — arm은 match 분기라 해당 없음을 재확인.
③ 문자열 마스킹·guard regex·주석 오염 정정은 2단계 스크립트 절차 재사용.

## 3. 3B·3C — 후속 국면 (이번 PR 비범위 가능)

- 3B: cells의 셀 루프 전반부(1168–3350, ~2,183줄) 판정·설정 블록 추출. 3A 후 재측정으로
  경계 확정.
- 3C: `layout_partial_table_resolved`(2,810줄) 지도화 후 분해. 상호 재귀 보존.
- 4단계(두 경로 공통 규칙 통합, 중복 287줄)는 별도 라운드.

작은 단위 회전 원칙에 따라 3A가 끝나면 게이트를 돌려 PR 후보로 만들고, 3B·3C는
분량을 보아 같은 PR 또는 후속 PR로 나눈다.

## 4. 검증·중단 조건

2단계와 동일: 기준 원장 생성 중 소스 동결, 커밋별 like-for-like 해시, 단계말 게이트
(base 재생성 2종 → head 양 프로필 785쪽+mtime → lint·정책 → 전체 회귀, 빌드 잡 6).
원인 불명 해시 불일치 시 중단, 조건 복제가 필요해지면 해당 국면 이동 포기.

## 5. 3A 진행 기록 (2026-12-29)

| 커밋 | 내용 | 결과 |
| --- | --- | --- |
| S1 | Equation arm(65줄) → `layout_partial_cell_inline_equation` | 명시 파라미터 11개 |
| S2 | Shape arm(243줄) → `layout_partial_cell_inline_shape` | `PartialArmContext`(15)·`PartialArmCursors`(6) 도입 |
| S3 | Picture arm(934줄) → `layout_partial_cell_inline_picture` | 문맥 +6·커서 +8 확장, P 전용 명시 20여 개 |
| S4 | Table arm(1,298줄) → `layout_partial_cell_nested_table` | T 전용 명시 40여 개(자리표시 12종 타입 판명) |

`layout_partial_table_cells` 6,265→**3,934줄**. 커밋마다 clippy 무경고·debug 785쪽 해시
일치. 재발 함정과 대처: `..end_line` 범위·`..inner_area` 레코드 갱신(카탈로그 기지),
루프 안 지역 `use`(VerticalAlign)의 미이동, DIAG 포맷 캡처 3종(지역 바인딩 삽입),
`&mut` 파라미터의 재차용(`&mut *cell_node`), 스코프 밖 오탐 파라미터 3건(line_height·
spacing_before·last_row — 컴파일러가 호출부 E0425로 검출, 철회). `table_layout.rs`에
`StoredMixedOpeningCellFrame` 재수출 1줄 추가(line 67 선례).

3B(셀 루프 전반부)·3C(`layout_partial_table_resolved` 2,810줄)는 작은 단위 회전
원칙에 따라 후속 PR로 분리한다.

## 6. 3B 진행 기록 (2026-12-30)

셀 루프 전반부(착수 시점 2,189줄)에서 수출 구조체 패턴(지역 텍스트 무개명 이동 +
꼬리 구조체 반환 + 호출부 해체)으로 두 묶음을 추출했다. 커밋마다 clippy 무경고·debug
785쪽 해시 일치(기준 base `1914278813`).

| 커밋 | 내용 | 수치 |
| --- | --- | --- |
| T1 | 컷·프레임 정렬 판정 사다리(529줄) → `resolve_partial_cut_frame_alignment`, 수출 23·수입 32 | cells 3,948→3,480줄 |
| T2 | 내용 높이·수직 정렬 해석(671줄) → `resolve_partial_content_heights`, 수출 11·수입 52(클로저 2 포함) | →**2,879줄** |

기법·함정 수확: ① 수출 구조체의 필드 타입은 자리표시 `()` 한 라운드로 컴파일러에게
일괄 질의(23+11필드). ② 튜플 `let (a, b) = …` 수출은 이름 스캐너가 놓친다 —
`flow_offset_limit`·`inline_flow_bottom`을 컴파일러 E0425로 수습. ③ 클로저 수출은
구조체 필드가 될 수 없다 — E3(빈 문단 프로브, 수출 13 중 클로저 3)은 이번 라운드
비범위로 두고, E2가 쓰는 클로저 2종은 `impl Fn` 수입으로 전달. ④ 비-Copy Option
수출을 뒤에서 다시 쓰면 호출로의 값 이동이 E0382를 낳는다 — 참조 전달로 교정.
⑤ 지역 `use`(VerticalAlign)가 구간과 함께 이동하면 잔류 사용처가 깨진다 — 함수
머리에 복원. 같은 타입 재수출 1줄(`StoredMixedOpeningFrame`)을 table_layout.rs에 추가.

잔여: E3(156줄)와 기타 소형 판정은 후속 라운드, 3C(`layout_partial_table_resolved`
2,810줄)는 별도 PR.

## 7. 3C 구현계획 — layout_partial_table_resolved 분해 (2026-12-30)

base `d78be20395`(#11168 병합 devel 선두). 대상 `layout_partial_table_resolved`
2,810줄. 3B에서 검증된 수출 구조체 패턴을 그대로 쓰며, 커밋 단위 검증(clippy·debug
785쪽 해시, 기준 `baseline-s3c-hashes.tsv`)과 함정 점검표(§3h·§6)를 적용한다.

사전 지도(3B head 기준 좌표, 착수 시 재측정):

| 구간 | 내용 | 규모 | 커밋 |
| --- | --- | --- | --- |
| R1 | 세로 오프셋·outer-top 재개 판정 사다리 → `y_start` | ~440줄 | U1 |
| R2 | 열/행 기하와 `resolved_row_heights` 해석 | ~450줄 | U2 |
| R3 | 센터·저장 프레임 판정(centered_span·terminal frame 등) | ~330줄 | 분량 보아 U3 |
| R4 | saved/accepted 개방 프레임 판정 | ~270줄 | 분량 보아 U4 |
| R5 | `if parent_owned` 단일 블록 | 339줄 | 분량 보아 U5 |

1라운드 범위는 R1+R2를 기본으로 하고, 수렴 속도를 보아 R3~R5를 같은 PR에 더하거나
후속으로 나눈다. 상호 재귀(cells↔resolved)는 fn 내부 구간 이동이라 영향 없다.
오늘할일 기록은 A.0에 따라 devel 미접촉 경계에 배치하고 push 전 merge-tree 0을
확인한다.

## 8. 3C 진행 기록 (2026-12-30)

수출 구조체 패턴으로 R1~R5를 전부 추출했다. 커밋마다 clippy 무경고·debug 785쪽 해시
일치(기준 base `d78be20395`).

| 커밋 | 내용 | 수치 |
| --- | --- | --- |
| U1 | outer-top 재개 사다리(439줄) → `resolve_partial_opening_y_start`, 수출 8 | resolved 2,810→2,405줄 |
| U2 | 열/행 기하·행 높이(444줄) → `resolve_partial_row_geometry`, 수출 6 | →1,985줄 |
| U3 | 센터·저장 프레임(330줄) → `resolve_partial_center_frames`, 수출 5 | →1,687줄 |
| U4 | saved/accepted 개방 프레임(263줄) → `resolve_partial_saved_opening_frames`, 수출 4 | →1,462줄 |
| U5 | parent_owned 테두리 덮어쓰기(339줄) → `overwrite_partial_parent_borders` | →**1,156줄** |

수확: ① `y_start`처럼 함수 파라미터를 지역 let이 shadow하는 수출은 "수입+수출 동명"
으로 처리하면 원 의미가 보존된다. ② `owns_block_row`처럼 캡처 1개짜리 클로저 수출은
모듈 fn(`measured_owns_block_row`)으로 승격하고 호출부를 개명한다. ③ &mut 파라미터를
본문이 다시 `&mut x`로 빌리면 `&mut *x` 재참조로, 호출부가 소유 지역이면 `&mut x`
그대로 — E0596/E0614가 양방향을 정확히 가려 준다. ④ 수출 구조체 자리표시 타입
라운드는 이번에도 전 타입을 한 번에 판명했다(총 23필드).

3C로 3단계의 두 초대형 함수 분해가 모두 끝났다. 잔여는 E3 소형 프로브(2B)와
4단계(공통 규칙 통합)다.
