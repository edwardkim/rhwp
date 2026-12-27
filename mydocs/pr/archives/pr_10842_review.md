# PR #10842 검토 — 칸 자체 여백을 사용하는 분할 표의 높이

## 최종 판정

**승인** — [통합 PR #10912](https://github.com/edwardkim/rhwp/pull/10912)에 포함한 범위다. 통합 코드 후보의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52002660451/attempts/2)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52002660402/attempts/2)가 재실행에서 통과했다. [통합 검토](pr_10912_review.md)에 따라 최종 문서 커밋의 검사와 원 head를 확인한 뒤 통합본을 병합한다. 원 PR은 통합 반영 내역을 게시하고 닫는다.

## 접수 정보

[원 PR](https://github.com/edwardkim/rhwp/pull/10842)의 작성자는 planet6897이며 검토한 head는 `337fa229df7990af42880223065a9d38da0ec764`이다.
[조판 11건 통합](../assets/layout11-20261226/README.md)의 3번째 PR이다. 기여자의 커밋을 충돌 없이 적용했다.
별도 선행 PR을 요구하는 변경은 확인되지 않았다. 겹치는 조판 경로는 전체 적용 뒤 `6bdb7cfe106b`에서 검증했다.

| 적용 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 7 | `337fa229df7990af42880223065a9d38da0ec764` | `c36869b5149f01d6ee17518668c4ffef355f2536` |

## 동작과 반례

칸 자체 여백을 사용하는 RowBreak 표에서 선언 높이에 맞춰 행을 줄이면 글줄이 잘린다. 측정된 행 높이를 분할 예산과 실제 배치에 전달하는 경로를 확인했다. 51~54쪽의 문단 소속과 순서, 전체 57쪽을 검사했다.

`height_measurer.rs`에서 정한 행 높이를 `typeset/table.rs`의 수용 높이와 `layout/table_partial.rs`의 칸 범위에 대입해 확인했다. 칸 안 여백과 표 기본 여백을 구분해 글줄이 다음 행에 잘리지 않는지 검사했다.

[회귀 검사](../../../tests/cases/issue_10831_own_margin_fit_floor.rs)와 [원 PR의 대표 이미지](../assets/issue_10831/p51-review.png)를 함께 대조했다.

## 인쇄본 대조

독립 한컴 Print와 96 DPI에서 비교했다. 표의 최저값은 각 경로의 전쪽 실루엣 일치율(%)이다.
제출값 미달은 기여자가 제출한 값과 직접 비교한 쪽 수이며 재측정은 이 Mac에서 원 head를 다시 실행한 쪽 수다.

| 문서·인쇄 연도 | 경로 | 쪽 수 | 후보 최저 | 제출값 미달 | 재측정 | 재측정 대비 하락 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 10842-2020 | native | 57 | 98.72 | 40 | 57 | 0 |
| 10842-2020 | wasm | 57 | 98.20 | 24 | 57 | 0 |

제출값보다 낮았던 64쪽을 포함해 114쪽을 같은 입력·PDF·호환 세대·글꼴 공급으로 대조했다. 원 head와 후보의 PNG 해시와 표시값이 모두 일치했다. 제출 환경과의 차이는 이 통합에서 새로 생긴 하락으로 집계하지 않았다.

[페이지별 제출값·재측정값·후보와 해시](../assets/layout11-20261226/source-pages.tsv)에서 `pr`이 `10842`인 행을 확인할 수 있다. [공통 검증과 판정](../assets/layout11-20261226/README.md)에 따라 통합 PR에 포함한다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 독립 한컴 Print와 비교한 다음 쪽을 게시한다. 쪽 번호는 출력과 인쇄 순이며 픽셀 일치율과 내용 보조값은 Native의 자동 측정값이다. 자동 검토 후보는 0/4건이다.

| 문서·인쇄 연도 | 출력/인쇄 쪽 | 실루엣 Native·WASM (%) | 픽셀 일치율 (%) | 내용 보조값 (%) | 검토 신호 |
| --- | --- | ---: | ---: | ---: | --- |
| 10842-2020 | [51/51](../assets/layout11-20261226/closing/10842-2020-native-051.png) | 100.00 · 100.00 | 90.15634 | 45.46630 | none |
| 10842-2020 | [52/52](../assets/layout11-20261226/closing/10842-2020-native-052.png) | 100.00 · 100.00 | 92.26395 | 51.04491 | none |
| 10842-2020 | [53/53](../assets/layout11-20261226/closing/10842-2020-native-053.png) | 100.00 · 100.00 | 93.11559 | 58.94764 | none |
| 10842-2020 | [54/54](../assets/layout11-20261226/closing/10842-2020-native-054.png) | 99.99 · 100.00 | 92.96170 | 43.10163 | none |

위 판독 결과와 남은 차이, 원 head와 반영 커밋, 병합 SHA와 [CI](https://github.com/edwardkim/rhwp/actions/runs/52002660451/attempts/2)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52002660402/attempts/2) 링크를 한국어 존댓말로 안내한다. 이미지 주소는 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/`에 위 파일의 상대 경로를 붙인다. PNG 해시를 대조하고 `gh pr review --comment --body-file`로 게시한 뒤 API 본문·화면 표시와 리뷰 요청 해소를 확인한다.
