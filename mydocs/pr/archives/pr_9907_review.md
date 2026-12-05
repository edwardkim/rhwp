# PR #9907 리뷰 — 엇갈린 메모와 링크 범위 보존

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9907](https://github.com/edwardkim/rhwp/pull/9907) · `ArcSolver` |
| 원 head | `9f609c27669fe129f2b082176d3e9f55153a9168` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Closes #9906 |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `c1c3cc5ce9c7e89c65e33e5160fc539a11134929` | `bde5122caa80bd2b9409a00824a4830d2b3de749` |
| `ab46537a7f2dac237c20c1494759b2087f8a9fe6` | `229fae14e2357b7a59cc0072dfdf3c1fe4854c0d` |
| `9f609c27669fe129f2b082176d3e9f55153a9168` | `8c99d068add084bdcb1a9d27b0f358797c40e82a` |

## 변경과 검토 범위

HWP는 필드 표식 종류로, HWPX는 시작 필드 ID로 끝의 짝을 선택한다. 엇갈린 필드가 상대쪽 끝을 가져가던 문제를 고친다. 메모가 링크의 시작이나 끝과 엇갈리는 두 방향과 정상 중첩 대조군을 두 저장 형식에서 확인했다.

## 검증 입력과 결과

[검증 입력](../../../samples/hwpx/blank_hwpx.hwpx) · [회귀 검사](../../../tests/cases/issue_9906_crossing_field_ranges.rs)

공개 WASM v0.9.0의 일반 편집·저장 경로에서 입력을 생성했습니다.
최신 WASM으로 변경한 뒤 저장 → 다시 열기 → 재저장 → 다시 열기의 두 회차에서
값·참조를 비교했습니다. 관측값과 저장본 해시를 아래 결과에 기록했습니다.

해당 PR의 반복 저장 검사 6건을 두 회차씩 실행해 모두 통과했습니다. 같은 입력을 사용한 devel은 2/6건을 통과했습니다.

- hwp cross-end 메모와 링크 범위
- hwp cross-start 메모와 링크 범위
- hwp nested 메모와 링크 범위
- hwpx cross-end 메모와 링크 범위
- hwpx cross-start 메모와 링크 범위
- hwpx nested 메모와 링크 범위

[기준 관측](../assets/integration_9900_9908_20261206/legacy-repeat-save-base.json) · [후보 관측 및 해시](../assets/integration_9900_9908_20261206/legacy-repeat-save.json).

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
