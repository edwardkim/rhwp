# PR #10467 검토 — 저장된 표 앞 간격 및 GIF 인쇄 처리

## 최종 판정

**승인**

- [원 PR #10467](https://github.com/edwardkim/rhwp/pull/10467) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `e3e6c8d688633115680965e4eb91f6a9e6977248` · 통합 기준 `33a27b227f7ef09c0f1fc8d4f860d5320bef4718` · 검증 코드 `a6dd19aed8`
- 관련 #8483의 536·613 보고서에 한정하여 반영. 나머지 보고서는 기존 이슈에서 추적.

## 체리픽 적용

- `f8c473a293931cebd3317c1f396710a59924bc1d` → `60e4abc53a153c31c815a35fb56e8b5d64698657`
- `7a9063c0203c81f18999846f712691cc62a216f8` → `58993cb873f46596f549a6e21aa6606758455da0`
- `ce8a79ac681207981f4292e3031fde6f789e5f82` → `f9c2c8fb07598fa5bc0815ad405dc1486907f3d2`
- `e3e6c8d688633115680965e4eb91f6a9e6977248` → `aaa3f4f6d1b3b6f1563c03389b9625e87b7548e1`

## 변경 및 검증

536번 3~4쪽의 저장 빈 줄 전진 2,520 HWPUNIT 보존, 136쪽 표의 후속 줄 전진과 캡션·간격 계산 일치, 613번 31쪽 불투명 GIF의 공통 인쇄 창 재표본화 및 색인 그림 RGB555 디더링 중복 방지를 확인했습니다. 투명·회전 그림 기존 계약 및 536번 36쪽 원본 단위의 넘침 원장(공통 2px 기준 유지)도 검토했습니다. 원 PR의 회귀 검사가 통합 전체 검사에서 통과했습니다.

대조 자료는 `samples/issue8483/research-536.hwp`, `samples/issue8483/research-613.hwp`와 데스크톱 한컴 2024 Hancom PDF Print(`pdf/issue8483/research-{536,613}-2024.pdf`, Creator 13.0.0.4225, Producer Hancom PDF 1.3.0.550)입니다. 96 DPI, 2024 호환, raw 2px 실루엣의 소수 둘째 자리 표시값으로 전쪽을 비교했습니다.

| 문서 | 경로 | 쪽수 | 원 PR 제출 최저 | Mac 통합 최저 | 동일 조건 원 head / 통합 최저 |
|---|---|---:|---:|---:|---:|
| 536 | Native | 173 | 98.45% | 98.44% | 98.45% / 98.45% |
| 536 | fresh WASM | 173 | 98.47% | 98.45% | 98.45% / 98.45% |
| 613 | Native | 69 | 98.21% | 98.21% | 98.21% / 98.21% |
| 613 | fresh WASM | 69 | 98.24% | 98.24% | 98.24% / 98.24% |

Mac에서 devel 대비 Native·fresh WASM 총 484쪽 중 하락 0, 98% 미만 0. 제출 TSV 대비 일부 낮은 값(Native 36쪽, WASM 65쪽)을 확인하여 원 head까지 새로 빌드하고 동일 조건으로 비교했습니다. Native는 동일 Ubuntu 환경의 동일 입력·폰트, WASM은 두 최적화 release package의 동일 Mac Chromium·폰트 공급 조건으로 출력했습니다. **원 head와 통합 후보의 Native 242쪽, WASM 242쪽 모두 페이지 PNG의 픽셀이 동일하며 하락 0쪽입니다.** 제출 환경 차이는 동일 환경 원 head 재실행으로 검증했습니다.
[Native 동일 조건 전쪽](../assets/integration_20261217_10459_10467/10467/source-identity/native-comparison.json) · [WASM 동일 조건 전쪽](../assets/integration_20261217_10459_10467/10467/source-identity/wasm-comparison.json) · [빌드·공급 영수증](../assets/integration_20261217_10459_10467/10467/source-identity/receipt.json).

| 문서·쪽 | Native devel → 통합 | WASM devel → 통합 |
|---|---:|---:|
| 536 · 4 | 22.94 → 100.00% | 23.00 → 100.00% |
| 536 · 136 | 80.27 → 99.97% | 80.25 → 99.97% |
| 613 · 31 | 92.99 → 99.33% | 92.98 → 99.33% |

- native 536 [기준 TSV](../assets/integration_20261217_10459_10467/10467/native/536/base.tsv) · [원 제출 TSV](../assets/integration_20261217_10459_10467/10467/native/536/original.tsv) · [후보 전쪽 TSV](../assets/integration_20261217_10459_10467/10467/native/536/silhouette.tsv) · [비교](../assets/integration_20261217_10459_10467/10467/native/536/comparison.json).
  - 3쪽 [review](../assets/integration_20261217_10459_10467/10467/native/536/review_003.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/536/overlay_003.png).
  - 4쪽 [review](../assets/integration_20261217_10459_10467/10467/native/536/review_004.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/536/overlay_004.png).
  - 36쪽 [review](../assets/integration_20261217_10459_10467/10467/native/536/review_036.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/536/overlay_036.png).
  - 85쪽 [review](../assets/integration_20261217_10459_10467/10467/native/536/review_085.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/536/overlay_085.png).
  - 136쪽 [review](../assets/integration_20261217_10459_10467/10467/native/536/review_136.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/536/overlay_136.png).
  - 166쪽 [review](../assets/integration_20261217_10459_10467/10467/native/536/review_166.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/536/overlay_166.png).
- native 613 [기준 TSV](../assets/integration_20261217_10459_10467/10467/native/613/base.tsv) · [원 제출 TSV](../assets/integration_20261217_10459_10467/10467/native/613/original.tsv) · [후보 전쪽 TSV](../assets/integration_20261217_10459_10467/10467/native/613/silhouette.tsv) · [비교](../assets/integration_20261217_10459_10467/10467/native/613/comparison.json).
  - 1쪽 [review](../assets/integration_20261217_10459_10467/10467/native/613/review_001.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/613/overlay_001.png).
  - 29쪽 [review](../assets/integration_20261217_10459_10467/10467/native/613/review_029.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/613/overlay_029.png).
  - 31쪽 [review](../assets/integration_20261217_10459_10467/10467/native/613/review_031.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/613/overlay_031.png).
  - 55쪽 [review](../assets/integration_20261217_10459_10467/10467/native/613/review_055.png) · [overlay](../assets/integration_20261217_10459_10467/10467/native/613/overlay_055.png).
- wasm 536 [기준 TSV](../assets/integration_20261217_10459_10467/10467/wasm/536/base.tsv) · [원 제출 TSV](../assets/integration_20261217_10459_10467/10467/wasm/536/original.tsv) · [후보 전쪽 TSV](../assets/integration_20261217_10459_10467/10467/wasm/536/silhouette.tsv) · [비교](../assets/integration_20261217_10459_10467/10467/wasm/536/comparison.json).
  - 3쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/536/review_003.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/536/overlay_003.png).
  - 4쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/536/review_004.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/536/overlay_004.png).
  - 36쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/536/review_036.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/536/overlay_036.png).
  - 85쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/536/review_085.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/536/overlay_085.png).
  - 136쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/536/review_136.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/536/overlay_136.png).
  - 166쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/536/review_166.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/536/overlay_166.png).
