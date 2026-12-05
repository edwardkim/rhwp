# PR #9844 검토 · perf(studio): 텍스트 변형 선택 시 페이지 배경 함께 확인

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9844](https://github.com/edwardkim/rhwp/pull/9844) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `2f7d035ea907dde09145ab5a7a73ee5ab68b7030`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `2f7d035ea907dde09145ab5a7a73ee5ab68b7030` → `fe09ca11f8004fd1f2e8e0a14568664a34bfc198`

## 원 PR의 주장과 검증 경계

배경 검색 결과와 변형 선택을 함께 전달한다. 앞 그룹에 배경이 있어도 뒤쪽 그룹을 검사한다.

## 검증 결과

실제 Chrome CanvasKit의 세 표본으로 화면·인쇄를 두 번씩 재생해 12개 PNG의 해시 일치를 확인했습니다. renderer-contract는 중첩 clip·배경·형제 순서와 텍스트 변형 선택을 검사합니다. eq-01의 축소 재생 진단 `equation:invalidLayout`은 양쪽에서 같았습니다. 별도 탐색 노드 1,452→0은 원 PR의 측정치입니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9840-9844/canvaskit-independent12.json)

![실제 Chrome CanvasKit PNG](../assets/seo_rii_9834_9846_20261204/pr9840-9844/canvas/baseline-box-print-1.png)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 실제 Chrome CanvasKit 화면·인쇄 PNG 12개의 동일 여부와 검증한 변경 경계를 적습니다. 해당 PR의 같은 입력과 출력 경로의 PNG를 포함합니다. 증적 링크는 병합 SHA로 고정합니다.
