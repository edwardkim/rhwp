# PR #9839 검토 · perf(skia): UTF-8 원문에서 텍스트 클러스터 빌려 쓰기

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9839](https://github.com/edwardkim/rhwp/pull/9839) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `1dc647344e99bb360ef63e4434d1afc0142ed39a`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `1dc647344e99bb360ef63e4434d1afc0142ed39a` → `856eb4963f36ef50920d1c8d23238dd9d9aa7d48`

## 원 PR의 주장과 검증 경계

바이트 slice 경계와 Unicode 스칼라 인덱스를 구분한다. 초성+중성+선택 종성, 미조합 자모, 기존 소유형 호출부를 확인한다.

## 검증 결과

기준과 후보의 실제 클러스터 함수에 UTF-8 바이트 폭과 조합형 자모 경계를 포함한 입력 475,255개를 넣었습니다. Unicode 스칼라 인덱스와 내용이 모두 같고 빌린 문자열이 원문 바이트 구간을 참조하는 것을 확인했습니다. 보호 문서의 Native 2,023쪽 PNG 해시가 기준과 모두 일치했습니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9839/cluster-comparison.json)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 본문에 기록한 해당 PR의 기능·회귀 실행 결과를 인용하고 개별 검토와 실행 영수증을 연결합니다. 증적 링크는 병합 SHA로 고정합니다.
