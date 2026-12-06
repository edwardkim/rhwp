# PR #9781 검토 — 표 셀의 한글 입력과 캐럿 픽셀 반영 시간 측정

## 최종 판정

**승인.** 중첩 표 HWP와 휴가 신청 HWPX에서 공개 Native ABI의 한글 확정, 리비전과 캐럿 RGBA를 확인했다. [측정 증적](../assets/seo-rii-20261204/claims/9781-9785-linux-cell-typing.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9781)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9781 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `92b359f970fd9f7b710375470664261d353bc1de` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `f46730863cd40903a5efed09a0449d286ffec332` | `56f8f7a71456935866c79f9d7596b0ea7db54713` |
| `92b359f970fd9f7b710375470664261d353bc1de` | `d1af908e7805decc461eb0cdb739f9ba5230a419` |

## 검토 범위

17쪽 중첩 표 HWP와 1쪽 휴가 신청서 HWPX에서 셀의 한국어 IME 확정 6회, 캐럿 위치 및 주변 RGBA를 공개 Native ABI로 확인한다. 실행 순서를 바꾸어 얻은 경과 시간과 스레드 CPU 시간을 기록한다.

#9774의 장문서 예제 설명과 이 PR의 한국어 입력 예제 설명이 README의 같은 위치에서 충돌했다. 두 실행 방법과 검증 범위를 모두 보존했다.

## 검증 결과

같은 Linux 장비에서 문서별로 기준·후보를 각각 새 프로세스 16회에서 실행했다. 매회 ‘한글입력확인’을 음절별로 확정해 각 버전과 문서당 96회 입력했다. 공개 ABI의 리비전과 최종 문자열 검사를 모두 통과했고, 문서·음절별 캐럿 RGBA 해시는 기준·후보에서 모두 같았다. [실행 원값과 라이브러리 해시](../assets/seo-rii-20261204/claims/9781-9785-linux-cell-typing.json)

| 입력 | IME 경과 시간 중앙값 | 스레드 CPU 중앙값 | 캐럿 RGBA 복사까지 경과 시간 중앙값 |
| --- | ---: | ---: | ---: |
| 중첩 표 HWP | 112.46 → 73.96 ms | 112.35 → 73.91 ms | 249.44 → 199.37 ms |
| 휴가 신청 HWPX | 2.41 → 2.04 ms | 2.40 → 2.02 ms | 11.48 → 10.50 ms |

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 실제로 입력한 HWP·HWPX와 음절별 측정 범위를 밝히고, 공개 ABI 캐럿 주변 RGBA와 측정 결과를 연결한다. README 충돌은 장문서 예제와 셀 입력 예제를 함께 보존해 해결했다고 설명한다.
