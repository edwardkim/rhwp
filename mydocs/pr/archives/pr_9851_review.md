# PR #9851 리뷰 — 부동 수식 표시 층과 사각형 어울림

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9851](https://github.com/edwardkim/rhwp/pull/9851) · `turbobit` |
| 원 head | `67cb4254afcf5e07f5958d1181bda8958512c913` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9670, #9770 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `7af3191279e8360e23e33f2243478fbc09134481` | `6a45ecd3fc445e6425422dfb138f2ebd0f1ab64a` |
| `ee15d934ffb6962c91056de521c0258d34760cb9` | `62b25d2b112a7a3d91bbc0c50bf6cea31254f631` |
| `d44ee3aad9afa48b62d79dc5e19e7c7e0050bb40` | `a0e229a94b76c7b857ae5d1b52efaeea734646ae` |
| `bbc6369dc67371aa8487f4dfede2ba06b84ecc77` | `c67babd66580563fac80f6c152d2e83ec875d2e7` |
| `67cb4254afcf5e07f5958d1181bda8958512c913` | `968d720e6f744214819deb195bc95a4a5767ffe2` |

## 변경과 검토 범위

- 같은 층의 한 단계 이동, 글 앞·글 뒤 표시 및 사각형이 본문 배제 영역을 차지하는지 확인합니다.
- HWP·HWPX 8개 표본의 한컴 2024 Print 및 제출 TSV를 대조합니다.

## 전쪽 시각 대조

Native와 fresh WASM 각각 8쪽을 비교했고 최솟값은 각각 100.00%와 100.00%입니다.
독립 기준은 데스크톱 한컴 2024의 Hancom PDF Print입니다.
Native는 실제 Skia PNG, fresh WASM은 Chrome에서 실행한 Visual Sweep의 Canvas2D PNG입니다. 96 DPI에서 같은 쪽끼리 raw 실루엣을 비교했습니다.

- [대표 입력](../../../samples/issue9670/equation-square.hwp) · [해당 한컴 PDF](../../../pdf/issue9670/hwp/equation-square-2024.pdf) · [전쪽 TSV](../assets/integration_9146_20261205/claim-pages.tsv) · [입력·PDF 해시](../assets/integration_9146_20261205/claim-inputs.json)

### 대표 1쪽

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native Skia review](../assets/integration_9146_20261205/9851/native/hwp-equation-square-2024/review/review_001.png) | ![Native Skia overlay](../assets/integration_9146_20261205/9851/native/hwp-equation-square-2024/overlay/overlay_001.png) |
| fresh WASM | ![fresh WASM review](../assets/integration_9146_20261205/9851/wasm/hwp-equation-square-2024/review/review_001.png) | ![fresh WASM overlay](../assets/integration_9146_20261205/9851/wasm/hwp-equation-square-2024/overlay/overlay_001.png) |

사각형 오른쪽 본문과 부동 수식이 모두 표시됩니다. HWP 1쪽 Native는 devel의 91.97%에서 100.00%로 올랐습니다.

## 실제 Studio 화면

- `equation-square` 화면. [Canvas2D](../assets/integration_9146_20261205/studio/equation-square/canvas2d-screen.png) · [CanvasKit software](../assets/integration_9146_20261205/studio/equation-square/canvaskit-software-local-font.png)
- `equation-front` 화면. [Canvas2D](../assets/integration_9146_20261205/studio/equation-front/canvas2d-screen.png) · [CanvasKit software](../assets/integration_9146_20261205/studio/equation-front/canvaskit-software-local-font.png)
- [실제 요청·선택 backend와 브라우저가 받은 WASM SHA](../assets/integration_9146_20261205/studio/backend-verification.json)

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

[같은 쪽의 두 출력 review·overlay 목록](../assets/integration_9146_20261205/original-review-image-index.json)

| 검증 입력 및 쪽 | Native | fresh WASM |
| --- | ---: | ---: |
| equation-behind.hwp · p1 | 100.00% | 100.00% |
| equation-behind.hwpx · p1 | 100.00% | 100.00% |
| equation-front.hwp · p1 | 100.00% | 100.00% |
| equation-front.hwpx · p1 | 100.00% | 100.00% |
| equation-square.hwp · p1 | 100.00% | 100.00% |
| equation-square.hwpx · p1 | 100.00% | 100.00% |
| plane-before.hwp · p1 | 100.00% | 100.00% |
| plane-before.hwpx · p1 | 100.00% | 100.00% |
