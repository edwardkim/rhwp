# PR #9785 검토 — 일반 표 셀에서 점 채움용 글자 폭 계산 생략

## 최종 판정

**승인.** 저장 셀의 점 채움 회귀 5건과 실제 중첩 표·휴가 신청서의 셀 입력 및 캐럿 RGBA를 검증했다. [회귀](../assets/seo-rii-20261204/claims/9785-9798-default-regressions.json) · [측정 증적](../assets/seo-rii-20261204/claims/9781-9785-linux-cell-typing.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9785)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9785 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `unstable` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `1bbd35137a01a9d979eeca9348f5bb3385940c28` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `ee385ef031eefabe0afc6b72adbe2804ed62e5b1` | `7b7d707d81171a0c5953b9039812822ea111cea6` |
| `1bbd35137a01a9d979eeca9348f5bb3385940c28` | `89bcbcdb5743b638a1bfc7b31c269e794f51a1b2` |

## 검토 범위

표 셀에서 점 채움이 없는 run의 사전 폭 측정을 생략한다. 저장 글줄, 네 번 이상 반복된 점, 서식 경계 및 실제 셀 한국어 입력의 픽셀 반영을 검토한다.

## 검증 결과

Mac 최소 글꼴의 전체 회귀에서 표 셀 점 채움 경계 검사 5건을 통과했다. 점의 넘침, 쪽 번호의 셀 소속, 저장 줄 수, 일반 줄임표 보존을 확인했다. [회귀 실행 기록](../assets/seo-rii-20261204/claims/9785-9798-default-regressions.json)

같은 Linux 장비에서 문서별로 기준·후보를 각각 새 프로세스 16회에서 실행했다. 매회 ‘한글입력확인’을 음절별로 확정해 각 버전과 문서당 96회 입력했다. 공개 ABI의 리비전과 최종 문자열 검사를 모두 통과했고, 문서·음절별 캐럿 RGBA 해시는 기준·후보에서 모두 같았다. [실행 원값과 라이브러리 해시](../assets/seo-rii-20261204/claims/9781-9785-linux-cell-typing.json)

| 입력 | IME 경과 시간 중앙값 | 스레드 CPU 중앙값 | 캐럿 RGBA 복사까지 경과 시간 중앙값 |
| --- | ---: | ---: | ---: |
| 중첩 표 HWP | 112.46 → 73.96 ms | 112.35 → 73.91 ms | 249.44 → 199.37 ms |
| 휴가 신청 HWPX | 2.41 → 2.04 ms | 2.40 → 2.02 ms | 11.48 → 10.50 ms |

위 시간은 통합 후보 전체의 측정값이다. 실제 기기의 터치부터 화면 게시까지의 시간은 포함하지 않는다.

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 점 채움이 있는 저장 줄과 일반 줄임표의 회귀 결과를 인용한다. 측정한 경우 실제 셀 입력의 두 포맷 결과도 함께 연결한다.
