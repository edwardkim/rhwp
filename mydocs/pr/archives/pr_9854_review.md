# PR #9854 리뷰 — 같은 행간을 적용할 때 저장 줄 보존

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9854](https://github.com/edwardkim/rhwp/pull/9854) · `turbobit` |
| 원 head | `2d1c87e5ea6a67142a965563a355989881df060b` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9784 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `5dbfa39f44649a087ed21350f41b796f296da8eb` | `0faf18826dc52923c282e90ed99ae6a2349fa90c` |
| `69e99d7e63842a9bfbfdedca40bada4e530e8df4` | `19af90d5e957aa684f40f468db3cccfb6fa2c85a` |
| `2d1c87e5ea6a67142a965563a355989881df060b` | `9c504a7b4aeb5c44916e160d00df7ee336f100eb` |

## 변경과 검토 범위

- 본문과 중첩 표 칸의 같은 행간 지정이 줄 높이·위치·쪽 나눔을 보존하며, 다른 값은 다시 조판하는지 확인합니다.
- 원본과 동일 행간을 지정한 저장본을 한컴 2020·2024 Print 및 원 PR TSV와 대조합니다.

## 전쪽 시각 대조

Native와 fresh WASM 각각 18쪽을 비교했고 최솟값은 각각 100.00%와 100.00%입니다.
독립 기준은 데스크톱 한컴의 Hancom PDF Print입니다. 한컴 2024를 적용했고, 원 PR에서 한컴 2020 인쇄도 제공한 조건은 두 기준 모두 대조했습니다.
Native는 실제 Skia PNG, fresh WASM은 Chrome에서 실행한 Visual Sweep의 Canvas2D PNG입니다. 96 DPI에서 같은 쪽끼리 raw 실루엣을 비교했습니다.

- [대표 입력](../../../samples/issue9784/inner-table-01-same-spacing.hwpx) · [해당 한컴 PDF](../../../pdf/issue9784/hwpx/inner-table-01-same-spacing-2024.pdf) · [전쪽 TSV](../assets/integration_9146_20261205/claim-pages.tsv) · [입력·PDF 해시](../assets/integration_9146_20261205/claim-inputs.json)
- [실제 WASM 편집·저장·재열기 결과](../assets/integration_9146_20261205/reopened-claim-edits.json)

### 대표 1쪽

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native Skia review](../assets/integration_9146_20261205/9854/native/hwpx-inner-table-01-same-spacing-2024/review/review_001.png) | ![Native Skia overlay](../assets/integration_9146_20261205/9854/native/hwpx-inner-table-01-same-spacing-2024/overlay/overlay_001.png) |
| fresh WASM | ![fresh WASM review](../assets/integration_9146_20261205/9854/wasm/hwpx-inner-table-01-same-spacing-2024/review/review_001.png) | ![fresh WASM overlay](../assets/integration_9146_20261205/9854/wasm/hwpx-inner-table-01-same-spacing-2024/overlay/overlay_001.png) |

두 쪽짜리 중첩 표의 첫 쪽 줄과 분할 위치를 확인했습니다. 실제 WASM에서 본문과 직접·중첩 셀에 기존 행간을 다시 지정한 뒤 HWP·HWPX 각각 두 번 저장해 전쪽 텍스트 레이아웃이 같음을 확인했습니다. 행간을 바꾼 대조군은 Native 회귀에서 재조판과 새 값 보존을 확인했습니다.

## 실제 Studio 화면

- `stored-cell-spacing` 화면. [Canvas2D](../assets/integration_9146_20261205/studio/stored-cell-spacing/canvas2d-screen.png) · [CanvasKit software](../assets/integration_9146_20261205/studio/stored-cell-spacing/canvaskit-default-screen-software.png)
- [실제 요청·선택 backend와 브라우저가 받은 WASM SHA](../assets/integration_9146_20261205/studio/backend-verification.json)

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

[같은 쪽의 두 출력 review·overlay 목록](../assets/integration_9146_20261205/original-review-image-index.json)

| 검증 입력 및 쪽 | Native | fresh WASM |
| --- | ---: | ---: |
| re-03-latin-only-hancom.hwp · p1 | 100.00% | 100.00% |
| inner-table-01.hwp · p1 | 100.00% | 100.00% |
| inner-table-01.hwp · p2 | 100.00% | 100.00% |
| inner-table-01-same-spacing.hwp · p1 | 100.00% | 100.00% |
| inner-table-01-same-spacing.hwp · p2 | 100.00% | 100.00% |
| inner-table-01-same-spacing.hwpx · p1 | 100.00% | 100.00% |
| inner-table-01-same-spacing.hwpx · p2 | 100.00% | 100.00% |
| re-03-latin-only-hancom-same-spacing.hwp · p1 | 100.00% | 100.00% |
| re-03-latin-only-hancom-same-spacing.hwpx · p1 | 100.00% | 100.00% |
