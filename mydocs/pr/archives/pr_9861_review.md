# PR #9861 리뷰 — PDF 편집 가져오기와 HWP 1단 저장

## 최종 판정

**메인터너 보정 후 승인.** 이전 rhwp의 1단 저장본에서 사라지던 간격·구분선을 복원했다. 전체 CI와 통합 PR의 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9861](https://github.com/edwardkim/rhwp/pull/9861) · planet6897님 |
| 원 head | `f3c10d924e412d86d799fd4a5b42b30737c64d5b` |
| 메인터너 보정 | `9b66adf3ba` |
| 체리픽 순서 | `99d909aed8` → `7c225b4601` → `b9afbf8172` → `5805e7626f` → `944fff4864`. 충돌 없음. |
| 정책 기준 | `upstream/devel` `dbabf7f88a3161c46f7c15c1af9150705ada4dfe` |
| 관련 이슈 | [#8406](https://github.com/edwardkim/rhwp/issues/8406), 1쪽 PDF 편집 가져오기 갈래의 부분 개선 |
| 원 CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47314962828) 통과 |

## 검토 범위와 메인터너 보정

원 기여는 PDF 편집 가져오기의 100 HWPUNIT 기준 줄과 본문 끝 경계를 보정하고 1단에서 bit 12와 HWP 레코드의 저장 배치를 일치시킨다. 원 PR 검토에서 이전 rhwp의 12바이트 1단 저장본을 후보로 열면 간격 150 HWPUNIT가 0으로 바뀌는 것을 실제 CLI로 재현했다. 한컴 2010 저장본의 14바이트 너비·간격 쌍은 원 PR의 판독을 유지하고, 이전 rhwp의 짧은 레코드는 간격과 구분선을 기존 배치에 따라 읽는다. 기본 0단 정의도 읽기와 쓰기가 같은 배치를 쓴다.

| 입력과 경로 | 결과 |
| --- | --- |
| 이전 CLI가 생성한 1단 HWP를 보정된 CLI로 열고 HWPX로 변환 | `sameGap=150`, 입력 간격 보존 |
| 같은 HWP에서 본문을 편집하고 HWP로 저장한 뒤 다시 열어 HWPX로 변환 | `sameGap=150`, 재저장된 1단은 같은 너비 형식 |
| 실제 한컴 2010 저장본의 1단 너비·간격 쌍 | 32768/0 및 구분선 굵기 보존 |
| 기본 0단 정의를 저장 후 다시 열기 | 단 간격 보존 |
| 목적과 경계의 집중 회귀 | 도입 4건과 메인터너 보정 2건, 모두 통과 |

원 PR에 포함된 기준 PDF의 Creator는 한컴 2020·2024이며 Producer는 `Hancom PDF 1.3.0.550`이다. 원 PR TSV 24개의 값은 보존하며 Git 공백 검사에 걸린 CRLF만 LF로 정리했다.

이전 저장본의 본문을 두 차례 편집하면서 각각 HWP로 저장하고 재열기했다. 각 저장 직후 IR 비교 차이는 0건이며, 1쪽과 `sameGap=150`을 유지했다. 두 번째 재열기에서는 두 편집의 텍스트가 연속해 보존됐다.

원본 PDF 여섯 건을 `import-pdf --layout editable`로 다시 가져왔다. 결과 HWP는 모두 원 PR 첨부 입력과 바이트 단위로 동일한 1쪽이었다.

## 대표 Visual Sweep

각 결과 HWP를 원본 한컴 2020 Print와 같은 HWP의 한컴 2024 Print에 대조했다. Native 12건과 fresh WASM 12건이 모두 100.00%였다. [전쪽 TSV와 원본 목록](../assets/pr9860_9861_integration_20261204/README.md#9861-pdf-편집-가져오기와-1단-저장)

| 쪽 | Native review · overlay | fresh WASM review · overlay |
| --- | --- | --- |
| short 1쪽 | [review](../assets/pr9860_9861_integration_20261204/editable/native/short-hancom2024-p001-review.png) [overlay](../assets/pr9860_9861_integration_20261204/editable/native/short-hancom2024-p001-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/editable/wasm/short-hancom2024-p001-review.png) [overlay](../assets/pr9860_9861_integration_20261204/editable/wasm/short-hancom2024-p001-overlay.png) |
| widths 1쪽 | [review](../assets/pr9860_9861_integration_20261204/editable/native/widths-hancom2024-p001-review.png) [overlay](../assets/pr9860_9861_integration_20261204/editable/native/widths-hancom2024-p001-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/editable/wasm/widths-hancom2024-p001-review.png) [overlay](../assets/pr9860_9861_integration_20261204/editable/wasm/widths-hancom2024-p001-overlay.png) |

이 통합은 #8406의 1쪽 PDF 편집 가져오기 경계와 HWP 1단 저장 호환성을 개선한다. 이슈는 다른 가져오기 결함을 계속 추적한다.
