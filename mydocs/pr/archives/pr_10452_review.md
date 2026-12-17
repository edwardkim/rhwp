# PR #10452 검토 — 동해 보고서 자리차지 그림의 첫 줄 저장 원점 복원

## 최종 판정

**메인터너 보정 후 수용 가능**

- 원 PR head `c1cbeca9e5065973de807f9aa9790906d25e0e0a` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10452](https://github.com/edwardkim/rhwp/pull/10452) · 작성자 `planet6897` · reviewer `jangster77`
- 관련 이슈 #10447 종료 대상

## 체리픽 적용

- `52e9e136d73d3aac0fdfc09cae5a8086d95d7189` → `af186e7f0a230f44d33fd02fbcc8ec1bf45d97cc`
- `c1cbeca9e5065973de807f9aa9790906d25e0e0a` → `e09c7c1574a52c84399bbd2f25afb05b3fa75cf4`

## 변경 범위와 검토

첫 줄 그림이 자기 아래로 민 저장 줄에서 오프셋·여백·높이를 제외해 문단 원점을 복원합니다. #10451과 같은 파일의 삽입 위치 충돌을 해결하며 두 함수를 보존했습니다.

`issue_10447_own_band_first_line_origin` 및 기존 관련 회귀. 131쪽 중 48·56·57·73·74쪽 그림 위치 확인. [충돌 해소 근거](../assets/integration_20261217_10442_10453/10452-conflict.md). 63쪽은 원본 BIN000B.jpg와 Print의 381×336 JPEG 재압축 차이를 확인한 [이미지 기록](../assets/integration_20261217_10442_10453/10452/p63-image-provenance.json).

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## 전쪽 비교와 대표 증적

| 문서 | 출력 | 페이지 | 기준 최저 | 원 PR 최저 | 통합 최저 | 원 PR 대비 낮은 행 |
|---|---|---:|---:|---:|---:|---:|
| donghae-full | native | 131 | 0.08% | 93.75% | 97.85% | 55 |
| donghae-full | wasm | 131 | 0.08% | 96.38% | 97.83% | 58 |

원 PR·후보의 같은 조건 재실측 및 하락 분석은 [source 비교 기록](../assets/integration_20261217_10442_10453/source-identity.json)에 연결합니다. 공식 기준 PDF는 제출 자료의 `pdfinfo`에서 확인한 데스크톱 한컴 2020 또는 2024의 Hancom PDF Print입니다.

- donghae-full native 전쪽 [기준](../assets/integration_20261217_10442_10453/10452/native/donghae-full/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10452/native/donghae-full/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10452/native/donghae-full/silhouette.tsv)
  - 22쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_022.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_022.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_022.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_022.png)
  - 23쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_023.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_023.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_023.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_023.png)
  - 48쪽 99.93% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_048.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_048.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_048.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_048.png)
  - 56쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_056.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_056.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_056.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_056.png)
  - 57쪽 99.99% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_057.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_057.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_057.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_057.png)
  - 63쪽 97.85% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_063.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_063.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_063.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_063.png)
  - 73쪽 99.97% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_073.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_073.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_073.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_073.png)
  - 74쪽 99.99% [raw PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/rhwp_074.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/native/donghae-full/raw/pdf_074.png) · [review](../assets/integration_20261217_10442_10453/10452/native/donghae-full/review_074.png) · [overlay](../assets/integration_20261217_10442_10453/10452/native/donghae-full/overlay_074.png)

- donghae-full wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/silhouette.tsv)
  - 22쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_022.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_022.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_022.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_022.png)
  - 23쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_023.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_023.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_023.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_023.png)
  - 48쪽 99.93% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_048.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_048.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_048.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_048.png)
  - 56쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_056.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_056.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_056.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_056.png)
  - 57쪽 99.99% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_057.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_057.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_057.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_057.png)
  - 63쪽 97.83% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_063.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_063.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_063.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_063.png)
  - 73쪽 99.97% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_073.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_073.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_073.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_073.png)
  - 74쪽 99.99% [raw PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/rhwp_074.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/raw/pdf_074.png) · [review](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/review_074.png) · [overlay](../assets/integration_20261217_10442_10453/10452/wasm/donghae-full/overlay_074.png)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
