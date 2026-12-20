# PR #9964 검토 — Studio 인쇄의 대각선 해치 농도

## 최종 판정

**승인.** 최종 통합 후보에서 원 PR의 변경과 관련 회귀를 확인했습니다.

## 접수 정보

- 통합 PR [#9984](https://github.com/edwardkim/rhwp/pull/9984) · [통합 검토](pr_9984_review.md)
- 원 PR [#9964](https://github.com/edwardkim/rhwp/pull/9964), seo-rii, 원 head `5281c5c5e62fb45ebc888ee82410c6c4d68d1ad5`
- 통합 기준 `2132bb25ff9336b481d871bef63be54b1f0be797`, 검토 후보 `a7e4efed824a0649f6bac0c2d3b7d5390bb2d2d1`, 지정 리뷰어 `jangster77`
- 원 PR 커밋 적용 `a0ed168233ffe7b4ea0edf58dea7d95c231d1edd` · `abb1e8d80a70b903067bdce2b011fdc8ba94d641`
- 참조 이슈 [#8701](https://github.com/edwardkim/rhwp/issues/8701)

## 변경과 검토 범위

CanvasKit Print에서 대각선 중심과 이웃 픽셀의 면적 가중치를 조정한다. HWP·HWPX 각 1쪽의 300 DPI 인쇄, Print 직교 무늬, Screen을 원 PR과 비교한다.

## 검증 입력과 결과

새 WASM의 Chrome CanvasKit에서 HWP·HWPX 1쪽씩 300 DPI Print를 검증했습니다. 고정 devel의 98.92%에서 후보의 98.99%로 개선됐고 Screen PNG가 유지됐습니다. 두 후보 Print PNG는 원 PR 증적과 바이트까지 같습니다. 제출값 99.76645%와 함께 같은 PDF를 현재 PDFium·Visual Sweep으로 재측정한 원 PR과 후보의 동일한 점수 98.99%를 기록했습니다. 기준 PDF는 데스크톱 Hwp 2024 13.0.0.4225의 Hancom PDF 1.3.0.550 Print입니다. [검증 증적](../assets/arcsolver_seo_rii_20261207/claims/case-summary.json)

[통합 검증과 보호문서 비교](../assets/arcsolver_seo_rii_20261207/README.md)

[HWP 전쪽 TSV](../assets/arcsolver_seo_rii_20261207/claims/hatches/hwp-canvaskit-silhouette.tsv) · [HWPX 전쪽 TSV](../assets/arcsolver_seo_rii_20261207/claims/hatches/hwpx-canvaskit-silhouette.tsv)

## 시각 증적

[HWP·HWPX 1쪽 review](../assets/arcsolver_seo_rii_20261207/claims/hatches/review-001.png) · [1쪽 overlay](../assets/arcsolver_seo_rii_20261207/claims/hatches/overlay-001.png)

## Merge 후 contributor PR comment 계획

지정 리뷰어가 검토한 원 head·실제 검증 결과·통합 병합 SHA가 들어간 Comment 리뷰를 제출합니다. 시각 증적은 해당 쪽 review와 overlay를 병합 SHA로 고정해 표시합니다.
