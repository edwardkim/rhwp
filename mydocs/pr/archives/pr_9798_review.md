# PR #9798 검토 — 내장 글꼴 이름의 대소문자에 따라 달라지는 글자 폭 수정

## 최종 판정

**승인.** 같은 DejaVu Sans를 공급한 두 family 표기의 Native 글자 폭과 Print 픽셀이 일치했다. [실행 증적](../assets/seo-rii-20261204/claims/native-claim-comparison.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9798)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9798 · `seo-rii` · `devel` |
| 접수 당시 | 변경 9파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `9b98222756aefd3d76e9b6a34a9bd995acc5227c` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `9b366f48658a783b0d4c6ad8bb09659a82af9563` | `8c35642e768ed7de06cd5c5885f55e4145a76f7d` |
| `8c0f2f8b4f1dce9fe489e4eaf8b163fc8da05299` | `e3234ada1756e2897d32cdbca6fcc7185fc80609` |
| `ba023bd180b16bece1289785b4ba90238ca84d26` | `c64a8414d4eac33d58003811f4ef4a35c4bd073b` |
| `9b98222756aefd3d76e9b6a34a9bd995acc5227c` | `ac284bc8972ae2a1d1860d5aac6842e3cd60aed0` |

## 검토 범위

DejaVu Sans의 A와 g 전진폭을 실제 hmtx로 확인하고, 요청 이름의 대소문자만 다른 HWPX의 공개 Native trace와 Print RGBA를 대조한다. 모호한 이름, 한글 지역명, 대체 글리프 커버리지도 검사한다.

## 검증 결과

DejaVu Sans TTF의 A·g 전진폭은 각각 1401·1300 글꼴 단위이며 2048 UPM이다. 동일 face를 명시한 CLI 통제군의 두 HWPX Print는 후보에서 차이가 0픽셀이었다. Mac CLI의 자동 글꼴 선택은 소문자 표기를 기존 대체 글꼴로 결정하므로 공개 라이브러리의 측정용 이름 대조와 구분해 기록했다. [TTF와 자동 선택 결과](../assets/seo-rii-20261204/claims/native-claim-comparison.json) · [동일 face 결과](../assets/seo-rii-20261204/claims/9798-same-program-print-pixels.json) · [정식명 raw](../assets/seo-rii-20261204/claims/9798/candidate/canonical-same-program.png) · [소문자 raw](../assets/seo-rii-20261204/claims/9798/candidate/lower-same-program.png)

Mac 최소 글꼴의 전체 회귀에서 글꼴 메트릭 커버리지 검사 8건을 통과했다. [회귀 실행 기록](../assets/seo-rii-20261204/claims/9785-9798-default-regressions.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. DejaVu Sans의 두 family 표기와 같은 face 공급 조건에서 전진폭·Print가 일치한 결과를 인용한다. 실제 병합 SHA로 고정한 같은 face의 두 raw 자료와 커버리지 결과를 연결한다.
