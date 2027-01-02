# PR #11311 검토 — 표를 단 글 문단의 위 간격과 첫 행

[원 PR](https://github.com/edwardkim/rhwp/pull/11311) · [이슈 #11264](https://github.com/edwardkim/rhwp/issues/11264) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 원 head `7d2f192d8939db6019abd453a4e5b4d079a89051`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 7번째로 반영했다. 이 PR을 적용할 때 충돌은 없었다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 13 | `d78c105385ca64002062b939c79d547125ff5fe6` | `f411e0ac28efe9718de691c0d228e6fc88245220` |
| 14 | `0cb524425912617e820358c72631a48bc576c00a` | `3b2bbe27f9244e5bcad719e3a60d8f2b13e63ac8` |
| 15 | `4d600c59b52573ded35a9d806c2162a9833bf5b6` | `6fb1f6c079458cda74018b4f266e790abba972c5` |
| 16 | `aa90ebbabfb7bbfd2aaf9e490dfd334978bf9b87` | `359def7a756fef84f09f6fe21db125129ba4a3e7` |
| 17 | `08c8f5c9ed1ba76075f4c8956c97ae26e97114bc` | `44787fc4b5533e9535ebf3bf49656917a4b5ab4e` |
| 18 | `7d2f192d8939db6019abd453a4e5b4d079a89051` | `98cc69a86a682f32b88263a5b64b2ee8e2dd230b` |

## 원인과 경계 검증

문단 위 간격은 글에 적용하지만 표 원점은 그 간격을 더하기 전이다. `commands/document.rs`의 저장 위치 판정과 `typeset/table/block/deferred_float.rs`의 이월 판단을 대조했다. 첫 행이 남은 공간에 맞으면 표를 분할하고, 들어가지 않으면 통째로 이월한다. 앞에 막 삽입한 빈 줄과 쪽을 여는 문단도 저장 후 원점을 보존해야 한다.

원 PR의 신규 검사 6개는 책갈피·빈 줄·쪽 시작·표 아래 글·첫 행을 포함한다. #8742 원본 6쪽과 한글 2022 인쇄본은 마지막 쪽의 ‘전부서(동)’ 줄바꿈이 기준판부터 달라 새 회귀의 근거로 쓸 수 없다. 기여자가 같은 본문과 함께 제출한 3쪽 발췌본 및 한글 2024 인쇄본으로 이 여섯 검사를 옮겨 문단 번호와 쪽, 편집 위치를 조정했다. 별도의 기존 검사는 유지했다. #8742 전체의 줄바꿈이나 #11196·#11295의 별도 경계까지 해결한 것으로 보지 않는다.

보정 `38cb176866`에서 신규 검사의 원본을 바꿨다. [기존 원본 대조](../assets/edit-flow-11228/controls.tsv)에서 4쪽은 Native 92.34→99.34%, WASM 92.74→99.68%다. 나머지 5쪽의 수치는 그대로다. 6쪽 34.42 / 34.73%를 새 검사의 근거로 쓰지 않았다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11264_float_host_spacing.rs) 6건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 3쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 98.10 / 98.94%다. 제출 대비 Native 1쪽은 99.22%에서 99.29%로 높아졌고 2~3쪽은 같다. WASM 3쪽은 각각 0.22·0.64·0.88%p 높아졌다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [float-host-spacing 1-3쪽](../assets/edit-flow-11228/panels/float-host-spacing-1-3.png)

그림에 포함한 3쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 92.74 / 92.33%, visual_accuracy_proxy_percent는 32.79 / 24.58%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
