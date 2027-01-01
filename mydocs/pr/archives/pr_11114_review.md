# PR #11114 검토 — 빈 문단의 표 분할과 이어받기 뒤의 그림

[원 PR](https://github.com/edwardkim/rhwp/pull/11114) · [이슈 #11098](https://github.com/edwardkim/rhwp/issues/11098) · [공통 검증](../assets/table-pair-20270101/README.md)

## 원 기여와 적용 순서

turbobit의 `f0e8f1bcddd8c402035e59313af4e8eeb6dda202`을 [#11109](pr_11109_review.md) 다음에 검토했다.
같은 자리에 넣은 새 표와 붙인 표가 공통 조판 경로를 사용한다.

| 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 4 | `c4019c037e0b67afd2f270783f4f3f8b37846bef` | `179541a67c` |
| 5 | `90e6bfcc7a368d518faf1687e30c071d5303fc6d` | `8494afff37` |

`7acbe9e8bf`를 병합한 원 head 자체는 제외했다. `deferred_float.rs`의 충돌은 기준판의 `restarted_below`를 유지하고 빈 문단에 한해 위 간격을 제외하는 방식으로 해소했다.

## 분할과 배치

- `typeset/table/block/entry.rs`에서 `deferred_float::try_defer`가 첫 행의 최소 줄 높이와 패딩, 위아래 바깥 여백을 남은 높이와 비교한다. 실제 원점을 계산하는 `computed_host_frame.rs`와 같은 `computed_empty_table_host`일 때만 문단 위 간격을 중복 산입하지 않는다. 본문이 있거나 저장된 후속 흐름이 아래에서 재개되는 경우의 이월 조건은 유지한다.
- 한 행도 들어가지 않으면 다음 쪽에서 시작하는 #7620 대조군을 확인했다. 들어가면 기존 `continuation/fragment/emit.rs`의 행 범위와 점유 높이가 `PartialTable`에 반영되고 `layout/table_partial.rs`의 `layout_partial_table`이 그 조각을 배치한다. 이번 수정에서는 행 내부 컷과 rowspan의 높이 계산을 변경하지 않았다.
- [안내서](../../../samples/issue10204/special_education_statistics_guide_2026.hwpx)에 `create_table_native(0, 1, 2, rows, 2)`로 표를 넣었다. 1쪽은 0..1행, 2쪽은 1..rows행이다. 행이 중복되거나 빠지지 않으며 표 다음의 빈 줄과 날짜가 이어진다. 2행은 92쪽, 3·4행은 93쪽이다. [단계별 쪽과 로고 소속](../assets/table-pair-20270101/rows.tsv)에서 빈 칸은 기준판의 표 전체 이월을 뜻한다.

## 메인테이너 보정

기여자 수정만 적용하면 3행 표를 HWP로 다시 열 때 로고가 3쪽에서 2쪽으로 당겨져 92쪽이 됐다.
2쪽의 점유 높이는 701.5px이고 본문 높이는 918.4px이다. 그림 문단의 위 간격 20,000 HWPUNIT가 앞 줄 끝에서 잘못 차감되어 434.8px만 사용한 것으로 처리됐다. 인쇄본의 3쪽 로고를 독립 기준으로 삼았다.

1. `10ccd4305d`에서 저장 위치가 되감겨 앞 줄 끝을 대용할 때 위 간격을 차감하는 경로를 보정했다.
2. `c3baf8b9b5`에서 `paragraph/flow.rs`가 분할 직후 간격이 확정된 실제 빈 줄을 안내 문단으로 흡수하지 않도록 했다. 캡션 없이 저장 줄을 채우는 인라인 그림의 바깥 높이도 공통 줄 판정에 포함했다. [회귀 검사](../../../tests/cases/issue_11098_rowbreak_empty_host_spacing.rs)에 행 소속과 로고의 쪽을 함께 고정했다.
3. 첫 보정에서 [#10877의 제목 반례](pr_10905_review.md) 두 건이 실패했다. `f9b515af07`에서는 `height_cursor.rs`가 그림만 있는 줄의 저장 원점을 `stored_column_top_spacing_before`로 검증한다. `typeset/paragraph.rs`와 배치 단계가 사용하는 조건과 일치하는 경우에만 앞 줄 끝에서의 선차감을 생략한다. 제목, 간격과 맞지 않는 되감김, 흐름을 밀지 않는 배경 그림을 포함한 대조군 6건이 통과했다.

기준판과 보정 전 통합판이 각각 저장한 2·3·4행 HWP 6건을 새 엔진으로 열었다. 편집 중, HWP, Studio HWP, HWPX에서 로고는 2행일 때 2쪽, 3·4행일 때 3쪽이다. 3행의 HWP·Studio HWP 두 번째 저장에서도 93쪽을 유지했다. [실물 출력 비교](../assets/table-pair-20270101/controls.tsv)는 기준판과 최종 후보의 저장본을 대상으로 했다. 원 작성자의 2,831개 열기·8,553건 편집 조사는 원 PR 근거로 구분한다.

## 공개 자료 대조

[공개 HWP](../../../samples/rowbreak-empty-host/rowbreak-empty-host.hwp)와 [한글 2024 PDF](../../../pdf/rowbreak-empty-host/rowbreak-empty-host-2024.pdf)에서 1쪽 아래의 첫 행과 2쪽 위의 나머지 두 행, 뒤 문단을 대조했다.
[Native](../assets/table-pair-20270101/empty-native-p1.png)와 [fresh WASM](../assets/table-pair-20270101/empty-wasm-p1.png)의 두 쪽 모두 2px raw 100.00%다. [원 제출값보다 낮은 쪽은 없다](../assets/table-pair-20270101/scores.tsv). 로컬 보정본을 통합 PR에 포함하며 승인·병합 판정은 별도로 남긴다.

## 통합 검토 결과

[통합 PR #11312 검토](pr_11312_review.md)에서 보정본을 승인했다. 제출 커밋의 필수 CI가 통과했다.
