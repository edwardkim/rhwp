# PR #10546 검토 — 높은 개체 줄 뒤 TAC 쪽 되감김 복원

[원 PR #10546](https://github.com/edwardkim/rhwp/pull/10546), 요청 head `3700291251770112a9f6bc58c85e1f94ec22ec05`, 통합 base `4834687802133464f826036681cbf48dc55bcab1`. 기존 원 PR의 세 커밋을 충돌 없이 적용했다.

## 주장 검증

원본 `samples/issue10537/food_drug_crisis_training_rfp.hwp`와 데스크톱 한컴 2020 Hancom PDF 인쇄본 `pdf/issue10537/food_drug_crisis_training_rfp-2020.pdf`의 전체 12쪽을 Native Skia와 실제 fresh WASM에서 확인했다. 96dpi 및 2022 호환 조판을 사용했다. 글꼴 공급은 Mac의 Native 관측 프로그램을 face-index 포함 SHA-256으로 확인하고 WASM의 중복 대형 프로그램을 줄여 정확한 선택을 재현했다.

이 Mac의 Native 기준판 3쪽은 5.72%, 후보 100.00%였다. 최종 통합 조판 코드의 Native 전쪽 최저 98.13%, fresh WASM 전쪽 최저 98.16%로 12쪽 모두 98% 이상이다. 원 PR의 발표값은 각각 98.16%, 98.36%이다. 원 PR head를 Mac에서 새로 빌드하고 같은 원본·PDF·글꼴 공급·96dpi·compat·Visual Sweep으로 최종 후보와 전쪽 대조했다. Native 98.13%→98.13%, fresh WASM 98.16%→98.16%이며 양쪽 전쪽 24개 PNG가 바이트 단위로 동일했다. 발표 환경과 이 Mac의 원 PR head 사이의 수치 차이를 확인했고 통합 코드의 하락은 0쪽이다.

정상 대조 원본 #6797의 6쪽은 원 PR 발표 기준에서 이미 94.36%였다. 이번 Mac의 devel 및 통합 후보 Native 모두 94.34%이며 전쪽 동일했다. WASM에서도 같은 공급으로 기준 및 후보를 확인했다. 정확한 원 PR head와 최종 후보는 정상 대조 원본 Native/WASM 전체 22개 PNG도 바이트 단위로 동일했다. [원 발표 전쪽 TSV 비교, 동일 Mac 원 head·후보 전쪽 TSV](../assets/issues-oldest-batch08-20261220/10546-same-mac/comparison.json).

[Native 전쪽 TSV](../assets/issues-oldest-batch08-20261220/final-claims/10546/native/food-drug/silhouette.tsv) · [WASM 전쪽 TSV](../assets/issues-oldest-batch08-20261220/final-claims/10546/wasm/food-drug/silhouette.tsv).

![2쪽 Native review](../assets/issues-oldest-batch08-20261220/final-claims/10546/native/food-drug/review/review_002.png)
![2쪽 Native overlay](../assets/issues-oldest-batch08-20261220/final-claims/10546/native/food-drug/overlay/overlay_002.png)
![3쪽 Native review](../assets/issues-oldest-batch08-20261220/final-claims/10546/native/food-drug/review/review_003.png)
![3쪽 Native overlay](../assets/issues-oldest-batch08-20261220/final-claims/10546/native/food-drug/overlay/overlay_003.png)
![9쪽 WASM review](../assets/issues-oldest-batch08-20261220/final-claims/10546/wasm/food-drug/review/review_009.png)
![9쪽 WASM overlay](../assets/issues-oldest-batch08-20261220/final-claims/10546/wasm/food-drug/overlay/overlay_009.png)

**개별 판정 — 승인.** 원 PR이 개선한 12쪽 전체 및 정상 대조 문서에서 동일 조건 하락 0쪽이며 원 PR의 주장에 대한 메인터너 제품 보정은 필요하지 않았다.
