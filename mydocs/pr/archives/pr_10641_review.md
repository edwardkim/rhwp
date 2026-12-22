# PR #10641 리뷰 — 저장·재열기 검증용 원본 26종 추가

## 최종 판정

**승인.** 공통 최종 게이트 완료 후 확정한다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10641](https://github.com/edwardkim/rhwp/pull/10641) / planet6897 |
| 원 head | `55237d60d82a62718b6797140b6ca93164bae03e` |
| 최신 기준 | `962a25fa1499cf9fce808042050c692f27bca713` |
| 검토 브랜치 | `review/integration-20261222-batch17` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `55237d60d82a62718b6797140b6ca93164bae03e` | `42704f82b2081be36f139f49070c700bfe35b240` |

## 변경 검토와 증적

추가한 공개 자료 26개(135쪽)의 SHA-256을 원 PR과 일치시켰다. Native의 HWP/HWPX 변환과 두 차례 재열기, 실제 WASM의 26개 저장 경로에서 모두 쪽수 유지. 추가로 지정한 7개 양식에서 다른 셀과 셀 개수를 유지하며 대상 셀만 수정했다. 문서 연결·메모·HWPX 전용 링크 및 metatag의 원본 속성을 Native·WASM 각각 19개 대상에서 직접 HWPX로 2회 저장하여 전부 보존했다. HWP 경유 왕복은 쪽수 계약을 검사했으며 HWPX 전용 확장 속성의 보존은 직접 HWPX 왕복에서 판정했다. 이전 #10628·#10630·#10631·#10635에서 반영한 코드는 유지한다.

[파일 동일성](../assets/issues-oldest-batch17-20261222/10641/sample-identity.json) · [Native 왕복](../assets/issues-oldest-batch17-20261222/10641/native-roundtrip.json) · [WASM 왕복](../assets/issues-oldest-batch17-20261222/10641/wasm-roundtrip.json) · [셀 편집](../assets/issues-oldest-batch17-20261222/10641/native-cell-edits.json) · [속성 왕복](../assets/issues-oldest-batch17-20261222/10641/attribute-roundtrip.json)

## 최종 공통 검증

[통합 검증](../assets/issues-oldest-batch17-20261222/README.md)에 검증 head·결과 및 CI 상태를 기록한다.

## Merge 후 contributor PR comment 계획

원 head `55237d60d82a62718b6797140b6ca93164bae03e`의 반영 범위와 개별 검증 결과, 실제 메인터너 보정의 원인 및 대조 자료를 최종 병합 SHA에 고정하여 연결한다. 통합 PR의 CI 및 후속처리 기록을 연결하고 원 PR의 리뷰·종료를 확인한다.
