# PR #9792 검토 — 편집 기호가 있을 때만 글꼴과 문자 위치 준비

## 최종 판정

**승인.** 공백·탭·강제 줄바꿈의 공개 Native 편집 기호를 함께 출력한 픽셀을 개별 출력과 비교했다. [Rust 검증](../assets/seo-rii-20261204/rust-validation.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9792)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9792 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `f8715e0b2c8499b1ac8f3825692c0f928dc76114` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `f8715e0b2c8499b1ac8f3825692c0f928dc76114` | `b4e56190e6b78cd269c939b019f02c3d197da6ed` |

## 검토 범위

편집 기호가 없을 때 글꼴과 문자 위치 준비를 건너뛰고, 기호가 여러 개면 같은 글꼴을 공유한다. 공백·탭·줄바꿈 기호의 합성 RGBA와 각 기호를 따로 그린 결과를 대조한다.

## 검증 결과

Mac Native Skia 라이브러리 테스트에서 공백·탭·줄바꿈 기호를 함께 그린 잉크 위치가 각 부류를 따로 그린 잉크 위치의 합과 일치했다. [실행 결과](../assets/seo-rii-20261204/native-skia-library-validation.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 공백·탭·강제 줄바꿈 기호를 함께 그린 픽셀과 개별 출력의 합을 비교한 결과를 인용한다.
