# PR #9853 리뷰 — 부동 도형 이동의 음수 오프셋 보존

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9853](https://github.com/edwardkim/rhwp/pull/9853) · `turbobit` |
| 원 head | `75d6977854e77df0205fcce8a99cf1df275171f8` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9771 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `57c6466d5bde251201fb1285e1b719d99b89657e` | `ff51074e54530b5887b336d9910be6c555924d4f` |
| `75d6977854e77df0205fcce8a99cf1df275171f8` | `0c523de0dbcc2b18a17000020a25f0dc9b6dfa96` |

## 변경과 검토 범위

- HWP·HWPX 원본과 음수 이동 후 저장본의 수평·수직 오프셋과 두 번 저장한 값을 확인합니다.
- 같은 입력에 대한 한컴 2020·2024 Print 전쪽을 대조합니다.

## 전쪽 시각 대조

Native와 fresh WASM 각각 8쪽을 비교했고 최솟값은 각각 100.00%와 100.00%입니다.
독립 기준은 데스크톱 한컴의 Hancom PDF Print입니다. 한컴 2024를 적용했고, 원 PR에서 한컴 2020 인쇄도 제공한 조건은 두 기준 모두 대조했습니다.
Native는 실제 Skia PNG, fresh WASM은 Chrome에서 실행한 Visual Sweep의 Canvas2D PNG입니다. 96 DPI에서 같은 쪽끼리 raw 실루엣을 비교했습니다.

- [대표 입력](../../../samples/issue9771/signed-offset-after.hwp) · [해당 한컴 PDF](../../../pdf/issue9771/hwp/signed-offset-after-2024.pdf) · [전쪽 TSV](../assets/integration_9146_20261205/claim-pages.tsv) · [입력·PDF 해시](../assets/integration_9146_20261205/claim-inputs.json)
- [실제 WASM 편집·저장·재열기 결과](../assets/integration_9146_20261205/reopened-claim-edits.json)

### 대표 1쪽

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native Skia review](../assets/integration_9146_20261205/9853/native/hwp-signed-offset-after-2024/review/review_001.png) | ![Native Skia overlay](../assets/integration_9146_20261205/9853/native/hwp-signed-offset-after-2024/overlay/overlay_001.png) |
| fresh WASM | ![fresh WASM review](../assets/integration_9146_20261205/9853/wasm/hwp-signed-offset-after-2024/review/review_001.png) | ![fresh WASM overlay](../assets/integration_9146_20261205/9853/wasm/hwp-signed-offset-after-2024/overlay/overlay_001.png) |

음수 방향으로 이동한 도형의 표시 위치를 확인했습니다. 실제 WASM 이동에서 두 축에 각각 -56 HWPUNIT을 적용한 HWP·HWPX를 두 번 저장해 오프셋과 화면 좌표를 확인했습니다.

## 실제 Studio 화면

- `signed-offset` 화면. [Canvas2D](../assets/integration_9146_20261205/studio/signed-offset/canvas2d-screen.png) · [CanvasKit software](../assets/integration_9146_20261205/studio/signed-offset/canvaskit-default-screen-software.png)
- [실제 요청·선택 backend와 브라우저가 받은 WASM SHA](../assets/integration_9146_20261205/studio/backend-verification.json)

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

[같은 쪽의 두 출력 review·overlay 목록](../assets/integration_9146_20261205/original-review-image-index.json)

| 검증 입력 및 쪽 | Native | fresh WASM |
| --- | ---: | ---: |
| signed-offset-before.hwp · p1 | 100.00% | 100.00% |
| signed-offset-after.hwp · p1 | 100.00% | 100.00% |
| signed-offset-before.hwpx · p1 | 100.00% | 100.00% |
| signed-offset-after.hwpx · p1 | 100.00% | 100.00% |
