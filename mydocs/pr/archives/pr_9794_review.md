# PR #9794 검토 — 글꼴 교체 시 굵기와 윤곽 판정 캐시의 크기 제한

## 최종 판정

**승인.** 명시 공급한 굵은 face와 일반 face를 바꿔도 해당 프로그램의 공개 Native raster 픽셀이 유지됐다. [Rust 검증](../assets/seo-rii-20261204/rust-validation.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9794)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9794 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `7a195058f428aded05eb274a57759dac6a1dd3e5` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `7a195058f428aded05eb274a57759dac6a1dd3e5` | `01286b477be4158cfe49cd32903594c2f2b801c3` |

## 검토 범위

고유 face와 요청 이름에 대한 굵기·컬러 윤곽 판정이 캐시 한도 이후에도 올바른지 확인한다. 명시 공급 굵기와 공개 raster 출력의 재설정 전후 일치도 함께 본다.

## 검증 결과

Mac 공개 Native raster에서 공급한 굵은 face와 일반 face를 번갈아 교체하고, 각 face를 처음 사용한 캐시 없는 렌더 결과와 RGBA를 비교했다. 글꼴 프로그램 교체 뒤에도 같은 프로그램의 픽셀이 재현됐다. [Native 집중 회귀](../assets/seo-rii-20261204/rust-validation.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 글꼴 교체 전후 선택·렌더 출력과 제한 조건의 회귀 결과를 인용한다.
