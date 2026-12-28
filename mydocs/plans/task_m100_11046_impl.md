# #11046 렌더러 레이아웃 초대형 함수 분해 수행계획서

Issue: #11046 · 2026-12-28 · [이슈 #11046](https://github.com/edwardkim/rhwp/issues/11046) · 선행 설계 [#11012 보고서](../report/task_m100_11012_report.md) · 브랜치 `task/11046-layout-giant-fn-split` (기준 `9e96b23e11`)

## 목표

#11012 크레이트 분리 구현에 앞서, 렌더러 증가의 주 원인으로 확인된 초대형 함수를 분해하고
표 배치 두 경로의 중복 규칙을 공통 결과 소비 구조로 정리한다. **조판 출력은 바꾸지 않는다.**
리팩토링 거버넌스(SOLID + 복잡도)와 조판 수정 원칙(측정·배치의 공통 결과 소비)을 적용한다.

## 조사 근거 (2026-12-28, devel `6e079f39b5` 기준)

- v0.9.1→v0.9.3에서 `src/renderer` 원본 +2,622,141바이트. 약 70%가 비주석 제품 코드이고
  기존 파일 비대화가 +2,265,545바이트(85%)를 차지했다. 같은 기간 커밋 수는
  `layout/table_layout.rs` 145회, `layout.rs` 124회, `float_placement.rs` 117회였다.
- 초대형 함수(중괄호 추적 근사): `layout_partial_table_cells` 6,244줄,
  `cell_units_uncached` 4,332줄, `layout_horizontal_cell_paragraphs` 3,915줄,
  `layout_partial_table_resolved` 2,810줄, `layout_table_with_wrapper_margin` 1,318줄,
  `layout_table_cells` 1,202줄.
- 전체 표(`table_layout.rs`)와 부분 표(`table_partial.rs`) 경로가 40자 이상 동일 줄
  287개를 공유한다.

## 단계

| 단계 | 내용 | 완료 기준 |
| --- | --- | --- |
| 0. 기준 고정 | 측정 스크립트로 함수·파일 크기, 두 경로 중복 줄을 기록한다. 대상 함수별로 `생산 결과 → 측정 소비 → 배치 소비` 경로를 코드 위치로 추적해 분해 경계 후보를 적는다. 동등성 비교용 기준 출력(대상 corpus의 Native SVG/PNG 해시와 전쪽 TSV)을 분해 전 HEAD에서 고정한다. | 기준 수치·경로 추적·기준 출력이 `output/pr-review/11046/`과 작업 문서에 남는다. |
| 1. 파일럿 분해 | `table_layout.rs`의 `layout_table_with_wrapper_margin`(1,318줄)·`layout_table_cells`(1,202줄)를 단계 함수로 분해해 분해 방식·검증 파이프라인을 확립한다. | 동등성 검증 통과. 분해 방식·명명 규칙이 작업 문서에 기록된다. |
| 2. 전체 표 경로 | `layout_horizontal_cell_paragraphs`(3,915줄), `cell_units_uncached`(4,332줄) 분해. | 동등성 검증 통과, 함수별 상한 이하로 분해. |
| 3. 부분 표 경로 | `layout_partial_table_resolved`(2,810줄), `layout_partial_table_cells`(6,244줄) 분해. | 동등성 검증 통과. |
| 4. 공통 규칙 통합 | 동일 줄 287개를 기준으로 두 경로가 공유하는 규칙을 공통 helper·공통 결과로 추출한다. 한 경로 전용 제한을 다른 경로에 복제하지 않는다. | 중복 줄 수 감소를 수치로 기록, 동등성 검증 통과. |

각 단계는 독립 커밋·독립 제출 후보로 유지한다(작은 단위 회전). 단계 착수 시마다 열린
PR의 변경 파일과 재대조하고, 겹치는 기여가 병합 가능하면 그쪽을 먼저 반영한 뒤 리베이스한다.
진행 중 PR은 임의로 갱신하지 않는다.

## 단계별 공통 검증

1. `cargo fmt` + CI와 같은 Clippy 3종 + workspace 빌드 (local_validation 4.3).
2. Rust 전체 회귀(release-test 프로필).
3. **동등성 검증**: 분해 전 기준 출력과 분해 후 출력의 corpus 전쪽 비교. 해시 불일치 쪽은
   TSV·overlay로 원인을 확인하고, 의도하지 않은 차이가 하나라도 남으면 해당 단계를 보류한다.
   동등성 비교는 이번 리팩토링의 일회성 증거이며 해시를 회귀 테스트로 고정하지 않는다.
4. 제출 후보 확정 시 조판 영향 변경 절차 적용: Native/fresh WASM Visual Sweep·전쪽 TSV,
   행정업무운영 편람 HWPX Native 383쪽 정본 대조(`--handbook-gate` 또는 동일 조건 TSV),
   CI와 같은 Native Skia 사전 검사.

## 중단 조건

- 동등성 검증에서 원인 불명의 출력 차이가 남는다.
- 분해가 한 경로 전용 보정의 복제나 특정 문서 조건 분기를 새로 요구한다.
- 열린 PR과의 충돌 면적이 단계 분할로도 줄지 않는다(해당 단계만 보류하고 순서를 조정한다).

## 비범위

- 조판 규칙·출력의 의도적 변경, 크레이트 분리 자체(#11012 후속), 인라인 테스트 재배치,
  생성 데이터 소스 제외(별도 이슈 후보), `layout.rs`·`float_placement.rs`의 추가 분해(후속 판단).

## 산출물

- 단계별 작업 문서 `mydocs/working/task_m100_11046_stage{N}.md`, 최종 보고서
  `mydocs/report/task_m100_11046_report.md`.
- 분해 전후 함수·파일 크기와 중복 줄 수의 수치 대조, 동등성 검증 증적.
