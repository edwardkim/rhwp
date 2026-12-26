# PR #10843 검토 — 쪽을 넘는 표의 저장 높이와 표 안의 캡션·글자 폭

[원 PR](https://github.com/edwardkim/rhwp/pull/10843)의 작성자는 planet6897이며 검토한 head는 `3d890a0cf5bcddd63b6d11d9a7af1b8cff4520ab`이다.
[조판 11건 통합](../assets/layout11-20261226/README.md)의 4번째 PR이다. 기여자의 커밋을 충돌 없이 적용했다.
별도 선행 PR을 요구하는 변경은 확인되지 않았다. 겹치는 조판 경로는 전체 적용 뒤 `6bdb7cfe106b`에서 검증했다.

| 적용 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 8 | `9be813bef25bc342a6bce932c83bc6c9449269e2` | `5ec5f8eb0e515b29889b72882e9f9f4d42fc2a48` |
| 9 | `d79e0015e7a05a76096c62d89ecdc7fe13df582d` | `456d8825c73a37c7780a8dd2a6e7cf282f502bd0` |
| 10 | `a993c960e506c68f9e5a2fff54bc3ec096da11b0` | `faf569461efcd86cc8679295f8567eadab1a1f49` |
| 11 | `165ff810390ede1e76af66842fbadb9caac6ea67` | `851fa3b6399f5e6b72fe5e3347a732bbd00828f0` |
| 12 | `17671890e65c670e82a8fb38bc9e3c0ec6d93758` | `cbc2ca933656cd9b894ef4c2ae04c9cd57b835cb` |
| 13 | `3d890a0cf5bcddd63b6d11d9a7af1b8cff4520ab` | `1b9c49e89747bcfb2750164163b49709e705f9a4` |

## 동작과 반례

한 저장 줄에 나란한 두 표의 높이를 한 번만 반영한다. 첫 조각의 컷과 행 높이, 두 조각으로 끝나는 표의 종료 높이, 위 캡션 여백과 가운데 정렬을 검사했다. 41쪽으로 늘었던 규제영향분석서는 인쇄본과 같은 40쪽이다. U+2024와 U+2266의 폭과 다음 글자 위치도 검토했다.

`height_measurer.rs`의 줄 단위 높이, `fragment/emit.rs`의 조각 높이, `table_partial.rs`의 마지막 행과 후속 문단을 함께 확인했다. 전체 높이에서 첫 조각을 빼는 계산은 두 조각에서 끝날 때만 유효하다. 중간 조각이 있으면 앞에서 소비한 높이가 달라진다.

[기존 음수 줄간격 검사](../../../tests/cases/issue_9709_rowbreak_cell_negative_step.rs)도 함께 확인했다. 저장 위치가 되감기는 구간에서 잘린 칸의 첫 줄이 저장 위치를 한 번만 적용하는지 검사한다.

[회귀 검사](../../../tests/cases/issue_10791_inline_tables_split_cell.rs)와 [원 PR의 대표 이미지](../assets/issue_10791/native/regulatory-impact-analysis_review_009.png)를 함께 대조했다.

## 인쇄본 대조

독립 한컴 Print와 96 DPI에서 비교했다. 표의 최저값은 각 경로의 전쪽 실루엣 일치율(%)이다.
제출값 미달은 기여자가 제출한 값과 직접 비교한 쪽 수이며 재측정은 이 Mac에서 원 head를 다시 실행한 쪽 수다.

| 문서·인쇄 연도 | 경로 | 쪽 수 | 후보 최저 | 제출값 미달 | 재측정 | 재측정 대비 하락 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 10843-2020 | native | 40 | 98.29 | 22 | 40 | 0 |
| 10843-2020 | wasm | 40 | 99.37 | 15 | 40 | 0 |
| 6565-2020 | native | 1 | 100.00 | — | 0 | — |
| 6565-2020 | wasm | 1 | 100.00 | — | 0 | — |
| 9709-2020 | native | 3 | 99.61 | — | 0 | — |
| 9709-2020 | wasm | 3 | 99.61 | — | 0 | — |

제출값보다 낮았던 37쪽을 포함해 80쪽을 같은 입력·PDF·호환 세대·글꼴 공급으로 대조했다. 원 head와 후보의 PNG 해시와 표시값이 모두 일치했다. 제출 환경과의 차이는 이 통합에서 새로 생긴 하락으로 집계하지 않았다.

[제출 편람과의 대조](../assets/layout11-20261226/handbook.tsv)에서도 Native 383쪽에 하락이 없었다.

[페이지별 제출값·재측정값·후보와 해시](../assets/layout11-20261226/source-pages.tsv)에서 `pr`이 `10843`인 행을 확인할 수 있다. [공통 검증과 판정](../assets/layout11-20261226/README.md)에 따라 통합 PR에 포함한다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 뒤 원 PR #10843에 기여자의 head와 병합 SHA, CI, [대표 이미지](../assets/issue_10791/native/regulatory-impact-analysis_review_009.png)와 위 전쪽 결과를 연결한다. 메인테이너 보정과 남은 차이를 구분해 설명하고 리뷰 요청과 원 PR의 종료 상태를 확인한다.
