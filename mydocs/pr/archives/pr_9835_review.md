# PR #9835 검토 · fix(pdf): HFT 인쇄 윤곽에 원문 검색 정보 보존

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9835](https://github.com/edwardkim/rhwp/pull/9835) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `684e9189d06ebcf4ff1785816460e047876e8cd4`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `d78fbe752fadeafc470709aa3415d277e501e815` → `c45cc9d828b7c2e7ad5a55ee3d45f9c188adf5f1`
- `684e9189d06ebcf4ff1785816460e047876e8cd4` → `3fae2340043b3880040a65a71b559d5aa1f455d5`

## 원 PR의 주장과 검증 경계

PDF에서만 투명 Unicode 정보를 기록한다. 화면과 실제 인쇄 윤곽의 1회 그리기, 기존 페이지별 face 캐시, fill/stroke 중복 차단을 확인한다.

## 검증 결과

선택한 글꼴을 윤곽으로 인쇄한 실제 PDF에서 `가`가 한 번 추출되고 잉크 영역도 하나인 것을 확인했습니다. 원문 클러스터와 윤곽의 역할을 분리하는 코드와 기존 face 캐시의 충돌 처리를 대조했습니다. 공유 라이브러리와 직접 출력 회귀가 통과했고 Native·fresh WASM 보호 문서의 PNG가 모두 일치했습니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9835/searchable-contour.json)

![검색 가능한 윤곽 PDF 실제 출력](../assets/seo_rii_9834_9846_20261204/pr9835/raw-001.png)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 실제 Direct PDF에서 검색 텍스트가 한 번 추출되고 잉크가 보존된 결과와 대응 1쪽 이미지를 포함합니다. 증적 링크는 병합 SHA로 고정합니다.
