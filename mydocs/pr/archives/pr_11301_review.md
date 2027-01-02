# PR #11301 검토 — 그림만 넘어갈 때 앞 쪽에 남는 설명 글

[원 PR](https://github.com/edwardkim/rhwp/pull/11301) · [이슈 #11208](https://github.com/edwardkim/rhwp/issues/11208) · [통합 판단](pr_11255_report.md) · [검증 자료](../assets/edit-flow-11228/README.md)

## 반영 순서

turbobit의 원 head `2c27d31a775916c7c8e6650dce1a12e0be726f37`을 기준판 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0`에서 시작한 8건 중 4번째로 반영했다. 이 PR을 적용할 때 충돌은 없었다.

| 전체 순서 | 원 커밋 | 적용 커밋 |
| ---: | --- | --- |
| 7 | `3d3f5afea7e82355a639523d5e4bcc684dc45620` | `f09a657e94218f1206c60a509d8953227d283a8d` |
| 8 | `2c27d31a775916c7c8e6650dce1a12e0be726f37` | `bcf2d073c5c08ec4ae55dfd3c2b511b793b5c646` |

## 원인과 경계 검증

그림을 놓을 수 없는 경우 해당 문단의 설명 글까지 함께 넘기고 있었다. `carries_lone_object`와 `return_text_above_object`가 이월된 개체와 앞쪽에서 이어지는 글을 구분한다. `composer/line_breaking.rs`에서 구성한 줄의 흐름을 `height_cursor.rs`와 `paragraph_layout.rs`에서 적용하고 `tac_host_rows.rs`에서 재열기용 위치에 반영한다.

설명 글과 뒤 문장, 설명 자체도 들어가지 않는 경우, 그림 바로 앞 Enter와 강제 쪽 나누기, 빈 문단 합치기를 대조했다. #11304와 함께 반영하면 단독 변경의 두 반례인 첫 문단 앞 Enter 7회 후 재열기와 25번째 문단 앞 Enter 7회 직후가 각각 한글과 같은 6쪽, 8쪽이다.

## 판정

보정과 정렬을 마친 코드 `808d763a921236bc318e990fb49f2dc486238fae`에서 전체 회귀를 통과했다. [회귀 검사](../../../tests/cases/issue_11208_text_stays_when_picture_is_carried.rs) 6건은 정렬 전 `c39541aa60`에서도 집중 실행해 통과했다. [주 문서 5쪽의 전쪽 결과](../assets/edit-flow-11228/scores.tsv)는 Native / fresh WASM 최저 98.30 / 98.38%다. Native 1쪽은 제출값 98.31%에서 98.30%로 0.01%p 낮았다. [동일 환경의 원 커밋 재측정](../assets/edit-flow-11228/original.tsv)에서 주 문서의 모든 쪽이 통합 후보와 RGB까지 같았다. 제출 전후 이미지와 로컬 전후 이미지가 각각 같고 두 환경 사이의 차이는 [가운뎃점 네 곳](../assets/edit-flow-11228/pixels.png)의 67픽셀이다. [한글 인쇄본과 중첩](../assets/edit-flow-11228/overlay.png)해 글줄과 그림의 이동이 없음을 확인했다.

8건의 통합 반영을 권고한다. 원격 CI와 병합 결과는 통합 PR에서 확인한다.

## Merge 후 contributor PR comment 계획

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [검토와 CI](pr_11355_review.md)에 연결한다. 병합 SHA로 고정한 아래 이미지와 [쪽별 지표](../assets/edit-flow-11228/panels/compare.tsv)를 게시한다. 각 행은 왼쪽 Native, 오른쪽 fresh WASM이며 두 경로 모두 출력·한글 인쇄본 비교와 겹침을 담았다.

- [text-above-carried-picture 1-4쪽](../assets/edit-flow-11228/panels/text-above-carried-picture-1-4.png)
- [text-above-carried-picture 5쪽](../assets/edit-flow-11228/panels/text-above-carried-picture-5.png)

그림에 포함한 5쪽에서 raw 90% 미만 재검토 후보는 0건이다. 최저 pixel match는 89.91 / 93.21%, visual_accuracy_proxy_percent는 14.03 / 27.89%다. 수치는 Native / WASM 순서이며 글자 가장자리와 색상에 민감한 보조값이다. 위에서 확인한 줄·개체의 소속과 저장 결과를 함께 전달한다.
