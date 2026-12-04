# PR #9783 검토 — 일반 한글·영문 run의 shaping 글꼴 조회 생략

## 최종 판정

**승인.** 일반 한글·영문 HWP의 전체 쪽 RGBA가 글꼴 관측 여부에 따라 달라지지 않았다. [Rust 검증](../assets/seo-rii-20261204/rust-validation.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9783)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9783 · `seo-rii` · `devel` |
| 접수 당시 | 변경 3파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `2dd13e4709221ec0887dc4fa9cb37fda25bc1a32` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `2dd13e4709221ec0887dc4fa9cb37fda25bc1a32` | `e4d0e5281f0e1c6d7d7eeec2c641547a472cde86` |

## 검토 범위

일반 한글·영문 run의 shaping 사전 조회를 생략해도 실제 Native 페이지의 RGBA가 관측 경로와 같은지 확인한다. 한글 자모·결합 부호·RTL과 글꼴 관측 모드는 기존 경로로 보낸다.

## 검증 결과

공개 `SkiaLayerRenderer`에서 `samples/re-font-batang-hancom.hwp`의 일반 한글·영문을 그린 전체 RGBA가 관측 경로와 같았다. [Native 집중 회귀](../assets/seo-rii-20261204/rust-validation.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 일반 한글·영문 run의 실제 공개 raster가 글꼴 관측 경로와 같았는지 인용한다.
