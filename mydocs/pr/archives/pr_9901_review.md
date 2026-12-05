# PR #9901 리뷰 — 복사한 HWP 차트의 독립 편집

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9901](https://github.com/edwardkim/rhwp/pull/9901) · `ArcSolver` |
| 원 head | `69a5a28f02381b9b4ee91182d212d89d429b0fab` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Closes #9895 |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `08551788549a8d5dea8603c1669b351353bc578a` | `457212c726a400a8aa9e80b4b2e1c4a7cc2f75b7` |
| `69a5a28f02381b9b4ee91182d212d89d429b0fab` | `6b7d26298e835c273685159c2e52928bc3ae2153` |

## 변경과 검토 범위

HWP5 OLE 차트를 같은 문서 안에 붙여넣으면 BinData 슬롯을 공유한다. 편집할 차트를 새 슬롯으로 옮겨 원 차트 값을 보존한다. 같은 문서의 참조 수와 복사 시점을 확인했다. 차트가 단독으로 쓰는 슬롯은 기존 방식으로 편집하고 저장 뒤 참조를 유지한다.

## 검증 입력과 결과

[검증 입력](../../../samples/issue7406/7406_OLE__CHART.hwp) · [회귀 검사](../../../tests/cases/issue_9895_hwp_chart_shared_slot.rs)

공개 WASM v0.9.0의 일반 편집·저장 경로에서 입력을 생성했습니다.
최신 WASM으로 변경한 뒤 저장 → 다시 열기 → 재저장 → 다시 열기의 두 회차에서
값·참조를 비교했습니다. 관측값과 저장본 해시를 아래 결과에 기록했습니다.

해당 PR의 반복 저장 검사 1건을 두 회차씩 실행해 모두 통과했습니다. 같은 입력을 사용한 devel은 0/1건을 통과했습니다.

- HWP OLE 원본·복사 차트 값 분리

[기준 관측](../assets/integration_9900_9908_20261206/legacy-repeat-save-base.json) · [후보 관측 및 해시](../assets/integration_9900_9908_20261206/legacy-repeat-save.json).

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