- wasm 613 [기준 TSV](../assets/integration_20261217_10459_10467/10467/wasm/613/base.tsv) · [원 제출 TSV](../assets/integration_20261217_10459_10467/10467/wasm/613/original.tsv) · [후보 전쪽 TSV](../assets/integration_20261217_10459_10467/10467/wasm/613/silhouette.tsv) · [비교](../assets/integration_20261217_10459_10467/10467/wasm/613/comparison.json).
  - 1쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/613/review_001.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/613/overlay_001.png).
  - 29쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/613/review_029.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/613/overlay_029.png).
  - 31쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/613/review_031.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/613/overlay_031.png).
  - 55쪽 [review](../assets/integration_20261217_10459_10467/10467/wasm/613/review_055.png) · [overlay](../assets/integration_20261217_10459_10467/10467/wasm/613/overlay_055.png).

전쪽 보호 문서 및 공통 회귀 검증은 [통합 결과](../assets/integration_20261217_10459_10467/README.md)에 연결합니다. #8483 중 이번에 실제 보정한 두 보고서의 결과를 게시하며 다른 보고서의 추적 범위를 유지합니다.

## Merge 후 contributor PR comment 계획

검토 및 통합 병합을 완료했습니다. 감사합니다.

**승인**입니다. 원 head `e3e6c8d688633115680965e4eb91f6a9e6977248`의 536번 3–4쪽 저장 빈 줄, 136쪽 캡션·표 다음 줄과 613번 31쪽 잘린 GIF 인쇄 보정을 통합 PR에 반영했습니다.

