# PR #11273 검토 — 쪽 끝에 걸친 표의 빈 아랫부분

[원 PR](https://github.com/edwardkim/rhwp/pull/11273) · [이슈 #11231](https://github.com/edwardkim/rhwp/issues/11231) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 원 head `2e9cb1c2726400439c5647eae477a32cc6d0d6c4`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 2번째로 반영했다. 이 PR을 적용할 때 충돌은 없었다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 3 | `eaf102ccc63c417bbcdfe0e1a427108327760b5c` | `cbf24913c8925a1cb87c8fdb1fe427a267d383b2` |
| 4 | `2e9cb1c2726400439c5647eae477a32cc6d0d6c4` | `535f72620483819e5bb458b7c2d703288a3db40c` |

## 원인과 경계 검증

표의 전체 높이가 남은 공간보다 커도 내용과 패딩은 다 들어갈 수 있다. `typeset/table/block/entry.rs`에서 문단 위 간격을 뺀 잔여 높이로 `advance_row_cut_for_physical_band`를 실행한다. 끝 컷이 있으면서 내용이 모두 소진되고 최대 패딩까지 들어가는 경우만 표 전체의 이월을 막는다.

`scan/runner/row_step.rs`에서 점유량을 계산한 뒤 `continuation/fragment/emit.rs`에서 남은 시작 행 높이가 있을 때 다음 단으로 넘긴다. 남은 조각이 없으면 같은 쪽의 뒤 본문이 표 영역을 피해야 한다. 첫 행의 글까지 넘치는 일반 분할과 빈 부분만 잘리는 경우를 구분했다. 열기·편집·재열기에서 표 끝과 다음 글을 확인했다. 인쇄본 10쪽이 두 경로에서 모두 100.00%다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11231_blank_row_tail_at_page_end.rs) 2건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 10쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 100.00 / 100.00%다. 제출 TSV와 전쪽 표시값이 같다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [table-blank-tail-at-page-end 1-4쪽](../assets/edit-flow-11228/panels/table-blank-tail-at-page-end-1-4.png)
- [table-blank-tail-at-page-end 5-8쪽](../assets/edit-flow-11228/panels/table-blank-tail-at-page-end-5-8.png)
- [table-blank-tail-at-page-end 9-10쪽](../assets/edit-flow-11228/panels/table-blank-tail-at-page-end-9-10.png)

그림에 포함한 10쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 98.74 / 98.66%, visual_accuracy_proxy_percent는 20.90 / 16.77%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
