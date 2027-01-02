# PR #11314 검토 — 편집으로 밀린 여러 쪽 표의 첫 조각과 재저장

[원 PR](https://github.com/edwardkim/rhwp/pull/11314) · [이슈 #11272](https://github.com/edwardkim/rhwp/issues/11272) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 병합 전 head `2a9159df494b2525a6ff00d19e8131177a88d001`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 8번째로 반영했다. #11314의 두 번째 커밋에서 `height_measurer.rs`가 #11333과 충돌했다. 적용 커밋 `91c507a7d4`에서 병합 칸의 줄을 다시 짠 경우와 표 밖만 편집한 경우를 구분해 두 규칙을 보존했다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 19 | `880c5dc51a5f9525028fa729240dc177547951b3` | `1bf7c14051e4d40875e4afb9dcd2251e6e7e8c3d` |
| 20 | `28a17538afba231e5318fd1239b4895d73b45cb3` | `91c507a7d4141a000ec12df737027cd235c08b9a` |
| 21 | `2a9159df494b2525a6ff00d19e8131177a88d001` | `12587c655d0ff787fa462cc1b98fb713f3948cf6` |

검토 중 기여자가 기준판을 병합해 원 head가 `0dc56c8d3a53453f3f0d94324bdac309a1db3973`으로 바뀌었다. 기능 커밋 3건의 SHA는 그대로다. 병합 커밋은 체리픽에 포함하지 않았다.

## 원인과 경계 검증

표가 이동하면 `continuation/fragment/budget.rs`가 지금 남은 높이로 첫 컷을 정한다. `layout/table_layout/stored_page_unit_frames.rs`와 `stored_intra_paragraph_frame.rs`에서 낡은 첫 조각을 재사용하지 않고 셀 유닛도 다시 만든다. 표 밖만 바뀐 경우 `model/table.rs`, `height_measurer.rs`와 `table_layout.rs`에서 저장된 행 높이를 유지한다. 첫 조각이 달라지는 편집과 표 뒤만 편집한 반례를 구분했다.

연속된 표를 3회 Enter로 밀면 첫 표가 1~3쪽, 다음 표가 3~4쪽을 사용한다. 저장 때 두 번째 표의 원점을 마지막 조각에서 다시 쓰면 편집 직후 4쪽이 재열기 5쪽으로 바뀌었다. `tac_host_rows.rs`의 `write_table_follower`는 앞 표 뒤에 배치한 문단의 첫 조각을 유지한다. `page_opens_with_detached_table`은 실제 단의 배치 기록과 다음 문단의 위치 역전을 확인해 2,668 HU 오프셋의 중복 적용을 막는다. 내용 컷이나 표 높이를 줄이지 않는다.

[선행 #11224](pr_11224_review.md)의 저장 경로와 [#11246](https://github.com/edwardkim/rhwp/pull/11246)의 통합 결과도 확인했다. 연속 표의 행 순서·소속·뒤 문단을 두 번 저장해 대조했다. 관세청 AEO 9쪽 중 7쪽 표와 뒤 글은 그대로다. 이미 5쪽으로 저장된 파일을 자동 변환하거나 #11254·#11281 전체를 해결한다는 범위는 아니다.

첫 보정 `38cb176866`을 #11333 위에 적용한 뒤에는 Enter 3회 직후부터 5쪽이었다. 저장·재열기의 차이만 검사하면 놓칠 수 있다. 둘째 표의 위 캡션 24.67px를 이미 따로 예약했는데도 저장 행의 경계를 거부했다. 남은 333.15px에 행 전체 417.19px는 맞지 않아도 글줄 13.33px와 패딩 3.76px는 들어간다. 독립 인쇄본은 이 표가 3쪽부터 시작한다.

`c39541aa60`에서 `stored_table_source.rs`의 원본 셀 판정과 표 전체 판정을 분리했다. `table_row_heights.rs`의 높이 측정과 `table_layout.rs` 및 `stored_span_content.rs`의 실제 배치가 같은 저장 행 경계를 쓰게 했다. 별도 높이로 처리하는 위·아래 캡션만 행 분할에 허용한다. 좌우 캡션·중첩 표·셀 재조판의 제한과 표 전체의 수용 판정은 유지했다. Enter 2·3회와 인라인 표 3,000·4,000·5,000 HU를 대조했다. 보정 전 집중 139건 중 1건이 실패했고, 보정 후 모두 통과했다. `808d763a92`는 #11314 충돌 구간의 공백과 줄바꿈만 정리했다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11272_moved_split_table_opening.rs) 3건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 4쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 100.00 / 100.00%다. 제출 TSV와 전쪽 표시값이 같다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [moved-split-table-opening 1-4쪽](../assets/edit-flow-11228/panels/moved-split-table-opening-1-4.png)
- [aeo 7쪽](../assets/edit-flow-11228/panels/aeo-7.png)

그림에 포함한 5쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 86.68 / 85.56%, visual_accuracy_proxy_percent는 26.38 / 21.67%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
