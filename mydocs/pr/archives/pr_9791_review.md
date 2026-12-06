# PR #9791 검토 — 닫힌 하위 경로 다음 타원호의 시작점 복원

## 최종 판정

**승인.** 브라우저 Canvas에서 닫힌 하위 경로 다음 타원호의 시작점을 확인했다. 소프트웨어 Canvas 회귀 13건이 통과했다. [GPU 읽기 경계 대조](../assets/seo-rii-20261204/claims/9791-browser-readback.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9791)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9791 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `673887070438466549c313a1545a7230da26b04c` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `673887070438466549c313a1545a7230da26b04c` | `9980ea37275aec6965eaeb4008f83acccf5d6ad2` |

## 검토 범위

Canvas2D가 닫힌 하위 경로 뒤 타원호를 올바른 시작점에 잇는지 검토한다. 첫 선·첫 Bézier·첫 퇴화 호의 암묵적 시작점과 복수 하위 경로를 브라우저 Path2D 출력에 대조한다.

## 검증 결과

Mac Chrome의 기본 Canvas 경로에서 기존 공개 문서 테스트 한 건이 오른쪽 용지 경계의 픽셀 차이로 실패했다. 고정 devel과 후보의 제품 WASM으로 같은 호출을 실행했을 때 두 버전에서 x=793인 같은 한 열, 1,123픽셀의 차이가 재현됐다. 소프트웨어 Canvas를 고정하자 두 버전의 반복 출력이 픽셀 단위로 같아졌고, 같은 테스트 바이너리에서 기존 공개 문서 검사와 새 타원호 검사까지 13건이 모두 통과했다. [브라우저 실행 기록](../assets/seo-rii-20261204/claims/9791-browser-readback.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 네 가지 Canvas 하위 경로와 브라우저 SVG Path2D 픽셀 대조의 결과 및 브라우저 검사 건수를 인용한다.
