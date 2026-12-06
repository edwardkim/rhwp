# PR #9834 검토 · feat(pdf): Direct PDF에서 직선 복합선 화살촉 출력

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9834](https://github.com/edwardkim/rhwp/pull/9834) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `c967dd50d606000f9d4c8cb9283d444fabaf6961`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `c967dd50d606000f9d4c8cb9283d444fabaf6961` → `f762026d03a4a0bdb9eff887749e7e0935191fcd`

## 원 PR의 주장과 검증 경계

직선 이중선의 양 끝 좌표·화살촉을 보존한다. 점선 복합선·커넥터 복합선·그림자가 기존 진단을 반환하는지 확인한다.

## 검증 결과

공개 입력 `control-compound.hwpx` 1쪽을 한컴 2020 Hancom PDF 인쇄본과 96 DPI에서 비교했습니다. 고정 devel의 Direct PDF는 `unsupportedLineStyle`을 반환했습니다. 통합 후보는 양 끝 화살촉을 출력했고 Direct PDF에서 100.00%를 기록했습니다. Native와 fresh WASM도 기준과 후보가 각각 100.00%였으며 PNG가 동일했습니다. 직선 이중선의 끝점·화살촉과 점선·곡선 커넥터·그림자 거절 경계를 회귀에서 확인했습니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9834/comparison.json)

## 직접 시각 증적

제출된 원 PR 본문에서는 전쪽 TSV 수치를 제시하지 않았습니다. 검토에서 실제 입력과 독립 인쇄본을 고정해 대응 전쪽을 비교했습니다.

[전체 비교 TSV 목록](../assets/seo_rii_9834_9846_20261204/pr9834/table-index.json)

### Direct PDF 1쪽

![Direct PDF 1쪽 review](../assets/seo_rii_9834_9846_20261204/pr9834/direct-pdf/review-001.png)

![Direct PDF 1쪽 overlay](../assets/seo_rii_9834_9846_20261204/pr9834/direct-pdf/overlay-001.png)

### Native 1쪽

![Native 1쪽 review](../assets/seo_rii_9834_9846_20261204/pr9834/native/review-001.png)

![Native 1쪽 overlay](../assets/seo_rii_9834_9846_20261204/pr9834/native/overlay-001.png)

### fresh WASM 1쪽

![fresh WASM 1쪽 review](../assets/seo_rii_9834_9846_20261204/pr9834/wasm/review-001.png)

![fresh WASM 1쪽 overlay](../assets/seo_rii_9834_9846_20261204/pr9834/wasm/overlay-001.png)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 복합선 1쪽의 Direct PDF·Native·fresh WASM 100.00%와 양 끝 화살촉의 직접 판독 결과를 남깁니다. 각 경로에서 review와 overlay를 함께 표시합니다. 증적 링크는 병합 SHA로 고정합니다.
