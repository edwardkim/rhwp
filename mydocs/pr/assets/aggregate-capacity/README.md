# 골재채취 능력평가 결과표의 첫 제목 행

[문서 이슈 #1184](https://github.com/planet6897/rhwp-issue-docs/issues/1184)의
[원본 HWP](../../../../samples/aggregate-capacity/251926.hwp)와
[한컴 2024 인쇄본](../../../../pdf/aggregate-capacity/251926-2024.pdf)을 비교했다.
인쇄본의 1쪽은 표지다. 2~4쪽에는 ‘골재채취업’과 ‘등록번호’가 같은 제목 셀 안에 두 줄로 표시된다.

## 분할 원인과 수정

원본의 15번 문단에 있는 25행 10열 표는 TABLE 속성 0x0600000e로 제목 반복을 지정한다.
첫 행의 아홉 셀에는 모두 LIST_HEADER의 제목 셀 비트 0x0004가 있다.
첫 조각 높이 41,875 HU는 제목 행 4,235 HU와 본문 열 행(각 3,764 HU)의 합이다.

[PR #1717](https://github.com/edwardkim/rhwp/pull/1717)의 선두 제목 행 처리와
[PR #10496](https://github.com/edwardkim/rhwp/pull/10496)의 행 분할 처리가 반영된
`f6b98eddf30265ef308cd05471065ca655442e9b`에서 재현했다.
표지의 남은 높이는 41.6px이고 첫 행은 56.5px였다. 최소 내용 높이 19.8px가 들어가므로
일반 분할과 강제 분할이 모두 허용됐다. 실제로 39.68px짜리 조각이 표지에 남았다.
2쪽은 0행의 나머지에서 시작하므로 시작 행보다 앞선 제목 행이 없었다.
제목 셀의 둘째 줄만 남고 11번 항목까지 2쪽에 배치됐다.

수정 커밋 `c9dd1b915b75c65ff4149f7360e0831004c04541`에서 다음 경로를 확인했다.

1. [prepare.rs](../../../../src/renderer/typeset/table/block/prepare.rs)에서 첫 조각의 부가 높이를 뺀
   `fresh_row_budget`과 첫 행의 점유 높이 `atomic_band_h`를 대조한다.
   다음 단에 온전히 들어가는 다행 표의 첫 반복 제목 행은 `intra_row_cut_here`에서 일반·강제 분할을 함께 막는다.
   남은 공간이 부족하면 `advance_column_or_new_page`로 넘겨 0행부터 시작한다.
   제목 반복을 끄거나 첫 행에 제목 셀이 없는 경우, 단일 행, 새 단보다 높은 행,
   저장된 내부 쪽 경계가 있는 경우에는 기존 분할 판정을 유지한다.
2. [budget.rs](../../../../src/renderer/typeset/table/continuation/fragment/budget.rs)는
   `leading_header_rows` 중 시작 행보다 앞선 행의 높이를 먼저 예약한다.
   [emit.rs](../../../../src/renderer/typeset/table/continuation/fragment/emit.rs)는
   수용한 본문 높이와 반복 제목 높이를 조각 높이에 반영한다.
   `RHWP_DIAG_SCAN`에서 2쪽의 행 범위는 `0..11`, 3쪽은 `11..21`이고
   반복 제목을 포함한 두 조각의 실제 높이는 각각 558.33px였다.
3. [table_partial.rs](../../../../src/renderer/layout/table_partial.rs)가 이어지는 쪽에 선두 제목 행을 배치한다.
   마지막 쪽에는 제목과 21~22번 항목 및 집계 행이 남는다.
   행 내부의 절단 위치, 병합 셀 점유 높이 및 마지막 조각의 처리 방식은 그대로다.

## 전쪽 비교

2026-12-21에 `visual_sweep.py --silhouette-only --dpi 96 --compat 2024`로 측정했다.
수치는 색상 경계 보정 전 2px 내용 실루엣 일치율인 `silhouette_raw_match_percent`다.
Native Skia와 Chrome의 새 최적화 WASM에 공급한 글꼴 24개 파일의 경로와 SHA-256이 일치했다.

| 쪽 | [수정 전 Native](before.tsv) | [수정 후 Native](native.tsv) | [fresh WASM](wasm.tsv) | 인쇄본과 비교한 내용 |
|---|---:|---:|---:|---|
| 1 | 86.02% | 98.27% | 98.37% | 표 조각 없는 표지 |
| 2 | 34.81% | 99.22% | 99.28% | 제목 전체와 1~10번 |
| 3 | 69.75% | 99.21% | 99.27% | 반복 제목과 11~20번 |
| 4 | 68.10% | 98.59% | 98.65% | 반복 제목과 21~22번, 총계 한 번 |

표지와 첫 표의 비교 이미지는 [Native 1쪽](native-review-001.png), [Native 2쪽](native-review-002.png),
[WASM 1쪽](wasm-review-001.png), [WASM 2쪽](wasm-review-002.png)에 있다.
Native 렌더 트리에서 제목을 제외한 셀 203개의 행·열 쌍이 중복되지 않았고,
내용이 있는 셀의 공백을 제외한 문자열은 모두 인쇄본의 해당 쪽에서 확인됐다.

## 회귀와 대조군

- Ubuntu에서 저장소 공개 글꼴 5개만 노출하고 [새 검사](../../../../tests/cases/aggregate_repeated_header.rs)와
  #4599 및 #7288 관련 검사 6개를 함께 실행했다. 수정 전에는 표지의 제목 행 조각 때문에 새 검사만 실패했다.
  수정 후 7개 모두 통과했다. 쪽수, 반복 제목, 첫 열의 순서와 겹침, 마지막 총계를 검사한다.
- 제목 반복 해제본과 첫 행 제목 표시 제거본 각 4쪽, `1790387_rowspan_header_repeat.hwpx` 4쪽,
  `table_scattered_header_rowbreak.hwpx` 52쪽의 Native PNG와 렌더 트리는 수정 전후 64쪽 모두 동일했다.
- [행정업무운영 편람 HWPX Native 383쪽](handbook.tsv)은 정본 검사에서 최저 99.97%로 통과했다.
