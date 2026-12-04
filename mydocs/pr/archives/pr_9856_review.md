# PR #9856 리뷰 — 도형 묶기·HWPX 변환에서 앵커 쪽 보존

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9856](https://github.com/edwardkim/rhwp/pull/9856) · `turbobit` |
| 원 head | `7112cd2a3b4ca1d465d4b0a519896d44e2ce75c4` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9759, #9807 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `62a22008cb39267195845b1193c7b78420b0a50d` | `49a249f0ac803e7127eea7103dcd5fec5960b96b` |
| `f8f8aa7a58d0475b806d1ebd7b151b10fa4b1bea` | `f61ecb535586295cbeaf7a257ca7600ebb6c0ac9` |
| `197039a63c18ebdb89e38fb5348b722185b25e80` | `3b0873b7f28122e3affc96e512998ab439f81f2b` |
| `e60dc5d228b0fee877ea29df653862d46c55c9cd` | `2361fde591d6cbb35b3dab64db71eaedb2e914b7` |
| `7112cd2a3b4ca1d465d4b0a519896d44e2ce75c4` | `af0a56fd473a6aa9652f66c5d5d7fc62137a70e4` |

## 변경과 검토 범위

- 그룹의 문서 순서상 첫 앵커와 두 자식의 소속을 확인합니다.
- 상충하는 종이 크기와 방향을 기록한 기존 표본은 쪽 차이를 진단하고, 원 PR에서 별도로 검증한 좁은 세로 용지 3종은 같은 한컴 2024 Print에 전쪽을 대조합니다.

## 전쪽 시각 대조

Native와 fresh WASM 각각 18쪽을 비교했고 최솟값은 각각 98.28%와 98.10%입니다.
독립 기준은 데스크톱 한컴 2024의 Hancom PDF Print입니다.
Native는 실제 Skia PNG, fresh WASM은 Chrome에서 실행한 Visual Sweep의 Canvas2D PNG입니다. 96 DPI에서 같은 쪽끼리 raw 실루엣을 비교했습니다.

- [대표 입력](../../../samples/issue9807/narrow-portrait-grouped.hwpx) · [해당 한컴 PDF](../../../pdf/issue9807/narrow-portrait-grouped-2024.pdf) · [전쪽 TSV](../assets/integration_9146_20261205/claim-pages.tsv) · [입력·PDF 해시](../assets/integration_9146_20261205/claim-inputs.json)
- [실제 WASM 편집·저장·재열기 결과](../assets/integration_9146_20261205/reopened-claim-edits.json)

### 대표 3쪽

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native Skia review](../assets/integration_9146_20261205/9856/native/narrow-portrait-grouped/review/review_003.png) | ![Native Skia overlay](../assets/integration_9146_20261205/9856/native/narrow-portrait-grouped/overlay/overlay_003.png) |
| fresh WASM | ![fresh WASM review](../assets/integration_9146_20261205/9856/wasm/narrow-portrait-grouped/review/review_003.png) | ![fresh WASM overlay](../assets/integration_9146_20261205/9856/wasm/narrow-portrait-grouped/overlay/overlay_003.png) |

6쪽 대조군에서 두 도형은 그룹 내부에 남았고 앵커 쪽은 3쪽으로 유지됐습니다. 원 PR의 방향이 상충하는 원본도 새 WASM으로 직접 변환·묶기, 두 번 저장·재열기했습니다. 자체 조판에서 변환 표본은 3쪽 중 2쪽, 묶기 표본은 10쪽 중 5쪽을 유지했습니다. 해당 원본의 한컴 Print는 각각 12쪽 중 6쪽, 49쪽 중 25쪽이며 같은 용지 조건으로 쪽별 합격을 판정하려면 별도의 페이지 설정 해석 검토가 필요합니다.

## 제출 점수와 같은 Mac 재측정

원 PR에 제출된 Native 최솟값은 98.33%였습니다. 원 PR head를 이 Mac에서 다시 빌드하고
같은 HWP/HWPX·한컴 Print·글꼴 공급·DPI로 측정하니 최솟값이 98.28%였습니다.
3개 표본 18쪽에서 원 PR head와 통합 후보의 Native PNG SHA-256과 raw 값이 모두 같았습니다.
1쪽에서 보이는 첫 줄 글자 배분 차이는 원 PR head에서도 재현됩니다.

fresh WASM도 같은 Mac에서 원 head와 후보 18쪽을 대조해 하락이 0쪽이었습니다. 그중 18쪽의 PNG SHA-256이 같았습니다. [두 출력의 쪽별 원 head·후보·제출값](../assets/integration_9146_20261205/9856/same-condition-original-head.tsv)

## 실제 Studio 화면

- `shape-group` 화면. [Canvas2D](../assets/integration_9146_20261205/studio/shape-group/canvas2d-screen.png) · [CanvasKit software](../assets/integration_9146_20261205/studio/shape-group/canvaskit-default-screen-software.png)
- [실제 요청·선택 backend와 브라우저가 받은 WASM SHA](../assets/integration_9146_20261205/studio/backend-verification.json)

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

[같은 쪽의 두 출력 review·overlay 목록](../assets/integration_9146_20261205/original-review-image-index.json)

| 검증 입력 및 쪽 | Native | fresh WASM |
| --- | ---: | ---: |
| narrow-portrait.hwp · p1 | 98.28% | 98.10% |
| narrow-portrait.hwp · p3 | 99.26% | 99.26% |
| narrow-portrait-converted.hwpx · p3 | 98.56% | 98.56% |
| narrow-portrait-grouped.hwpx · p3 | 98.56% | 98.56% |
