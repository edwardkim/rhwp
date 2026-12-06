# PR #9845 검토 · perf(skia): 인쇄용 준비 이미지의 디코드 결과 재사용

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9845](https://github.com/edwardkim/rhwp/pull/9845) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `5578748b41313cf783097dad90ed14d25aeb80c7`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `5578748b41313cf783097dad90ed14d25aeb80c7` → `905213b71fa89378ccf7b011db3839fe9816201f`

## 원 PR의 주장과 검증 경계

같은 Arc의 decode 결과만 재사용한다. 다른 할당이나 비활성 캐시에서도 같은 이미지·픽셀을 유지한다.

## 검증 결과

실제 Skia 디코더의 RGBA 64바이트와 캐시를 사용한 결과가 일치했습니다. 같은 Arc를 재사용할 때 같은 SkImage ID를 사용하고 다른 할당, 비활성화, 퇴출 및 초기화에서는 새 ID를 받았습니다. 잘못된 PNG의 거절과 Native Skia 보호 문서 출력이 유지됐습니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9843-9845/cache-contract.json)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 본문에 기록한 해당 PR의 기능·회귀 실행 결과를 인용하고 개별 검토와 실행 영수증을 연결합니다. 증적 링크는 병합 SHA로 고정합니다.
