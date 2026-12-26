# PR #10849 검토 — 글자처럼 취급하는 표 앞뒤 상자의 저장 줄 위치

## 최종 판정

**승인** — [통합 PR #10912](https://github.com/edwardkim/rhwp/pull/10912)에 포함한 범위다. 통합 코드 후보의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52002660451/attempts/2)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52002660402/attempts/2)가 재실행에서 통과했다. [통합 검토](pr_10912_review.md)에 따라 최종 문서 커밋의 검사와 원 head를 확인한 뒤 통합본을 병합한다. 원 PR은 통합 반영 내역을 게시하고 닫는다.

## 접수 정보

[원 PR](https://github.com/edwardkim/rhwp/pull/10849)의 작성자는 planet6897이며 검토한 head는 `83463ea246c4615382d588cf23fe86d56eee6c43`이다.
[조판 11건 통합](../assets/layout11-20261226/README.md)의 5번째 PR이다. 기여자의 커밋을 충돌 없이 적용했다.
별도 선행 PR을 요구하는 변경은 확인되지 않았다. 겹치는 조판 경로는 전체 적용 뒤 `6bdb7cfe106b`에서 검증했다.

| 적용 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 14 | `17dbf7f0270614b4a3d15af8a0a47b81e5db0804` | `51265fe96308d4f4b5d7c55fa10c8f6f729fe786` |
| 15 | `83463ea246c4615382d588cf23fe86d56eee6c43` | `70b7d469c69ad4cfa7f720a899a1dbd8374014e3` |

## 동작과 반례

저장 줄 소속에 따라 자리차지 표와 본문을 배치한다. 첫 쪽 제목 상자와 본문 사이의 거리, 뒤쪽 본문 편집 뒤 상자 위치 보존을 검사했다. 문서 이슈는 외부 저장소의 #1158이다.

[회귀 검사](../../../tests/cases/docs1158_float_boxes_around_inline_table.rs)와 [원 PR의 대표 이미지](../assets/docs1158/156752799_native-review_001.png)를 함께 대조했다.

## 인쇄본 대조

독립 한컴 Print와 96 DPI에서 비교했다. 표의 최저값은 각 경로의 전쪽 실루엣 일치율(%)이다.
제출값 미달은 기여자가 제출한 값과 직접 비교한 쪽 수이며 재측정은 이 Mac에서 원 head를 다시 실행한 쪽 수다.

| 문서·인쇄 연도 | 경로 | 쪽 수 | 후보 최저 | 제출값 미달 | 재측정 | 재측정 대비 하락 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 10849-2020 | native | 6 | 98.70 | 4 | 6 | 0 |
| 10849-2020 | wasm | 6 | 98.77 | 4 | 6 | 0 |

제출값보다 낮았던 8쪽을 포함해 12쪽을 같은 입력·PDF·호환 세대·글꼴 공급으로 대조했다. 원 head와 후보의 PNG 해시와 표시값이 모두 일치했다. 제출 환경과의 차이는 이 통합에서 새로 생긴 하락으로 집계하지 않았다.

[제출 편람과의 대조](../assets/layout11-20261226/handbook.tsv)에서도 Native 383쪽에 하락이 없었다.

[페이지별 제출값·재측정값·후보와 해시](../assets/layout11-20261226/source-pages.tsv)에서 `pr`이 `10849`인 행을 확인할 수 있다. [공통 검증과 판정](../assets/layout11-20261226/README.md)에 따라 통합 PR에 포함한다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 독립 한컴 Print와 비교한 다음 쪽을 게시한다. 쪽 번호는 출력과 인쇄 순이며 픽셀 일치율과 내용 보조값은 Native의 자동 측정값이다. 자동 검토 후보는 0/2건이다.

| 문서·인쇄 연도 | 출력/인쇄 쪽 | 실루엣 Native·WASM (%) | 픽셀 일치율 (%) | 내용 보조값 (%) | 검토 신호 |
| --- | --- | ---: | ---: | ---: | --- |
| 10849-2020 | [1/1](../assets/layout11-20261226/closing/10849-2020-native-001.png) | 99.78 · 99.85 | 92.02564 | 30.34923 | none |
| 10849-2020 | [4/4](../assets/layout11-20261226/closing/10849-2020-native-004.png) | 98.70 · 98.77 | 95.37305 | 42.95047 | none |

위 판독 결과와 남은 차이, 원 head와 반영 커밋, 병합 SHA와 [CI](https://github.com/edwardkim/rhwp/actions/runs/52002660451/attempts/2)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52002660402/attempts/2) 링크를 한국어 존댓말로 안내한다. 이미지 주소는 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/`에 위 파일의 상대 경로를 붙인다. PNG 해시를 대조하고 `gh pr review --comment --body-file`로 게시한 뒤 API 본문·화면 표시와 리뷰 요청 해소를 확인한다.
