# #11046 4단계 구현계획 — 두 경로 공통 규칙 통합

2026-12-30, base `b0540a9e58`(#11182 병합 devel 선두, 로컬·upstream 동기 확인).

## 1. 착수 시점 측정

1~3단계 재편 후 `table_layout.rs`와 `table_partial.rs`의 교차 중복을 재측정했다.
줄 단위(≥40자, 주석 제외) 중복은 414줄이지만 대부분 profile 질의·타입 경로 같은
관용구다. 통합 대상은 **비주석 10줄 이상 연속 일치 블록 18개, 합 215줄**이다.

## 2. 방법론

- 블록 쌍이 토큰 동일함을 확인한 뒤, 공통 helper 하나로 올리고 **양쪽 모두** 그
  helper를 소비하게 한다(조판 원칙의 "같은 규칙은 공통 결과를 소비"를 코드로 집행).
- helper 위치는 두 파일이 같은 `renderer::layout` 모듈이므로 `table_layout.rs`의
  `pub(super)` 항목으로 두거나, 뭉치가 커지면 공용 하위 모듈로 분리한다.
- 커밋당 통합 1묶음, 커밋별 clippy·debug 785쪽 해시 대조(기준 `baseline-s4-hashes.tsv`).
  두 사본이 미묘하게 다르면 통합하지 않고 차이를 기록한다 — 통합은 동일 사본에만.

## 3. 대상과 비범위

| 커밋 | 블록 | 내용 | 규모 |
| --- | --- | --- | --- |
| V1 | B4+B13 | 수식 EquationNode 조립(PaintParts→RenderNode) — 두 Equation arm 공유 | 23줄×2 |
| V2 | B2+B9 | TAC 개체 슬롯 수집(가용 폭 계산+for_each 슬롯 적재) | 29줄×2 |
| V3 | B15+B17 | 문단 번호 적용(apply_paragraph_numbering 관용구) — layout 2곳+partial 1곳 | 10줄×3 |
| V4 | B6 | `collapse_stored_wrap_spacers` 판정 | 12줄×2 |
| V5 | B11 | 캡션 높이·간격 계산 | 10줄×2 |
| V6 | B18 | `render_cell_background` 호출 묶음 | 10줄×2 |

비범위(식 조각·호출 배관이라 helper화가 부자연): B1(21줄, 루프 중간 수용 판정 조각),
B3(or_else 원점 사상 식), B5·B7·B10·B12·B14·B16(arm 내부 관용 조각), B8(인자 나열).
사유와 좌표를 본 문서에 남기고, 필요해지면 후속에서 상위 단위째 재검토한다.

구현 중 재분류 2건: **V3(B15+B17)**은 핵심이 이미 공통 메서드
`apply_paragraph_numbering` 호출이고 주변 가드가 경로별로 다르다(일반:
`start_line == 0 && end_line > start_line`·`is_last_para`는 `composed_paras.len()`
기준, partial: `start_line == 0`·`last_rendered_para_idx` 기준) — 통합할 사본이
없어 비범위. **V6(B18)**도 이미 공통 메서드 `render_cell_background`를 소비하는
호출 배관으로, 호출부마다 인자 식이 달라 비범위.

## 4. 검증·중단 조건

1~3단계와 동일: 기준 생성 중 소스 동결, 커밋별 like-for-like 785쪽 해시, 단계말
게이트(기준 2종 재생성 → head 양 프로필 785쪽+mtime → lint·정책 → 전체 회귀,
빌드 잡 6). 사본 간 차이 발견 시 해당 묶음 통합 포기·기록. 오늘할일 기록은 A.0
배치와 push 전 merge-tree 0 검사를 따른다.

## 5. 구현 기록

| 커밋 | 내용 | 검증 |
| --- | --- | --- |
| V1 | `build_cell_equation_node` — 두 Equation arm의 EquationNode 조립 23줄×2 통합. 유일한 차이(para_index 공급원: 일반 `table_meta.map(\|(pi, _)\| pi)`, partial `Some(para_index)`)를 파라미터화 | clippy 무경고·785쪽 일치 |
| V2 | `collect_unstored_tac_rows` — 저장 줄 없는 TAC 슬롯 수집+행 시작 y 29줄×2 통합. 줄별 폭 합산은 소유 판별 출처(`stored_control_lines` vs `control_lines`)와 벡터 크기 계산이 달라 호출부 보존 | 동일 |
| V4 | `should_collapse_stored_wrap_spacers` — (table, cell)→bool 판정 12줄×2 통합 | 동일 |
| V5 | `caption_height_and_spacing` — 캡션 높이·간격 (f64, f64) 10줄×2 통합. 가드(일반: 렌더 여부, partial: 첫/마지막 조각)는 호출부 보존 | 동일 |

수확: 4단계의 통합 가능 판별 기준이 섰다 — (1) 이미 공통 메서드를 소비하는 호출
배관은 대상이 아니다(V3·V6). (2) 토큰 동일 사본이라도 주변 가드가 경로 의미를
담으면 가드는 호출부에 남긴다(V5). (3) 사본의 차이가 한 값의 공급원뿐이면
파라미터화로 통합한다(V1).
