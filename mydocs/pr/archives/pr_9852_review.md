# PR #9852 리뷰 — 부동 수식 옆 다른 층을 보존하는 도형 이동

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9852](https://github.com/edwardkim/rhwp/pull/9852) · `turbobit` |
| 원 head | `5fb077c10256f2385d2a54403697333f63d32c19` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9770 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `c12e8653a45fb94f0a190f2bca7bf2fdbe13536f` | `2ca20894d10140526981ddd88967b93ab98ced26` |
| `5fb077c10256f2385d2a54403697333f63d32c19` | `f1c70ce57176e2e6508e2f0bb3be232e3c79ba49` |

## 변경과 검토 범위

- 같은 층의 도형만 상대 이동하며, 변화한 순위의 undo·redo가 다른 층의 순위를 건드리지 않는지 확인합니다.
- #9851의 사각형 어울림 보정을 적용한 원 PR 합동 기준의 6쪽을 비교합니다.

## 전쪽 시각 대조

Native와 fresh WASM 각각 6쪽을 비교했고 최솟값은 각각 100.00%와 100.00%입니다.
독립 기준은 데스크톱 한컴 2024의 Hancom PDF Print입니다.
Native는 실제 Skia PNG, fresh WASM은 Chrome에서 실행한 Visual Sweep의 Canvas2D PNG입니다. 96 DPI에서 같은 쪽끼리 raw 실루엣을 비교했습니다.

- [대표 입력](../../../samples/issue9670/equation-front.hwpx) · [해당 한컴 PDF](../../../pdf/issue9670/hwpx/equation-front-2024.pdf) · [전쪽 TSV](../assets/integration_9146_20261205/claim-pages.tsv) · [입력·PDF 해시](../assets/integration_9146_20261205/claim-inputs.json)
- [실제 브라우저 Studio 순서 결과](../assets/integration_9146_20261205/9852/studio-zorder.json) · [재실행 화면](../assets/integration_9146_20261205/9852/studio-zorder.png)

### 대표 1쪽

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native Skia review](../assets/integration_9146_20261205/9852/native/hwpx-equation-front-2024/review/review_001.png) | ![Native Skia overlay](../assets/integration_9146_20261205/9852/native/hwpx-equation-front-2024/overlay/overlay_001.png) |
| fresh WASM | ![fresh WASM review](../assets/integration_9146_20261205/9852/wasm/hwpx-equation-front-2024/review/review_001.png) | ![fresh WASM overlay](../assets/integration_9146_20261205/9852/wasm/hwpx-equation-front-2024/overlay/overlay_001.png) |

글 앞 수식과 도형의 표시 층을 확인했습니다. Chromium에서 Studio의 순서 이동 명령을 HWP·HWPX 양쪽에 적용했습니다. 같은 층 도형의 순위만 10에서 0으로 바뀌었고 글 뒤 도형은 50을 유지했습니다. 실행 취소 뒤 HWP는 바이트까지 같았고 다시 실행하면 0·50을 재현했습니다.

## 실제 Studio 화면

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
