# PR #10443 검토 — 10607 평가표 점수 그림·주석과 연속 표 간격

## 최종 판정

**승인**

- 원 PR head `2c8343b2e4e6cd06a77cff0ad3a35dd250779b1d` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10443](https://github.com/edwardkim/rhwp/pull/10443) · 작성자 `planet6897` · reviewer `jangster77`
- 관련 이슈 외부 문서 이슈 #1095 중 10607, 참조 유지

## 체리픽 적용

- `f16c9de3fb01b86b2c85f1f091115f6a96eabaac` → `e0ccad09105661a9b660d3d0d33d7f1ec55a750e`
- `0dcfb51a71e8d183a5432ee0b2e9c8f34a7f5c11` → `8443ff66fe991e43bf3c625d60f457c17f677f47`
- `de66ff4059d4df3ceb33b1ee1e7670a19fe90a08` → `9cc2af360cc307546d29b18940f1882de227be08`
- `5196a2e33cdafbba7769887982e71aa64f79dc2f` → `8731643f46913815e14342728e65fb2bb047e7b5`
- `2c8343b2e4e6cd06a77cff0ad3a35dd250779b1d` → `0abed93d5b2697ac9580030160c81cd37e9da71b`

## 변경 범위와 검토

저장 줄의 확정된 흐름 기준점을 그림·후속 문단과 공유하고 가점 표가 이전 표의 실제 점유 끝을 한 번만 소비하도록 합니다.

`docs_1095_table_host_origins` 3건. 32쪽의 점수 그림 5묶음·주석 순서, 37쪽 연속 표 간격 확인.

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## 전쪽 비교와 대표 증적

| 문서 | 출력 | 페이지 | 기준 최저 | 원 PR 최저 | 통합 최저 | 원 PR 대비 낮은 행 |
|---|---|---:|---:|---:|---:|---:|
| 10607 | native | 40 | 75.81% | 98.74% | 98.28% | 21 |
| 10607 | wasm | 40 | 75.81% | 98.75% | 98.71% | 23 |

원 PR·후보의 같은 조건 재실측 및 하락 분석은 [source 비교 기록](../assets/integration_20261217_10442_10453/source-identity.json)에 연결합니다. 공식 기준 PDF는 제출 자료의 `pdfinfo`에서 확인한 데스크톱 한컴 2020 또는 2024의 Hancom PDF Print입니다.

- 10607 native 전쪽 [기준](../assets/integration_20261217_10442_10453/10443/native/10607/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10443/native/10607/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10443/native/10607/silhouette.tsv)
  - 18쪽 98.28% [raw PNG](../assets/integration_20261217_10442_10453/10443/native/10607/raw/rhwp_018.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10443/native/10607/raw/pdf_018.png) · [review](../assets/integration_20261217_10442_10453/10443/native/10607/review_018.png) · [overlay](../assets/integration_20261217_10442_10453/10443/native/10607/overlay_018.png)
  - 32쪽 99.66% [raw PNG](../assets/integration_20261217_10442_10453/10443/native/10607/raw/rhwp_032.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10443/native/10607/raw/pdf_032.png) · [review](../assets/integration_20261217_10442_10453/10443/native/10607/review_032.png) · [overlay](../assets/integration_20261217_10442_10453/10443/native/10607/overlay_032.png)
  - 37쪽 99.84% [raw PNG](../assets/integration_20261217_10442_10453/10443/native/10607/raw/rhwp_037.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10443/native/10607/raw/pdf_037.png) · [review](../assets/integration_20261217_10442_10453/10443/native/10607/review_037.png) · [overlay](../assets/integration_20261217_10442_10453/10443/native/10607/overlay_037.png)

- 10607 wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10443/wasm/10607/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10443/wasm/10607/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10443/wasm/10607/silhouette.tsv)
  - 18쪽 99.80% [raw PNG](../assets/integration_20261217_10442_10453/10443/wasm/10607/raw/rhwp_018.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10443/wasm/10607/raw/pdf_018.png) · [review](../assets/integration_20261217_10442_10453/10443/wasm/10607/review_018.png) · [overlay](../assets/integration_20261217_10442_10453/10443/wasm/10607/overlay_018.png)
  - 32쪽 99.79% [raw PNG](../assets/integration_20261217_10442_10453/10443/wasm/10607/raw/rhwp_032.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10443/wasm/10607/raw/pdf_032.png) · [review](../assets/integration_20261217_10442_10453/10443/wasm/10607/review_032.png) · [overlay](../assets/integration_20261217_10442_10453/10443/wasm/10607/overlay_032.png)
  - 37쪽 99.84% [raw PNG](../assets/integration_20261217_10442_10453/10443/wasm/10607/raw/rhwp_037.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10443/wasm/10607/raw/pdf_037.png) · [review](../assets/integration_20261217_10442_10453/10443/wasm/10607/review_037.png) · [overlay](../assets/integration_20261217_10442_10453/10443/wasm/10607/overlay_037.png)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
