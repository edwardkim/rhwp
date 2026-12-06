# PR #9842 검토 · perf(skia): 정적 그림 캐시 대상 그룹에서만 CTM 조회

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9842](https://github.com/edwardkim/rhwp/pull/9842) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `79afa5756d20584c675e6c785ffa01028903cab1`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `79afa5756d20584c675e6c785ffa01028903cab1` → `35ec8f1162ab77c2912204d3f669f375acfd2084`

## 원 PR의 주장과 검증 경계

정적 그룹의 CTM과 캐시 키, 기록·재생에서 사용하는 행렬이 같다. 쪽 머리말·PDF·캐시 미설정 경로를 확인한다.

## 검증 결과

정적 그림 캐시가 있는 경우에만 CTM을 조회하는 경계를 확인했습니다. Native Skia 글리프 재생 26건과 영역·캐시 검사 40건을 통과했습니다. 보호 문서의 Native와 fresh WASM 4,046쪽 PNG가 모두 일치했습니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/protection/comparison-summary.json)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 본문에 기록한 해당 PR의 기능·회귀 실행 결과를 인용하고 개별 검토와 실행 영수증을 연결합니다. 증적 링크는 병합 SHA로 고정합니다.
