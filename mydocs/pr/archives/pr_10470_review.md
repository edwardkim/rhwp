# PR #10470 검토 — imgDim 없는 그림의 자르기 창

## 최종 판정

**승인.** 원 PR의 제품 코드와 회귀 검사를 추가 메인터너 보정 없이 반영했으며 필수 로컬 검증을 완료했습니다. 원격 CI 및 mergeability는 통합 PR의 최신 head에서 확인할 조건입니다.

- [원 PR #10470](https://github.com/edwardkim/rhwp/pull/10470) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `4c93326bb9ffc82f1925611884e3211feab8574c` · 통합 기준 `f06c703b0a8085b3ed5cd7ebf84b884f74160a7f` · 검증 코드 `7e4e5514cfa2d55f781b5d593f5096e9b5ceb552`

## 체리픽 적용

- `4f74c81792d2a2873d6cfeb504dd733eaec70bee` → `48d46c09a2ea4337d52d43fa8ef1e436e08bbf55`
- `4c93326bb9ffc82f1925611884e3211feab8574c` → `9317dcb2ce3d3959b3fc5da3d45e243e282758d5`

## 조판 원칙 준수 및 독립 Print 검증

원 저장값의 자르기 창과 디코딩 그림 크기를 함께 확인하여 한 축의 0 시작 끝점이 전체 범위라는 폴백 가정이 성립하지 않을 경우 표준 75 HU/px 경로를 사용합니다. `compute_image_crop_src`의 공통 계산을 SVG·Canvas·Skia·인쇄 경로에서 소비하므로 동일한 저장 좌표와 그림 범위가 유지됩니다. 기존 명시적 imgDim과 유효한 폴백을 보존합니다.

독립한 한컴 2020 11.0.0.9172 Hancom PDF Print, 96 DPI, compat 2022에서 발췌본 3쪽과 표지장 1쪽을 각각 전쪽 출력했습니다. 원본 문서의 17쪽 자르기 결함을 확인할 수 있는 발췌본입니다. 원 PR은 별도로 공개 문서 10,000건의 SVG A/B, 원본 16쪽의 기존 차이와 대형 파일 2건의 미측정을 보고했습니다. 이번 독립 검토의 전쪽 범위는 제출된 두 직접 재현 fixture입니다. Mac의 시스템 Arial Black을 공급하여 원 PR에서 글꼴 차이로 96%였던 1쪽을 Native 99.85%·WASM 99.83%로 확인했습니다. 2쪽 쪽 번호는 독립 Print에서도 용지 밖 바탕쪽 번호가 표시되지 않음과 일치합니다. 신규 fixture의 overflow 원장 1행 외 기존 한도를 변경하지 않았습니다.

| 문서 | Native 최저 | WASM 최저 | devel 대비 하락 |
|---|---:|---:|---:|
| unmunsan (3쪽) | 99.85% | 99.83% | 0 |
| service-badge (1쪽) | 99.98% | 99.98% | 0 |

- unmunsan native [기준 TSV](../assets/integration_20261217_10470_10472/10470/native/unmunsan/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10470/native/unmunsan/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10470/native/unmunsan/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10470/native/unmunsan/comparison.json).
  - 1쪽 [review](../assets/integration_20261217_10470_10472/10470/native/unmunsan/review_001.png) · [overlay](../assets/integration_20261217_10470_10472/10470/native/unmunsan/overlay_001.png).
  - 2쪽 [review](../assets/integration_20261217_10470_10472/10470/native/unmunsan/review_002.png) · [overlay](../assets/integration_20261217_10470_10472/10470/native/unmunsan/overlay_002.png).
  - 3쪽 [review](../assets/integration_20261217_10470_10472/10470/native/unmunsan/review_003.png) · [overlay](../assets/integration_20261217_10470_10472/10470/native/unmunsan/overlay_003.png).
- unmunsan wasm [기준 TSV](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/comparison.json).
  - 1쪽 [review](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/review_001.png) · [overlay](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/overlay_001.png).
  - 2쪽 [review](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/review_002.png) · [overlay](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/overlay_002.png).
  - 3쪽 [review](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/review_003.png) · [overlay](../assets/integration_20261217_10470_10472/10470/wasm/unmunsan/overlay_003.png).
- service-badge native [기준 TSV](../assets/integration_20261217_10470_10472/10470/native/service-badge/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10470/native/service-badge/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10470/native/service-badge/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10470/native/service-badge/comparison.json).
  - 1쪽 [review](../assets/integration_20261217_10470_10472/10470/native/service-badge/review_001.png) · [overlay](../assets/integration_20261217_10470_10472/10470/native/service-badge/overlay_001.png).
- service-badge wasm [기준 TSV](../assets/integration_20261217_10470_10472/10470/wasm/service-badge/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10470/wasm/service-badge/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10470/wasm/service-badge/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10470/wasm/service-badge/comparison.json).
  - 1쪽 [review](../assets/integration_20261217_10470_10472/10470/wasm/service-badge/review_001.png) · [overlay](../assets/integration_20261217_10470_10472/10470/wasm/service-badge/overlay_001.png).

## 공통 검증

[전체 보호 및 회귀 결과](../assets/integration_20261217_10470_10472/README.md).

## Merge 후 contributor PR comment 계획

병합 확인 후 [#10470](https://github.com/edwardkim/rhwp/pull/10470)과 [#10287](https://github.com/edwardkim/rhwp/issues/10287)에 한국어 존댓말로 기여에 감사하고, 공통 자르기 계산 보존 및 다음 실측 결과를 알립니다.

- 운문산 3쪽 93.18% → Native 99.95%, WASM 99.95% 및 표지장 1쪽 Native 92.64% → 99.98%, WASM 92.65% → 99.98%. 후보 Native·fresh WASM의 모든 4쪽에 98% 미만이 없습니다.
- 운문산 1쪽은 Mac의 Arial Black 공급으로 Native 99.85%, WASM 99.83%를 달성했습니다. 원 PR 이후 추가 제품 코드 보정은 없습니다.
- 병합 SHA에서 검증할 그림은 위의 운문산 1·3쪽 및 표지장 1쪽의 Native/fresh WASM raw·review·overlay입니다. 위 전체 TSV 및 review 문서 링크를 함께 게시합니다.
- 최신 CI, 전체 nextest, 보호 전쪽 결과는 검증 완료 기록을 인용하고, 원 PR reviewer 요청 정리 및 종료와 #10287 해결 코멘트·종료를 확인합니다.