536·613 보고서 Native 242쪽 및 fresh WASM 242쪽 모두 98% 이상입니다. 비교 기준은 데스크톱 한컴 2024 Hancom PDF Print입니다. 제출 TSV 대비 낮은 일부 Mac 값도 확인하여 원 head를 새로 빌드하고 같은 조건으로 직접 비교했습니다. **Native 242쪽, WASM 242쪽 모두 원 head와 통합 후보의 PNG 픽셀이 동일하고 하락 0쪽입니다.** 613번 WASM 31쪽의 제출값 99.78%와 이번 Mac 99.33%도 동일 환경 원 head가 99.33%인 것을 확인했습니다. 536번 4쪽 100.00%, 136쪽 99.97%, 613번 31쪽 99.33%입니다. 536번 36쪽 넘침 원장의 독립 인쇄 근거와 2px 공통 기준도 확인했습니다.

최종 통합 head의 Build & Test, CodeQL, Render Diff 등 필수 CI 통과 및 병합을 확인했습니다. 최소 글꼴 전체 회귀 15,440건, 보호 5,264행에서 하락·누락 0건입니다.

[개별 검토 문서](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/archives/pr_10467_review.md) · [공통 검증](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/README.md) · [통합 PR #10468](https://github.com/edwardkim/rhwp/pull/10468) · [원 head Native 전쪽 대조](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/source-identity/native-comparison.json) · [원 head WASM 전쪽 대조](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/source-identity/wasm-comparison.json) · [Visual Sweep 가이드](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment).

#8483 중 이번 두 보고서의 범위를 반영했습니다. 나머지 보고서는 기존 이슈에서 추적합니다.

[536 native 전쪽 TSV](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/silhouette.tsv)

### 536번 3쪽 · native 100.00%

![536 3쪽 native review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/review_003.png)
![536 3쪽 native overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/overlay_003.png)

### 536번 4쪽 · native 100.00%

![536 4쪽 native review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/review_004.png)
![536 4쪽 native overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/overlay_004.png)

### 536번 36쪽 · native 99.99%

![536 36쪽 native review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/review_036.png)
![536 36쪽 native overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/overlay_036.png)

### 536번 136쪽 · native 99.97%

![536 136쪽 native review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/review_136.png)
![536 136쪽 native overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/536/overlay_136.png)

[536 wasm 전쪽 TSV](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/silhouette.tsv)

### 536번 3쪽 · wasm 100.00%

![536 3쪽 wasm review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/review_003.png)
![536 3쪽 wasm overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/overlay_003.png)

### 536번 4쪽 · wasm 100.00%

![536 4쪽 wasm review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/review_004.png)
![536 4쪽 wasm overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/overlay_004.png)

### 536번 36쪽 · wasm 99.98%

![536 36쪽 wasm review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/review_036.png)
![536 36쪽 wasm overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/overlay_036.png)

### 536번 136쪽 · wasm 99.97%

![536 136쪽 wasm review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/review_136.png)
![536 136쪽 wasm overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/536/overlay_136.png)

[613 native 전쪽 TSV](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/613/silhouette.tsv)

### 613번 1쪽 · native 100.00%

![613 1쪽 native review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/613/review_001.png)
![613 1쪽 native overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/613/overlay_001.png)

### 613번 31쪽 · native 99.33%

![613 31쪽 native review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/613/review_031.png)
![613 31쪽 native overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/native/613/overlay_031.png)

[613 wasm 전쪽 TSV](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/613/silhouette.tsv)

### 613번 1쪽 · wasm 100.00%

![613 1쪽 wasm review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/613/review_001.png)
![613 1쪽 wasm overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/613/overlay_001.png)

### 613번 31쪽 · wasm 99.33%

![613 31쪽 wasm review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/613/review_031.png)
![613 31쪽 wasm overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10467/wasm/613/overlay_031.png)
