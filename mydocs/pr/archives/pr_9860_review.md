# PR #9860 리뷰 — 자리차지 표의 빈 줄과 이어받는 행

## 최종 판정

**승인.** 원 PR의 자리차지 표 배치 개선을 통합 후보에서 확인했다. 전체 CI와 통합 PR의 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9860](https://github.com/edwardkim/rhwp/pull/9860) · planet6897님 |
| 원 head | `8dc6fa2a19b6a5bc52c391f261dee27875748c50` |
| 체리픽 순서 | `9a407f14a5` → `3c1fb1cbbb`. 충돌 없음. |
| 정책 기준 | `upstream/devel` `dbabf7f88a3161c46f7c15c1af9150705ada4dfe` |
| 관련 이슈 | [#8481](https://github.com/edwardkim/rhwp/issues/8481), 자리차지 표 갈래의 부분 개선 |
| 원 CI | [Build & Test 및 Native Skia](https://github.com/edwardkim/rhwp/actions/runs/47313973347) 통과 |

## 구현 주장 대조

| 검토 쪽 | 계약 | 확인한 회귀 |
| --- | --- | --- |
| 11 | 용지 기준 표 띠 아래의 빈 host 줄이 저장 줄 상자만큼 전진한다. | `paper_band_pushed_empty_host_advances_its_own_line` |
| 79 | 쪽을 닫는 host의 문단 기준 표가 바깥 위 여백을 보존한다. | `page_closing_host_table_keeps_outer_top_margin` |
| 81 | 뒤 문단이 저장된 앞 간격을 보존한다. | `successor_after_host_line_keeps_its_spacing_before` |
| 137·138 | 문단 경계에서 이어지는 RowBreak 행의 잔여 높이가 선언 높이와 첫 조각의 차이와 같다. | `row_split_at_paragraph_boundary_carries_declared_remainder` |
| 전쪽 | 145쪽이 보존된다. | `page_count_matches_hancom_print` |

기준은 원 PR에 포함된 데스크톱 한컴 2024 `13.0.0.4225`의 `Hancom PDF 1.3.0.550` Print 출력이다. 메인터너 보정은 별도 원 PR #9861의 HWP 단 정의 저장 호환성에 적용했다.

## 변경을 확인한 쪽과 전쪽 결과

145쪽 모두 측정했다. Native와 fresh WASM의 전쪽 최저는 각각 80쪽 99.30%였다. 주장 범위인 11·79·81·137·138쪽은 두 경로에서 모두 100.00%였다.

| 쪽 | Native review · overlay | fresh WASM review · overlay |
| --- | --- | --- |
| 11 | [review](../assets/pr9860_9861_integration_20261204/urban/native/urban-p011-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/native/urban-p011-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p011-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p011-overlay.png) |
| 79 | [review](../assets/pr9860_9861_integration_20261204/urban/native/urban-p079-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/native/urban-p079-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p079-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p079-overlay.png) |
| 81 | [review](../assets/pr9860_9861_integration_20261204/urban/native/urban-p081-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/native/urban-p081-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p081-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p081-overlay.png) |
| 137 | [review](../assets/pr9860_9861_integration_20261204/urban/native/urban-p137-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/native/urban-p137-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p137-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p137-overlay.png) |
| 138 | [review](../assets/pr9860_9861_integration_20261204/urban/native/urban-p138-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/native/urban-p138-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p138-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p138-overlay.png) |
| 80 | [review](../assets/pr9860_9861_integration_20261204/urban/native/urban-p080-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/native/urban-p080-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p080-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p080-overlay.png) |
| 115 | [review](../assets/pr9860_9861_integration_20261204/urban/native/urban-p115-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/native/urban-p115-overlay.png) | [review](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p115-review.png) [overlay](../assets/pr9860_9861_integration_20261204/urban/wasm/urban-p115-overlay.png) |

원 PR 작성자의 표와 비교했을 때 Mac Native 80·115쪽의 표시값이 각각 0.06·0.02%p 낮았다. 원 PR head를 같은 Mac과 동일한 공급 환경에서 다시 빌드해 비교하니 두 쪽 모두 통합 후보와 PNG SHA-256이 쪽별로 같았다. fresh WASM 145쪽에는 원 PR 표보다 낮은 쪽이 없었다. [전쪽 TSV와 재측정 기록](../assets/pr9860_9861_integration_20261204/README.md#9860-자리차지-표)

Mac Chrome의 실제 Studio에서 로컬 글꼴 감지 후 기본 Canvas2D와 명시적 CanvasKit 모두 13·15·24쪽을 표시했다. 기본 경로에서는 145쪽 인쇄 미리보기도 열었다. 두 렌더러에서 Visual Sweep과 같은 글꼴 용량 오류는 발생하지 않았다. 이 실행에서 명시적 CanvasKit은 145쪽의 사전 검사에 0.4초, 첫 재생 전 로컬 글꼴 준비에 약 21초를 사용했다.

이 통합은 #8481의 자리차지 표 갈래를 개선한다. 이슈는 남은 범위를 추적한다.
