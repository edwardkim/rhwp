# 연결선 위치 갱신 검증 자료

검증한 소스 커밋은 `3c95c2d129545980c4e81116a19d24130898bbaa`입니다. 비교는 한컴 Print 기준 PDF와 96 DPI·2px raw 실루엣을 사용했습니다.

## 회귀 사례

연결선 갱신 뒤 HWP와 HWPX로 저장한 문서를 확인했습니다. 같은 페이지의 연결점, 꺾임 또는 곡선, 주변 개체를 함께 비교했습니다.

| 표본 | 출력 경로 | 페이지별 TSV | 리뷰 | 오버레이 |
| --- | --- | --- | --- | --- |
| `connector-arc-hwp` | native | [TSV](affected/native/connector-arc-hwp/silhouette.tsv) | [이미지](affected/native/connector-arc-hwp/review.png) | [오버레이](affected/native/connector-arc-hwp/overlay.png) |
| `connector-arc-hwpx` | native | [TSV](affected/native/connector-arc-hwpx/silhouette.tsv) | [이미지](affected/native/connector-arc-hwpx/review.png) | [오버레이](affected/native/connector-arc-hwpx/overlay.png) |
| `connector-stroke-hwp` | native | [TSV](affected/native/connector-stroke-hwp/silhouette.tsv) | [이미지](affected/native/connector-stroke-hwp/review.png) | [오버레이](affected/native/connector-stroke-hwp/overlay.png) |
| `connector-stroke-hwpx` | native | [TSV](affected/native/connector-stroke-hwpx/silhouette.tsv) | [이미지](affected/native/connector-stroke-hwpx/review.png) | [오버레이](affected/native/connector-stroke-hwpx/overlay.png) |
| `connector-arc-hwp` | wasm | [TSV](affected/wasm/connector-arc-hwp/silhouette.tsv) | [이미지](affected/wasm/connector-arc-hwp/review.png) | [오버레이](affected/wasm/connector-arc-hwp/overlay.png) |
| `connector-arc-hwpx` | wasm | [TSV](affected/wasm/connector-arc-hwpx/silhouette.tsv) | [이미지](affected/wasm/connector-arc-hwpx/review.png) | [오버레이](affected/wasm/connector-arc-hwpx/overlay.png) |
| `connector-stroke-hwp` | wasm | [TSV](affected/wasm/connector-stroke-hwp/silhouette.tsv) | [이미지](affected/wasm/connector-stroke-hwp/review.png) | [오버레이](affected/wasm/connector-stroke-hwp/overlay.png) |
| `connector-stroke-hwpx` | wasm | [TSV](affected/wasm/connector-stroke-hwpx/silhouette.tsv) | [이미지](affected/wasm/connector-stroke-hwpx/review.png) | [오버레이](affected/wasm/connector-stroke-hwpx/overlay.png) |

## 기여자 공통 보호 문서

Debian 12 arm64와 Chromium 156.0.8078.114에서 공식 공통 보호 도구를 실행했습니다. 네 표본의 두 출력 경로 모두 통과했습니다.

| 표본 | 출력 경로 | 페이지별 TSV | 리뷰 | 오버레이 |
| --- | --- | --- | --- | --- |
| `re-03-latin-only-hancom.hwp` | native | [TSV](contributor/native/52ee61fe7201e36b/silhouette.tsv) | [이미지](contributor/native/52ee61fe7201e36b/review.png) | [오버레이](contributor/native/52ee61fe7201e36b/overlay.png) |
| `re-03-latin-only-hancom.hwp` | wasm | [TSV](contributor/wasm/52ee61fe7201e36b/silhouette.tsv) | [이미지](contributor/wasm/52ee61fe7201e36b/review.png) | [오버레이](contributor/wasm/52ee61fe7201e36b/overlay.png) |
| `angle-2400.hwpx` | native | [TSV](contributor/native/59f6ab1155623bda/silhouette.tsv) | [이미지](contributor/native/59f6ab1155623bda/review.png) | [오버레이](contributor/native/59f6ab1155623bda/overlay.png) |
| `angle-2400.hwpx` | wasm | [TSV](contributor/wasm/59f6ab1155623bda/silhouette.tsv) | [이미지](contributor/wasm/59f6ab1155623bda/review.png) | [오버레이](contributor/wasm/59f6ab1155623bda/overlay.png) |
| `pic-crop-01.hwp` | native | [TSV](contributor/native/cdacd874b6e6ac66/silhouette.tsv) | [이미지](contributor/native/cdacd874b6e6ac66/review.png) | [오버레이](contributor/native/cdacd874b6e6ac66/overlay.png) |
| `pic-crop-01.hwp` | wasm | [TSV](contributor/wasm/cdacd874b6e6ac66/silhouette.tsv) | [이미지](contributor/wasm/cdacd874b6e6ac66/review.png) | [오버레이](contributor/wasm/cdacd874b6e6ac66/overlay.png) |
| `shape-group-02.hwp` | native | [TSV](contributor/native/d03a9dde3d5dc7ac/silhouette.tsv) | [이미지](contributor/native/d03a9dde3d5dc7ac/review.png) | [오버레이](contributor/native/d03a9dde3d5dc7ac/overlay.png) |
| `shape-group-02.hwp` | wasm | [TSV](contributor/wasm/d03a9dde3d5dc7ac/silhouette.tsv) | [이미지](contributor/wasm/d03a9dde3d5dc7ac/review.png) | [오버레이](contributor/wasm/d03a9dde3d5dc7ac/overlay.png) |

## 행정업무운영 편람

macOS arm64 Native Skia에서 편람 HWPX 383쪽을 확인했습니다. 보호 기준을 통과했고 최저 점수는 99.97%였습니다. [전체 TSV](handbook/silhouette.tsv)
