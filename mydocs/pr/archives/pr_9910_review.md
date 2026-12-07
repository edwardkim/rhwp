# PR #9910 통합 검토 — 표 조판과 HWP·HWPX 저장

## 판정

메인터너 보정 후 승인. 원 PR 다섯 건을 적용했고, 표 조판과 저장 기능의 로컬 검증 및 제출 코드 CI를 통과했다.

| 원 PR | 판정 | 확인한 기능 |
| --- | --- | --- |
| [#9849](pr_9849_review.md) | 메인터너 보정 후 승인 | 행 삭제 후 병합 칸 높이, 수식을 공유하는 저장 줄과 이월 그림의 원본 위치 |
| [#9888](pr_9888_review.md) | 승인 | 두 차례 HWPX 재저장과 재열기에서 도형 채우기 없음 보존 |
| [#9891](pr_9891_review.md) | 메인터너 보정 후 승인 | 표 조각·그림 행·각주·쪽 번호와 Windows Visual Sweep |
| [#9892](pr_9892_review.md) | 승인 | 본문 및 표 셀의 차트 설명과 특수 문자 보존 |
| [#9894](pr_9894_review.md) | 승인 | HWP5 OLE 테두리 쓰기와 미편집 레코드 보존 |

## 검증

기준 devel은 `b120fedb4f5ef4e2251215f3182517e12be47b63`이다. 저장·렌더러 검증은 `b62a153b735b2878210b9895aba8ba3483341a87`에서 완료했다. 이후 변경은 기준 PDF, 글꼴 공급 및 검증 기록에 반영했다.

- 최소 글꼴 환경의 전체 회귀 14,619건이 통과했고 45건이 제외됐다. Native Skia 라이브러리 4,035건과 CI 지정 Native Skia 통합 모듈 21개가 통과했다. Visual Sweep Python 계약 273건, 보호 글꼴 해시 6건, 기여자 공통 검사 8건도 통과했다. [로컬 검증 기록](../assets/pr9849_9888_9891_9892_20261205/local-validation.json)
- 기부·답례품 보고서 30쪽을 한컴 2020 Print로 비교했다. Native와 fresh WASM에서 편집·저장한 파일의 SHA-256이 같았고, 양쪽 최저는 18쪽 98.49%였다. [13쪽 review](../assets/pr9849_9888_9891_9892_20261205/donation-9095/native/review-013.png) · [13쪽 overlay](../assets/pr9849_9888_9891_9892_20261205/donation-9095/native/overlay-013.png)
- 심결제도 연구보고서 132쪽을 실제 나눔고딕으로 인쇄한 한컴 2024 Print에 비교했다. 원 PR보다 Native와 fresh WASM에서 각각 15쪽이 개선됐고 하락은 0쪽이었다. 두 경로 모두 최저는 53쪽 98.86%였다. [36쪽 review](../assets/pr9849_9888_9891_9892_20261205/9891/native/review_036.png) · [36쪽 overlay](../assets/pr9849_9888_9891_9892_20261205/9891/native/overlay_036.png)
- 보호 23종의 최종 기준으로 Native와 fresh WASM 각각 2,023쪽을 비교했다. 같은 기준 PDF의 devel과 후보, 정본과 후보 사이에서 하락은 0쪽이었다. [전쪽 비교표](../assets/pr9849_9888_9891_9892_20261205/protected-page-comparison.tsv)
- 중첩 표의 한컴 2020 Print에 맞춰 실제 휴먼명조 TTF를 공급했다. 17쪽은 Native 88.08%에서 99.69%, fresh WASM 88.26%에서 100.00%로 개선됐다. 17쪽 전체 최저는 8쪽 98.27%였다. PDF가 바뀌면서 8쪽의 이전 기준 98.35%를 새 비교 조건에서 재측정했다. [전쪽 측정 기록](../assets/issue2007/win10-ted-print-20261206/validation.json) · [새 PDF와 보호값 변경 이력](../assets/visual-protected-baseline/updates/nested-win10-ted-print-20261206.json)
- `win10-ted`에서 보호 문서 23종을 재출력 대상으로 확인했다. 새 PDF를 확보한 22종을 전쪽 비교했다. 공식 사양서 71쪽은 `b79d7af1d0e`에서 보관한 PDF와 같은 SHA-256을 유지했다. `sample10`은 새 PDF 1쪽에 연결 그림 3개가 빠져 기존 PDF를 유지했다. 같은 그림 세 개를 공급한 1쪽의 Native와 WASM은 기존 공식 PDF에서 모두 99.96%였다. [재인쇄 전종 비교](../assets/pr9849_9888_9891_9892_20261205/protected-win10-ted-reprint/reprint-review.tsv) · [재인쇄 근거](../assets/pr9849_9888_9891_9892_20261205/protected-win10-ted-reprint/reprint-review.json) · [sample10 재인쇄 1쪽 review](../assets/pr9849_9888_9891_9892_20261205/protected-win10-ted-reprint/sample10-reprint-review_001.png) · [sample10 재인쇄 1쪽 overlay](../assets/pr9849_9888_9891_9892_20261205/protected-win10-ted-reprint/sample10-reprint-overlay_001.png)

## 원격 CI

제출 코드 head `4acc5c2832410191ca7c2e3caf7c243352e0aa21`의 필수 검사를 모두 확인했다. 전체 검사 집계는 성공 34건, 건너뜀 5건이었다. 트레일링 커밋 검사와 최종 병합은 이 기록 반영 뒤 진행한다. [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/47534923925)

## 이슈

[#9095](https://github.com/edwardkim/rhwp/issues/9095), [#9887](https://github.com/edwardkim/rhwp/issues/9887), [#8688](https://github.com/edwardkim/rhwp/issues/8688), [#9889](https://github.com/edwardkim/rhwp/issues/9889), [#9893](https://github.com/edwardkim/rhwp/issues/9893)의 범위를 반영했다. 자리차지 그림이 들어간 행 전체의 이월 조건은 [#8627](https://github.com/edwardkim/rhwp/issues/8627)에서 추적한다.
