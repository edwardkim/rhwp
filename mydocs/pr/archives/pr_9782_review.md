# PR #9782 검토 — 반지름이 0인 호와 닫은 subpath 다음 호의 위치 복원

## 최종 판정

**승인.** 퇴화한 호의 선분과 닫은 경로 다음 호의 시작점을 확인했다. 기울인 도형 Native 13조건에서 원 PR과 통합 후보의 출력 픽셀이 같았다. [원 head 대조](../assets/seo-rii-20261204/claims/9782/shape-original-head-native.tsv)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9782)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9782 · `seo-rii` · `devel` |
| 접수 당시 | 변경 3파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `f2c24307aec3fed31caffc64dbd1544814130e9a` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `f2c24307aec3fed31caffc64dbd1544814130e9a` | `9161602086e16bdaa2043041f187562b8ccda0f0` |

## 검토 범위

일반 Skia Path의 퇴화한 호가 선분으로 나타나는지, 경로를 닫은 뒤 마지막 MoveTo에서 호가 이어지는지 확인한다. 제출 본문이 인용한 기울인 도형의 기존 인쇄 기준도 같은 쪽끼리 대조한다.

## 검증 결과

실제 1쪽 HWPX의 Native Print에서 붉은 선은 0→192픽셀이 됐고, 파란 호는 799픽셀이 그대로다. 좌표 (144, 96)은 흰색에서 빨간색으로 바뀌었다. 픽셀 차이는 x 96~191, y 94~97에 한정된다. 한컴 자동화는 합성 HWPX 파일 열기를 거절했다. [측정 JSON](../assets/seo-rii-20261204/claims/native-claim-comparison.json)

[기준 raw](../assets/seo-rii-20261204/claims/9782/base/collapsed-arc.png) · [후보 raw](../assets/seo-rii-20261204/claims/9782/candidate/collapsed-arc.png)

## 기울인 도형의 기존 인쇄 대조

같은 Mac에서 저장 방식·너비 변경·복원 13조건을 96 DPI로 대조했다. 입력과 한컴 2024 Hancom PDF 인쇄본을 고정한 Native·fresh WASM 26쪽 모두에서 현재 devel과 후보 간 픽셀 차이는 0이다. 후보의 두 출력은 모두 99.94%다. 원 PR에서 인용한 기존 기록은 Native 99.97%, fresh WASM 99.77%다. 원 PR의 정확한 head를 같은 Mac에서 빌드해 입력·인쇄본·글꼴·96 DPI를 고정하고 Native 13조건을 반복했다. 원 head와 후보는 모두 99.94%였고 비교 픽셀 차이는 0개였다. 게시값 99.97%와의 0.03%p 차이는 원 head에서도 재현됐다. [원 head와 후보 Native 전쪽 비교](../assets/seo-rii-20261204/claims/9782/shape-original-head-native.tsv) · [빌드 신원](../assets/seo-rii-20261204/claims/9782/shape-original-head-validation.json) [Mac 26쪽 비교](../assets/seo-rii-20261204/claims/9782/shape-pages-macos.tsv)

| 출력 | raw·Print | review | overlay |
| --- | --- | --- | --- |
| Native | [RHWP](../assets/seo-rii-20261204/claims/9782/shape/native/raw-001.png) · [한컴](../assets/seo-rii-20261204/claims/9782/shape/native/pdf-001.png) | ![Native 1쪽 review](../assets/seo-rii-20261204/claims/9782/shape/native/review-001.png) | ![Native 1쪽 overlay](../assets/seo-rii-20261204/claims/9782/shape/native/overlay-001.png) |
| fresh WASM | [RHWP](../assets/seo-rii-20261204/claims/9782/shape/wasm/raw-001.png) · [한컴](../assets/seo-rii-20261204/claims/9782/shape/wasm/pdf-001.png) | ![WASM 1쪽 review](../assets/seo-rii-20261204/claims/9782/shape/wasm/review-001.png) | ![WASM 1쪽 overlay](../assets/seo-rii-20261204/claims/9782/shape/wasm/overlay-001.png) |

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 퇴화 호 재현 HWPX에서 붉은 줄 복원과 파란 호 불변을, 공개 Native 경로에서 닫힌 path 시작점 복원을 설명한다. 한컴 2024 인쇄본 대조가 있는 기울인 원본 1쪽의 Native·WASM review·overlay와 원 PR head 대조표를 연결한다.

[Visual Sweep의 GitHub merge comment 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 기울인 도형 원본 1쪽과 저장·편집 대조 13조건은 Native·fresh WASM 모두 99.94%다. Native 원 PR head와 후보의 픽셀 차이는 13쪽 모두 0개다. 이 비교는 실루엣 전용 실행이다.

대표 이미지 경로는 다음과 같다.

- `mydocs/pr/assets/seo-rii-20261204/claims/9782/shape/native/{raw,pdf,review,overlay}-001.png`
- `mydocs/pr/assets/seo-rii-20261204/claims/9782/shape/wasm/{raw,pdf,review,overlay}-001.png`

병합 SHA가 확정되면 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/<asset-path>`로 고정한다. `--body-file`로 게시한 뒤 API로 본문과 이미지 경로를 확인한다.
