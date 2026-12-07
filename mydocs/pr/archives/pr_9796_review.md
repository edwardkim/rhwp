# PR #9796 검토 — 라오어 모음과 성조를 앞 글자에 결합

## 최종 판정

**메인터너 보정 후 수용 가능 — 라오어 모음·성조 결합 범위의 로컬 검증 완료.** 원 PR의 Mac 회귀가 단독 자음과 셰이핑한 음절의 x 차이에서 실패했다. jangster77이 해당 음절의 자음 몸통을 기준으로 검사를 수정했다. 실제 기준 출력의 성조 이탈을 구별했고 보정 후 공개 Native paint 11건이 통과했다. [잉크 경계 대조](../assets/seo-rii-20261204/claims/9796/ink-attachment-check.json) · [Rust 검증](../assets/seo-rii-20261204/rust-validation.json)

원 head `72f7e020f3b89e24a0dfd3c7b59d410c1482d9a1`, 보정 `da24ca417952db58f41ea27424a1d5abc84309a7`, 검토한 통합 head `da24ca417952db58f41ea27424a1d5abc84309a7`. 보정이 포함된 통합 PR을 병합 대상으로 삼는다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9796)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9796 · `seo-rii` · `devel` |
| 접수 당시 | 변경 3파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `72f7e020f3b89e24a0dfd3c7b59d410c1482d9a1` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `7832f211e0c9a242b1e91894dbb4a71423f81004` | `ce85d5fea2ce2db47d0b0ab22e6bda2e8765d310` |
| `72f7e020f3b89e24a0dfd3c7b59d410c1482d9a1` | `f4a4a64e5c8a017b95abe54510376811eac76cb1` |

## 검토 범위

같은 DejaVu Sans를 공급하고 라오어 높은 자음 ປ의 모음·성조가 원래 음절에 결합하는지 공개 Native PNG에서 확인한다. 단독 자음과 ດັ를 대조한다.

## 검증 결과

같은 DejaVu Sans에서 성조 추가 줄의 잉크 오른쪽 x는 158→148, 위쪽 y는 367→360으로 바뀌었다. 단독 자음의 영역은 동일했다. [측정 JSON](../assets/seo-rii-20261204/claims/native-claim-comparison.json) · [기준 raw](../assets/seo-rii-20261204/claims/9796/base/stacked-marks.png) · [후보 raw](../assets/seo-rii-20261204/claims/9796/candidate/stacked-marks.png)

초기 Mac 검사에서 기본 자음의 오른쪽 x=143에 고정한 5px 허용치보다 결합 음절 전체가 1px 더 이동했다. 새 검사는 모음·성조가 결합한 각 음절의 자음 몸통을 기준으로 삼는다. 같은 RGB 판정으로 기존 출력의 성조는 자음보다 17px 오른쪽에 있었고 후보에서는 그 이탈이 0px였다. 보정 커밋 `da24ca417952db58f41ea27424a1d5abc84309a7`에서 렌더러 코드는 그대로 두고 회귀 조건만 수정했다. macOS 최소 글꼴 환경의 공개 Native paint 11건이 통과했다. [결합 위치 비교](../assets/seo-rii-20261204/claims/9796/ink-attachment-check.json) · [회귀 결과](../assets/seo-rii-20261204/rust-validation.json)

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. DejaVu Sans를 사용한 1쪽 HWPX의 높은 자음·모음·성조 영역을 비교한다. 독립 Print의 출처를 주장하지 않고 실제 병합 SHA의 기준·후보 Native raw 두 장과 좌표 증적을 연결한다.
