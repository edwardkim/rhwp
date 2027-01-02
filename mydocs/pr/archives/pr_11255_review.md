# PR #11255 검토 — Enter로 나눈 문단 뒤의 표·그림·도형

[원 PR](https://github.com/edwardkim/rhwp/pull/11255) · [이슈 #11228](https://github.com/edwardkim/rhwp/issues/11228) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 원 head `a0e2e7a8145545fd093e0235fb7de56374070b57`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 1번째로 반영했다. 이 PR을 적용할 때 충돌은 없었다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 1 | `5b32502b921d04c6575c7815ded9197e6be8b940` | `a34ffc82a7760d65f79fc1f4536fe614b7c91492` |
| 2 | `a0e2e7a8145545fd093e0235fb7de56374070b57` | `aa1fc9fdb57bccdc91756bc0f2b2909aed010178` |

## 원인과 경계 검증

문단을 나누기 전 높이가 새 줄의 이동량에 다시 포함됐다. `commands/text_editing.rs`의 `lead_taken_by_split`에서 앞부분이 이미 차지한 높이를 구해 뒤 문단에 적용할 이동량과 구분한다. 표의 행 분할은 바꾸지 않는다.

여러 줄인 문단 뒤에서 개체 앞의 문단을 나눌 때 표·그림·도형이 한 줄씩 이동하는지, 한글 저장본에서도 같은지 확인했다. 열기만 한 한 쪽의 일치율은 기준판과 같다. #11301도 같은 편집 경로를 수정하므로 그림을 새 쪽으로 넘기고 빈 문단을 되돌리는 사례를 함께 확인했다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11228_enter_before_table.rs) 2건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 1쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 99.70 / 99.71%다. 제출 TSV와 전쪽 표시값이 같다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [enter-before-table 1쪽](../assets/edit-flow-11228/panels/enter-before-table-1.png)

그림에 포함한 1쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 96.23 / 95.99%, visual_accuracy_proxy_percent는 29.50 / 27.87%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
