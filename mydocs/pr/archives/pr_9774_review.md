# PR #9774 검토 — 장문서 Skia 타일 재방문과 캐시 해제를 측정

## 최종 판정

**승인.** 공개 Native worker로 편람 383쪽과 보고서 195쪽의 타일 재방문·캐시 해제를 확인했다. [실행 증적](../assets/seo-rii-20261204/claims/9774-linux-long-document.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9774)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9774 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `de91c85bece99fd04093bf36ec783e452fe14fc0` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `24888c366eb159d24e4c39417ee9876fc1365e83` | `dbad660d7d309486ba8a7da6d5d891c43363abfe` |
| `de91c85bece99fd04093bf36ec783e452fe14fc0` | `9290a3a33cfff09f3a139cfe0e0c355debb0b7cf` |

## 검토 범위

공개 Native worker ABI에서 장문서의 쪽 크기 조회, CPU 타일 렌더와 버퍼 반환, 반복 방문 결과, 캐시 한도 축소를 확인한다. 대상은 편람 383쪽과 보고서 195쪽이다.

## 검증 결과

Ubuntu x86_64에서 편람 1·192·256·257·383쪽과 보고서 1·98·195쪽을 두 번 방문했다. 두 문서 모두 최초 방문과 재방문의 쪽별 RGBA 해시가 같았다. 재방문 타일 적중은 5회·3회였고, trim 뒤 각 문서의 타일 캐시는 0바이트였다. 두 사례 모두 worker 해제를 확인했다. [쪽별 RGBA·캐시 측정](../assets/seo-rii-20261204/claims/9774-linux-long-document.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 두 장문서의 방문 위치, 재방문 타일 적중, 캐시 비운 뒤의 보유량을 검토 문서에서 인용한다.
