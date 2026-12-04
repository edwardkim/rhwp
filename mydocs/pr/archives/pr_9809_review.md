# PR #9809 검토 — 시스템 글꼴 프로그램 형식 판정 캐시 크기 제한

## 최종 판정

**승인.** 실제 Linux Fontconfig에서 TTF·CFF 순위 판정, 캐시 퇴출과 재조회 계약을 확인했다. [Linux 검증](../assets/seo-rii-20261204/claims/9797-9809-linux-native.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9809)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9809 · `seo-rii` · `devel` |
| 접수 당시 | 변경 1파일 · 병합 상태 `blocked` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `91a16a5a4ddeb8840d3c0c7d44da34688363c8c3` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `91a16a5a4ddeb8840d3c0c7d44da34688363c8c3` | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

## 검토 범위

Linux Fontconfig의 시스템 face에 대해 TTF·TTC·CFF 판정 캐시 256항목, 가득 찼을 때 퇴출과 재판정, 실제 TT 프로그램 우선 선택을 검토한다.

## 검증 결과

Ubuntu의 격리 환경에서 후보 코드로 컴파일한 Native Skia 테스트를 실행했다. TTF의 순위 0과 CFF의 순위 2를 확인했고, 256개 CFF face를 처리해 처음 TTF 판정이 퇴출된 뒤 재조회에서 순위 0을 복원했다. [실행 기록](../assets/seo-rii-20261204/claims/9797-9809-linux-native.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 격리한 Linux에서 TTF·CFF의 형식 순위, 캐시 퇴출과 재조회 결과를 검증한 실행 증적을 연결한다.
