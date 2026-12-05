# PR #9840 검토 · perf(studio): 문자 매핑이 끝난 run의 대체 글꼴 탐색 생략

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9840](https://github.com/edwardkim/rhwp/pull/9840) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `fa9aaab5c168ec533f0982b1e8a784f232e77c93`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `d2cd156999bc71bcbe17a05ee4e749fbfd858692` → `bc8d234262685334a0476c03cb8850948a3fdfbb`
- `fa9aaab5c168ec533f0982b1e8a784f232e77c93` → `67a8dcfbf08f57388ca0a4e0cc0f45108aceb3ba`

## 원 PR의 주장과 검증 경계

기본·명시 공급의 우선순위를 유지한다. 매핑 완료와 미해결 두 분기에서 일반 후보 탐색 횟수를 비교한다.

## 검증 결과

실제 Chrome CanvasKit에서 lseg-05-tab, eq-01, 기준선 상자의 화면·인쇄를 두 번씩 재생했습니다. 글꼴 후보 조회가 488회에서 80회로 감소했고 출력 PNG 12개가 기준과 같았습니다. 축소 재생 도구의 eq-01은 양쪽에서 같은 `equation:invalidLayout` 진단을 반환했습니다. 이 비교는 동일 진단 및 출력 보존을 확인한 범위입니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9840-9844/canvaskit-independent12.json)

![실제 Chrome CanvasKit PNG](../assets/seo_rii_9834_9846_20261204/pr9840-9844/canvas/lseg-05-tab-screen-1.png)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 실제 Chrome CanvasKit 화면·인쇄 PNG 12개의 동일 여부와 검증한 변경 경계를 적습니다. 해당 PR의 같은 입력과 출력 경로의 PNG를 포함합니다. 증적 링크는 병합 SHA로 고정합니다.
