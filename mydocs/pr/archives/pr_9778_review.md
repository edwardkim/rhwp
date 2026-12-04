# PR #9778 검토 — 합성 글꼴 판정 캐시의 원본 face와 보유 바이트 제한

## 최종 판정

**승인.** 합성 글꼴 캐시의 face 보존과 용량 제한을 Native Skia 경로에서 확인했다. [Rust 검증](../assets/seo-rii-20261204/rust-validation.json)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9778)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9778 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `c1d4682e29ae83d96758c20a64e7f9468752c6c2` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `c1d4682e29ae83d96758c20a64e7f9468752c6c2` | `f0135925ec3a7ec9b8ed75378f299e8d49e0baaf` |

## 검토 범위

합성 굵기·기울기 판정 캐시에 원본과 동일한 face의 강한 참조가 남는지 확인한다. 다시 연 글꼴 프로그램에 256항목·64 MiB 예산을 적용하는 경계도 함께 검토한다.

## 검증 결과

Mac Native Skia의 명시 공급 검사에서 판정 결과가 원본과 같은 일반 face의 참조가 miss와 hit 뒤에도 단독 소유로 남았다. 같은 family의 Regular·Bold 선택 검사도 통과했다. [Native Skia 라이브러리 실행](../assets/seo-rii-20261204/native-skia-library-validation.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 합성 글꼴 캐시의 원본 face 참조 보존, 다시 연 프로그램의 예산과 실제 Native Skia 실행 결과를 인용한다.
