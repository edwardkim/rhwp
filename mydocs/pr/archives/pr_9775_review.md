# PR #9775 검토 — GPU 메모리 검증에서 두 타일의 소유자를 확인

## 최종 판정

**승인.** 두 타일의 서로 다른 소유자를 확인하는 검증과 잘못된 영수증 거절을 확인했다. 판정 범위는 Python 계약이다. [검증](../assets/seo-rii-20261204/claims/9775-9776-python-contracts.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9775)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9775 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `a3a9b412bb99d06699689a2b02a9c848033eb01c` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `57221c5be7018af3332c5809d8064b04cc1d35b8` | `23edf65eb61f8fe1c7ef4debeb70d402002e9ac6` |
| `a3a9b412bb99d06699689a2b02a9c848033eb01c` | `40335aff3aad72630391cb7b4b05bfb3ed0f52ae` |

## 검토 범위

독립 수집한 publication의 그룹·타일 소유자에 근거하여 trim, idle, close 영수증을 판정한다. 실제 GPU 메모리 회수와 별도로 수집기의 합성 반례를 검증한다.

## 검증 결과

Ubuntu에서 메모리 증거, tile group 종료, Linux SDK runner, Linux qualification, desktop qualification의 Python 계약 108건을 실행했고 모두 통과했다. 두 타일의 제출·수집 소유자가 함께 빠진 경우도 거절한다. 이 실행의 대상은 수집기 계약이다. [실행한 Python 계약](../assets/seo-rii-20261204/claims/9775-9776-python-contracts.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. Python 계약의 실제 통과 건수와 두 타일 가짜 영수증 거절 결과를 인용한다.
