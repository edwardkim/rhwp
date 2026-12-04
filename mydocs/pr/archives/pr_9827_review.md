# PR #9827 검토 — CanvasKit 그림 캐시 장치 행렬 조회

## 최종 판정

**승인.** 같은 수식 원본과 글꼴로 실제 CanvasKit software에서 화면 장치 행렬 조회 125→17회, 인쇄 조회 145→37회를 확인했다. 각 프로필의 출력 PNG SHA-256은 일치했다. 통합 PR은 공통 검증과 최신 head CI를 마친 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9827](https://github.com/edwardkim/rhwp/pull/9827) · seo-rii |
| 원 head | `0cdf737a244cbe437981f241b080593d27beff34` |
| 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 통합 후보 | `7dc6d1bf70be5c1fe1de8ad514a675d6bafeeae4` |
| 체리픽 | `1e2f66870724` |
| 접수 상태 | Open · reviewer `jangster77` |

## 변경과 검토 범위

일반 그룹과 실제 그림 캐시 그룹의 행렬 조회 횟수를 구분하고 인쇄 시 역행렬·캐시 경계를 확인한다.

## 검증 입력과 증적

장치 행렬 조회 감소와 바이트 출력 유지 조건을 직접 확인한다.

## 검증 자료 링크

[통합 검증 요약](../assets/seo_rii_9599_9832_20261204/README.md) · [실제 CanvasKit 수식](../assets/seo_rii_9599_9832_20261204/pr9827/eq-01-actual-canvaskit.json) · [실제 브라우저 픽셀 비교](../assets/seo_rii_9599_9832_20261204/pr9827/studio-performance-pixel-comparison.json)

[공통 보호 문서 4,046쪽 결과](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)

## Merge 후 contributor PR comment 계획

통합 후보 검증 결과, 대상 페이지의 증적, 최종 병합 SHA와 CI 링크를 원 PR에 기록한다.
