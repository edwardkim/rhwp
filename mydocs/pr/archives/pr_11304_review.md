# PR #11304 검토 — 앞 쪽에서 넘어온 그림 아래의 쪽 시작

[원 PR](https://github.com/edwardkim/rhwp/pull/11304) · [이슈 #11289](https://github.com/edwardkim/rhwp/issues/11289) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 원 head `401bf78bd406fa4d3e8b55c393aba8f2e82a18d8`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 5번째로 반영했다. 이 PR을 적용할 때 충돌은 없었다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 9 | `d97fdec68e5fbc009769265ae4ee292a61f1b3b7` | `1f34f134474ccdd9ab4890ec4fafa73fa2ac0e6b` |
| 10 | `401bf78bd406fa4d3e8b55c393aba8f2e82a18d8` | `f8a41d65e52c9a3694feaad27f37fe6d0658be49` |

## 원인과 경계 검증

앞 쪽 문단이 소유하는 그림이 다음 쪽을 열면 그 아래 첫 문단의 위 간격이 수용 높이에만 더해지거나, 저장 줄에서 쪽 시작을 놓쳤다. `float_placement.rs`의 `line_below_carried_picture`와 `typeset/state.rs`의 소유 판정을 거쳐 `height_cursor.rs`와 `layout.rs`가 같은 시작점을 적용한다. `section/stored_reset.rs`와 `section/vpos.rs`는 저장본의 시작을 복원한다.

#11301과 결합해 25번째 문단 앞 Enter 8회의 단독 반례를 재검증했다. 편집 중과 재열기 모두 7쪽이다. 7회일 때는 8쪽으로 두 경계가 구별된다. 별도 저장본은 5쪽에서 독립 인쇄본과 같은 6쪽으로 바뀌었다. 1~3쪽 Native는 93.10·96.85·93.36%로 기준판과 같다. 3쪽은 설명의 소속과 순서로 검증하고 4~5쪽의 독립 좌표 검사를 유지했다.

보정 `38cb176866`에서 기준 미달인 3쪽의 절대 위치 검사를 소속과 순서 검사로 바꿨다. 실물의 독립 인쇄본과 [같은 환경의 원 브랜치 대조](../assets/edit-flow-11228/original.tsv)를 확인했다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11289_page_below_carried_picture.rs) 4건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 8쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 98.50 / 98.70%다. Native 1쪽은 제출값 98.51%에서 98.50%로 0.01%p 낮았다. [동일 환경의 원 커밋 재측정](../assets/edit-flow-11228/original.tsv)에서 주 문서의 모든 쪽이 통합 후보와 RGB까지 같았다. 제출 전후 이미지와 로컬 전후 이미지가 각각 같고 두 환경 사이의 차이는 [가운뎃점 네 곳](../assets/edit-flow-11228/pixels.png)의 67픽셀이다. [한글 인쇄본과 중첩](../assets/edit-flow-11228/overlay.png)해 글줄과 그림의 이동이 없음을 확인했다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [page-below-carried-picture 1-4쪽](../assets/edit-flow-11228/panels/page-below-carried-picture-1-4.png)
- [page-below-carried-picture 5-8쪽](../assets/edit-flow-11228/panels/page-below-carried-picture-5-8.png)
- [saved-six-pages 1-4쪽](../assets/edit-flow-11228/panels/saved-six-pages-1-4.png)
- [saved-six-pages 5-6쪽](../assets/edit-flow-11228/panels/saved-six-pages-5-6.png)

그림에 포함한 14쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 89.47 / 92.87%, visual_accuracy_proxy_percent는 13.01 / 30.16%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
