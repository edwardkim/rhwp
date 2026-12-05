# PR #9822 검토 — 원뿔형 채우기의 중심·각도 재현

## 최종 판정

**승인.** 공식 한컴 2020 Print 6쪽에서 Native, fresh WASM 및 실제 CanvasKit software의 중심과 각도별 색을 대조했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9822](https://github.com/edwardkim/rhwp/pull/9822) · seo-rii |
| 원 head | `a31ed306b5b358013a43d6c2e5a74e4752865908` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `815ec9da6c34`, `10abb6212ebd` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

원뿔형 채우기의 중심, 각도, 방향과 색 전환을 Native 및 브라우저 출력에서 대조한다.

## 검증 입력과 증적

검증 기준의 색 표본은 #9816과 동일하다.

## 원뿔형 Print 대조


공식 한컴 2020 Print 6쪽의 Native·fresh WASM 실루엣은 최저 99.98%다. Native 색 표본 72개의 최대 채널 차이는 14/255이며, 이 값은 원뿔이 모이는 중심부의 경계 합성에서 나왔다. 변경하지 않은 방사형 대조군은 100.00%다. Native 회귀에서 원뿔형 채우기의 물리 각도와 Direct PDF 사전 거부도 확인했다.

실제 CanvasKit software에서 6쪽의 실루엣 최저값은 99.98%다. 비교한 72점의 최대 채널 차이는 14/255이며, 두 반경의 66점에서는 2/255다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [Native TSV](../assets/seo_rii_9599_9832_20261204/pr9822/conical/native/silhouette.tsv) · [fresh WASM TSV](../assets/seo_rii_9599_9832_20261204/pr9822/conical/wasm/silhouette.tsv) · [CanvasKit 전체 TSV](../assets/seo_rii_9599_9832_20261204/pr9822/canvaskit/silhouette.tsv) · [CanvasKit review](../assets/seo_rii_9599_9832_20261204/pr9822/canvaskit/review_003.png) · [overlay](../assets/seo_rii_9599_9832_20261204/pr9822/canvaskit/overlay_003.png)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

같은 HWPX와 한컴 2020 Print로 원 PR의 제출 TSV와 공식 두 자리 표시값을 대조했다. Native·fresh WASM·실제 CanvasKit 각각 6쪽에서 하락 0쪽이다. [원 PR 제출 TSV](../assets/seo_rii_9599_9832_20261204/pr9822/original-pr.tsv) · [쪽별 대조](../assets/seo_rii_9599_9832_20261204/pr9822/source-comparison.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
