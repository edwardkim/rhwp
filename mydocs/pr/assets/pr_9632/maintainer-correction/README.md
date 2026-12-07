# PR #9632 메인테이너 보정 시각 증거

- 보정 코드 commit `f27e5149fbf5628a34bb3c333186636018fca16f`
- 최신 devel 검증 commit `e0994db754e28bf66849fc29736f21937df0e934`, tree `4716d159f100bc409b07260a24e84b6e2a98db73`
- 검증일 2026-12-01 KST. PDFium 153.0.7999.0 (pypdfium2 5.13.0), 96 DPI, 2022 조판, 독립 한컴 2020 Print 대비 색상 경계 보정 전 2px 실루엣 일치율.
- 원본은 `samples/pk40991_overlay_nested/grow-tail-only-continuation.hwpx`, SHA-256 `2916db8bb9176814114d7d9f71ace0154f264d7c50f6450e9cdb488704ef4ac5`.
- 비교 Print는 `pdf/pr9349-cell-floats/grow-tail-only-continuation-2020.pdf`, SHA-256 `418fbbbeacd5dc922dc972d0cbca022933df1159c7331a2d7e5e50ed6b7b89ab`.
- Print의 1쪽 바깥 가로 괘선 y는 약 89.643pt와 978.277pt다. 96 DPI 기준 간격은 1184.85px다. Rust 회귀 검사는 하단 괘선 중심 y=1304.37px를 허용 오차 2px로 비교한다.
- 같은 쪽 전체 PNG를 비교했다. 1쪽 하단 괘선과 2쪽 나머지 행을 review·overlay에서 확인했다.

| 입력 | 전체 쪽 | 전쪽 최저 Native | 전쪽 최저 fresh WASM |
|---|---:|---:|---:|
| cold-cell-row-page-end | 2 | [100.00%](cold-cell-row-page-end/native/silhouette.tsv) | [99.99%](cold-cell-row-page-end/wasm/silhouette.tsv) |
| ctl-no-cold-page-end | 2 | [100.00%](ctl-no-cold-page-end/native/silhouette.tsv) | [99.99%](ctl-no-cold-page-end/wasm/silhouette.tsv) |
| grow-tail-only-continuation | 2 | [100.00%](grow-tail-only-continuation/native/silhouette.tsv) | [100.00%](grow-tail-only-continuation/wasm/silhouette.tsv) |
| overlay-tail-cell-taller | 1 | [100.00%](overlay-tail-cell-taller/native/silhouette.tsv) | [99.99%](overlay-tail-cell-taller/wasm/silhouette.tsv) |
| overlay-tail-rows-overflow | 2 | [100.00%](overlay-tail-rows-overflow/native/silhouette.tsv) | [100.00%](overlay-tail-rows-overflow/wasm/silhouette.tsv) |
| row-height-sweep | 1 | [100.00%](row-height-sweep/native/silhouette.tsv) | [100.00%](row-height-sweep/wasm/silhouette.tsv) |

- 괘선 사례 [Native 1쪽 review](grow-tail-only-continuation/native/review_001.png) · [Native 2쪽 review](grow-tail-only-continuation/native/review_002.png) · [Native overlay](grow-tail-only-continuation/native/overlay_001.png).
- 괘선 사례 [fresh WASM 1쪽 review](grow-tail-only-continuation/wasm/review_001.png) · [fresh WASM 2쪽 review](grow-tail-only-continuation/wasm/review_002.png) · [fresh WASM overlay](grow-tail-only-continuation/wasm/overlay_001.png).
