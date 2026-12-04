# PR #9838 검토 · perf(skia): 타일이 영역 전체를 덮으면 배경 채우기 생략

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9838](https://github.com/edwardkim/rhwp/pull/9838) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `db58342dd7d8d877cb87ef7e1e7e65e201760767`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `db58342dd7d8d877cb87ef7e1e7e65e201760767` → `2aa1080655984747987a98535f377127ddb178df`

## 원 PR의 주장과 검증 경계

페이지 교집합이 출력 전체를 덮으면 덮어쓰는 타일만 사용한다. 부분·완전 바깥쪽의 clear 색과 캐시 on/off 픽셀을 확인한다.

## 검증 결과

Native Skia 영역 및 타일 회귀 40건에서 완전 포함·부분 노출·영역 밖 조건을 확인했습니다. 타일이 출력 영역을 완전히 덮을 때만 배경 채우기를 생략하는 경계를 코드와 실제 검사로 대조했습니다. 보호 문서의 Native 2,023쪽 PNG 해시가 기준과 모두 일치했습니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/protection/comparison-summary.json)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 본문에 기록한 해당 PR의 기능·회귀 실행 결과를 인용하고 개별 검토와 실행 영수증을 연결합니다. 증적 링크는 병합 SHA로 고정합니다.
