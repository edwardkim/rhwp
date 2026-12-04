# PR #9797 검토 — 시스템 글꼴 이름 조회와 후보 캐시 크기 제한

## 최종 판정

**승인.** 실제 Linux Fontconfig에서 시스템 family와 지역명 조회, 캐시 퇴출과 재탐색을 확인했다. [Linux 검증](../assets/seo-rii-20261204/claims/9797-9809-linux-native.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9797)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9797 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `49e1cd5b08bcdd21918b41424c06567893ee02cc` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `49e1cd5b08bcdd21918b41424c06567893ee02cc` | `cc2dd44bd3c3de6d102550d22cc6c600ddc89b9d` |

## 검토 범위

시스템 글꼴의 이름 조회·후보 캐시가 각 256건으로 제한되고 유일한 설치 family에서 대소문자 공유가 되는지 확인한다. 정확한 이름과 PostScript 이름, 지역명 복구는 기존 선택 계약을 검토한다.

## 검증 결과

Ubuntu의 Fontconfig에 저장소 공개 글꼴 프로그램 5개를 공급했다. 격리 프로세스에서 미등록 이름, 지역명 복구, 요청 이름 길이 경계와 조회 캐시 상한을 검사한 Native Skia 회귀가 통과했다. [실행 기록](../assets/seo-rii-20261204/claims/9797-9809-linux-native.json)

Mac에서도 설치 가족 표기의 대소문자 공유와 대소문자만 다른 이름이 여러 개 설치됐을 때 기존 요청 표기를 유지하는 경계를 통과했다. [라이브러리 회귀](../assets/seo-rii-20261204/native-skia-library-validation.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. Linux Fontconfig 최소 환경과 실제 통과한 시스템 글꼴 이름·지역명 조회 검증을 인용한다.
