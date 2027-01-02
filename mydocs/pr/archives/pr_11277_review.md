# PR #11277 검토 — 나뉜 표의 마지막 조각 뒤 간격

[원 PR](https://github.com/edwardkim/rhwp/pull/11277) · [이슈 #11234](https://github.com/edwardkim/rhwp/issues/11234) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 원 head `29c1ee4c01bf17b3ee09e4002907423294308740`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 3번째로 반영했다. 이 PR을 적용할 때 충돌은 없었다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 5 | `6c16089217706a4c1e4d37e99728c9c4529b8371` | `963fdac57adaf7411e05c0425ef367ebb0e724ad` |
| 6 | `29c1ee4c01bf17b3ee09e4002907423294308740` | `d38bb1372e5f8f57c3395846eca63749b0db2cbb` |

## 원인과 경계 검증

마지막 조각 뒤에서 표 문단의 아래 간격을 다시 더했다. `stored_float_anchor.rs`와 `typeset.rs`의 저장 줄 판정으로 뒤 간격을 유지하는 원본을 구분한다. `continuation/step.rs`와 `fragment/emit.rs`가 마지막 조각의 점유 끝과 다음 줄의 시작을 정한다. 첫 조각에서 이미 소비한 간격, 개체의 바깥여백, 뒤 문단의 위 간격, 표 아래에 남는 줄은 따로 계산한다. #11273이 바꾼 조각 종료 경로와 함께 검토했다.

저장본과 편집 중에 바꾼 간격, 저장 줄이 뒤 간격을 보존하는 반례를 확인했다. 16쪽 전부 양쪽 100.00%다. 기여자가 보고한 #8891의 92쪽 표 앞 세 줄이 0.6px 내려가는 차이도 검토했다. 이 쪽의 실루엣은 Native 99.77→99.79%, WASM 98.70→99.55%다. 세 줄의 좌표 오차가 사라졌다는 판정은 하지 않는다. #9062의 두 쪽과 docs354 6쪽, #8891 29쪽, #8759 28쪽도 대조했다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11234_spacing_after_split_table.rs) 3건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 16쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 100.00 / 100.00%다. 제출 TSV와 전쪽 표시값이 같다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [spacing-after-split-table 1-4쪽](../assets/edit-flow-11228/panels/spacing-after-split-table-1-4.png)
- [spacing-after-split-table 5-8쪽](../assets/edit-flow-11228/panels/spacing-after-split-table-5-8.png)
- [spacing-after-split-table 9-12쪽](../assets/edit-flow-11228/panels/spacing-after-split-table-9-12.png)
- [spacing-after-split-table 13-16쪽](../assets/edit-flow-11228/panels/spacing-after-split-table-13-16.png)
- [control8891 92쪽](../assets/edit-flow-11228/panels/control8891-92.png)

그림에 포함한 17쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 93.37 / 92.81%, visual_accuracy_proxy_percent는 4.33 / 3.35%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
