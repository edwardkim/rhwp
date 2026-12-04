# PR #9857 리뷰 — 정수 순위 경계에서 요청한 도형 순서

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9857](https://github.com/edwardkim/rhwp/pull/9857) · `turbobit` |
| 원 head | `c78ca0886eb1e552a111ffa0831276e41bc41c22` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9810 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `e50e30d97a0b83b5656b5879e8bb67dc251b1341` | `ddd10147f6278c3f4d5a79df482298a8f60998e8` |
| `15c1c75de669c20b4eb13843cd6a41aa5b2a34aa` | `a35e96757b6cded990716303c2f757a3cba002df` |
| `c78ca0886eb1e552a111ffa0831276e41bc41c22` | `830667b7e3da196aac778ed8ca3d785ab9a713c9` |

## 변경과 검토 범위

- 정수 상·하한에서 대상·이웃 순위, 다른 층의 보존, undo·redo 및 실패 원자성을 확인합니다.
- 상한 경계의 이동 전·후 HWP를 한컴 2020·2024 Print와 전쪽 대조합니다.

## 전쪽 시각 대조

Native와 fresh WASM 각각 4쪽을 비교했고 최솟값은 각각 100.00%와 100.00%입니다.
독립 기준은 데스크톱 한컴의 Hancom PDF Print입니다. 한컴 2024를 적용했고, 원 PR에서 한컴 2020 인쇄도 제공한 조건은 두 기준 모두 대조했습니다.
Native는 실제 Skia PNG, fresh WASM은 Chrome에서 실행한 Visual Sweep의 Canvas2D PNG입니다. 96 DPI에서 같은 쪽끼리 raw 실루엣을 비교했습니다.

- [대표 입력](../../../samples/issue9810/rank-upper-after.hwp) · [해당 한컴 PDF](../../../pdf/issue9810/hwp/rank-upper-after-2024.pdf) · [전쪽 TSV](../assets/integration_9146_20261205/claim-pages.tsv) · [입력·PDF 해시](../assets/integration_9146_20261205/claim-inputs.json)
- [실제 WASM 편집·저장·재열기 결과](../assets/integration_9146_20261205/reopened-claim-edits.json)

### 대표 1쪽

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native Skia review](../assets/integration_9146_20261205/9857/native/hwp-rank-upper-after-2024/review/review_001.png) | ![Native Skia overlay](../assets/integration_9146_20261205/9857/native/hwp-rank-upper-after-2024/overlay/overlay_001.png) |
| fresh WASM | ![fresh WASM review](../assets/integration_9146_20261205/9857/wasm/hwp-rank-upper-after-2024/review/review_001.png) | ![fresh WASM overlay](../assets/integration_9146_20261205/9857/wasm/hwp-rank-upper-after-2024/overlay/overlay_001.png) |

실제 WASM에서 위쪽 도형의 순위를 2,147,483,647까지 이동하면서 이웃을 2,147,483,646으로 재배치했습니다. HWP·HWPX 각각 두 번 저장·재열기했고 실행 취소와 다시 실행 때 순위가 복원됐습니다. 32비트 하한과 동일 순위 반례는 Native 회귀에서 확인했습니다.

## 실제 Studio 화면

- `rank-upper` 화면. [Canvas2D](../assets/integration_9146_20261205/studio/rank-upper/canvas2d-screen.png) · [CanvasKit software](../assets/integration_9146_20261205/studio/rank-upper/canvaskit-default-screen-software.png)
- [실제 요청·선택 backend와 브라우저가 받은 WASM SHA](../assets/integration_9146_20261205/studio/backend-verification.json)

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

[같은 쪽의 두 출력 review·overlay 목록](../assets/integration_9146_20261205/original-review-image-index.json)

| 검증 입력 및 쪽 | Native | fresh WASM |
| --- | ---: | ---: |
| rank-upper-before.hwp · p1 | 100.00% | 100.00% |
| rank-upper-after.hwp · p1 | 100.00% | 100.00% |
