# PR #9841 검토 · perf(skia): 중립 그림 효과의 키 계산과 캐시 조회 생략

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9841](https://github.com/edwardkim/rhwp/pull/9841) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `4307f50ff57cb6a29b39a3403adef72912600276`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `4307f50ff57cb6a29b39a3403adef72912600276` → `e809feb243ab3457a0155af460245be90fb829fb`

## 원 PR의 주장과 검증 경계

중립 밝기/대비 및 성공한 이진화만 색 행렬 생략 대상이다. 회색조·패턴과 실제 색 보정을 유지한다.

## 검증 결과

한컴 2024 Hancom PDF 인쇄본과 그림 색조 대조군 5종 전쪽을 비교했습니다. Native·fresh WASM 모두 100.00%였고 기준·후보 PNG 10쌍이 일치했습니다. Direct PDF 및 Skia의 중립 색조, 흑백 준비 성공 여부, 원본 그림을 사용하는 분기를 회귀에서 확인했습니다. 원 PR의 64회 재생 및 조회 64→54회는 작성자의 Skia 실험 결과입니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9841/comparison.json)

## 직접 시각 증적

제출된 원 PR 본문에서는 전쪽 TSV 수치를 제시하지 않았습니다. 검토에서 실제 입력과 독립 인쇄본을 고정해 대응 전쪽을 비교했습니다.

[전체 비교 TSV 목록](../assets/seo_rii_9834_9846_20261204/pr9841/table-index.json)

### Native 색조 대조군 1쪽

![Native 색조 대조군 1쪽 review](../assets/seo_rii_9834_9846_20261204/pr9841/native-review-001.png)

![Native 색조 대조군 1쪽 overlay](../assets/seo_rii_9834_9846_20261204/pr9841/native-overlay-001.png)

### fresh WASM 색조 대조군 1쪽

![fresh WASM 색조 대조군 1쪽 review](../assets/seo_rii_9834_9846_20261204/pr9841/wasm-review-001.png)

![fresh WASM 색조 대조군 1쪽 overlay](../assets/seo_rii_9834_9846_20261204/pr9841/wasm-overlay-001.png)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 그림 색조 대조군 5종 전쪽 100.00%와 동일한 PNG 10쌍을 알립니다. 같은 입력의 Native·fresh WASM review와 overlay를 함께 표시합니다. 증적 링크는 병합 SHA로 고정합니다.
