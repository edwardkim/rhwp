# PR #9631 메인테이너 보정 시각 증거

- 보정 코드 commit `fb5441b35e55c9da49e81612b6bf7ca756546f54`
- 최신 devel 검증 commit `d94b1039091c807626cd986e1250ea2fed1b84e8`, tree `0cfa2da9a9bcce91889ba598e3344f9a862d68d9`
- 검증일 2026-12-01 KST. PDFium 153.0.7999.0 (pypdfium2 5.13.0), 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율.
- 두 표는 원 PR의 한컴 2020 Print를 재사용했다. 단일 표는 #8581의 같은 HWP5와 한컴 2020·2024 Print를 각각 비교했다.
- 기존 단일 표는 한컴 2020·2024 Print에서 다음 문단 상단 268.36px에 놓였다. 보정 후보의 Native·fresh WASM RenderTree 상단은 268.3px이었다.
- 원 #8581의 실패 예측은 공백만 있는 한 줄을 더 만들어 다음 문단 상단을 289.6px에 놓는 것이었다. 독립 검토에서 후행 공백 15개인 문단은 한컴이 실제로 그 한 줄을 차지했다.

| 입력 | 전체 쪽 | 전쪽 최저 Native | 전쪽 최저 fresh WASM |
|---|---:|---:|---:|
| tac_trailing_space_nols-2020 | 1 | [100.00%](tac_trailing_space_nols-2020/native/silhouette.tsv) | [100.00%](tac_trailing_space_nols-2020/wasm/silhouette.tsv) |
| tac_trailing_space_nols-2024 | 1 | [100.00%](tac_trailing_space_nols-2024/native/silhouette.tsv) | [100.00%](tac_trailing_space_nols-2024/wasm/silhouette.tsv) |
| two_tac_trailing_spaces-2020 | 2 | [100.00%](two_tac_trailing_spaces-2020/native/silhouette.tsv) | [100.00%](two_tac_trailing_spaces-2020/wasm/silhouette.tsv) |

- 한컴 2024 [Native review](tac_trailing_space_nols-2024/native/review_001.png) · [Native overlay](tac_trailing_space_nols-2024/native/overlay_001.png) · [fresh WASM review](tac_trailing_space_nols-2024/wasm/review_001.png) · [fresh WASM overlay](tac_trailing_space_nols-2024/wasm/overlay_001.png).
- [원 #8581 설명](https://github.com/edwardkim/rhwp/pull/8581), [반영 커밋](https://github.com/edwardkim/rhwp/commit/041f922d2bc56d288c5d190212bb0fa62f1503e4).
