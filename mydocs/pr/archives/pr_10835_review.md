# PR #10835 검토 — 인라인 표가 있는 문단의 마지막 줄과 작은 글자의 기준선

[원 PR](https://github.com/edwardkim/rhwp/pull/10835)의 작성자는 turbobit이며 검토한 head는 `dd8ae35fb8311595f955468c2a387f18b27a3afd`이다.
[조판 11건 통합](../assets/layout11-20261226/README.md)의 2번째 PR이다. 기여자의 커밋을 충돌 없이 적용했다.
별도 선행 PR을 요구하는 변경은 확인되지 않았다. 겹치는 조판 경로는 전체 적용 뒤 `6bdb7cfe106b`에서 검증했다.

| 적용 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 2 | `aab8f05e7171c6d5d7a98a7f1384118d329868c4` | `7a6190295743f9e6963cb37f92291ca6640e29bf` |
| 3 | `f806749a46b21a2597c7f4cbbe606a71c268f510` | `9db56ba643d84bd1891b35611b5a6a22489c07c3` |
| 4 | `26a4a1e89324293b322bc1350abe44efaa9161ec` | `c4833fdb034a7d938ddcbd1e257dd29b5ff6b38f` |
| 5 | `cbd9ed9f57fead97d5504354393b99251e82e719` | `7be9a918a6570e0504475b8403bae0aa472e3c53` |
| 6 | `dd8ae35fb8311595f955468c2a387f18b27a3afd` | `a049635feed10e382ddeaa3f9430d7ad0b2b9f9f` |

## 동작과 반례

마지막 줄의 저장 상단을 썼으면 그 줄의 높이와 줄간격으로 다음 문단의 시작을 계산한다. 첫 글자가 클 때 작은 글자 줄의 기준선 보정은 해당 저장 줄에 걸친 글자 모양의 크기로 제한한다. HWP와 HWPX 재저장 후에도 문단 경계와 작은 글자의 겹침을 확인한다.

[검토 중 추가된 세 커밋](https://github.com/edwardkim/rhwp/pull/10835#issuecomment-8091071335)으로 원 head가 `f806749a46b2`에서 `dd8ae35fb831`로 바뀌었다. 첫 두 커밋만 들어간 이전 통합판 `614cae1a7227`에서 혼합 크기 표본은 Native 38.69·84.38%, WASM 39.29·84.87%였다. 최종 후보에서는 Native 100.00·100.00%, WASM 99.98·99.94%로 개선됐다. 동일 크기 표본은 두 경로 모두 두 쪽 100.00%를 유지했다.

[회귀 검사](../../../tests/cases/issue_10830_inline_tables_in_rows.rs)와 [원 PR의 대표 이미지](../assets/inline-tables-in-rows/inline-tables-in-rows-p001-native-review.png)를 함께 대조했다.

## 인쇄본 대조

독립 한컴 Print와 96 DPI에서 비교했다. 표의 최저값은 각 경로의 전쪽 실루엣 일치율(%)이다.
제출값 미달은 기여자가 제출한 값과 직접 비교한 쪽 수이며 재측정은 이 Mac에서 원 head를 다시 실행한 쪽 수다.

| 문서·인쇄 연도 | 경로 | 쪽 수 | 후보 최저 | 제출값 미달 | 재측정 | 재측정 대비 하락 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 10835-2024 | native | 2 | 100.00 | 0 | 0 | — |
| 10835-2024 | wasm | 2 | 100.00 | 0 | 0 | — |
| 10835-sizes-2024 | native | 2 | 100.00 | 0 | 0 | — |
| 10835-sizes-2024 | wasm | 2 | 99.94 | 0 | 0 | — |

제출한 쪽의 값이 모두 유지되거나 개선됐다.

[페이지별 제출값·재측정값·후보와 해시](../assets/layout11-20261226/source-pages.tsv)에서 `pr`이 `10835`인 행을 확인할 수 있다. [공통 검증과 판정](../assets/layout11-20261226/README.md)에 따라 통합 PR에 포함한다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 뒤 원 PR #10835에 기여자의 head와 병합 SHA, CI, [대표 이미지](../assets/inline-tables-in-rows/inline-tables-in-rows-p001-native-review.png)와 위 전쪽 결과를 연결한다. 메인테이너 보정과 남은 차이를 구분해 설명하고 리뷰 요청과 원 PR의 종료 상태를 확인한다.
