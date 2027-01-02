# PR #11308 검토 — 이월된 그림·글상자·도형 뒤의 쪽 나눔

[원 PR](https://github.com/edwardkim/rhwp/pull/11308) · [이슈 #11292](https://github.com/edwardkim/rhwp/issues/11292) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 원 head `84481812c8392e0bd2e9c2318f21c8e3b9affff9`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 6번째로 반영했다. 이 PR을 적용할 때 충돌은 없었다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 11 | `229a303a37a2e319812707f4af6ccdd86df49d17` | `fe076f69c9ae07bf7a6a40f40e6af7cb6be5626b` |
| 12 | `84481812c8392e0bd2e9c2318f21c8e3b9affff9` | `529f2f57be96c955d016d569a959efe077c9d5dd` |

## 원인과 경계 검증

앞 문단의 개체가 이미 다음 쪽을 열었을 때 명시적인 쪽 나눔이 이월과 합쳐졌다. `typeset/state/whole_float_successor.rs`에서 개체가 차지한 쪽과 소유 문단을 확인하고 `typeset/section/entry.rs`에서 뒤 문단의 강제 나눔을 적용한다. #11304가 복원하는 그림 아래의 일반 본문과 구분한다.

그림·글상자·도형 뒤의 본문과 강제 나눔을 확인했다. 양쪽 모두 기준판 5쪽에서 한글과 같은 7쪽이 됐고 전체 100.00%다. 쪽이 늘어난 이유는 개체가 넘어간 뒤의 명시적 나눔을 복구했기 때문이다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11292_page_break_after_carried_picture.rs) 2건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 7쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 100.00 / 100.00%다. 제출 TSV와 전쪽 표시값이 같다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [page-break-after-carried-picture 1-4쪽](../assets/edit-flow-11228/panels/page-break-after-carried-picture-1-4.png)
- [page-break-after-carried-picture 5-7쪽](../assets/edit-flow-11228/panels/page-break-after-carried-picture-5-7.png)

그림에 포함한 7쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 99.33 / 99.25%, visual_accuracy_proxy_percent는 37.81 / 29.80%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
