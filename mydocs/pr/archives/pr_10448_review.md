# PR #10448 검토 — 작은 글꼴 표의 저장 행 높이 보존

## 최종 판정

**승인**

- 원 PR head `ec4a6213fb8e46bfc23b463bc25fbff5ed46e4ca` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10448](https://github.com/edwardkim/rhwp/pull/10448) · 작성자 `turbobit` · reviewer `jangster77`
- 관련 이슈 #10348 이미 종료

## 체리픽 적용

- `d2ff89fee9428c6064e6229206f82fbb809922d2` → `63b5583024acc5e0c8bf58fb7e8fe703264e269a`
- `ec4a6213fb8e46bfc23b463bc25fbff5ed46e4ca` → `83ab06b442c7ca2a97daebbe3ed5dbbdfc68def4`

## 변경 범위와 검토

새 표의 글자 크기를 줄였을 때 HWPX의 표 높이를 실제 행 높이 합으로 저장합니다.

`issue_10348_new_table_saved_height` 4건. 실제 Chrome 80행 2열, 8pt·9.5pt와 HWP/HWPX·교차 저장 및 반복 저장 검증.

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## 전쪽 비교와 대표 증적

| 문서 | 출력 | 페이지 | 기준 최저 | 원 PR 최저 | 통합 최저 | 원 PR 대비 낮은 행 |
|---|---|---:|---:|---:|---:|---:|
| small-text-table | native | 2 | 100.00% | 100.00% | 100.00% | 0 |
| small-text-table | wasm | 2 | 100.00% | 100.00% | 100.00% | 0 |

원 PR·후보의 같은 조건 재실측 및 하락 분석은 [source 비교 기록](../assets/integration_20261217_10442_10453/source-identity.json)에 연결합니다. 공식 기준 PDF는 제출 자료의 `pdfinfo`에서 확인한 데스크톱 한컴 2020 또는 2024의 Hancom PDF Print입니다.

- small-text-table native 전쪽 [기준](../assets/integration_20261217_10442_10453/10448/native/small-text-table/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10448/native/small-text-table/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10448/native/small-text-table/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10448/native/small-text-table/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10448/native/small-text-table/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10448/native/small-text-table/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10448/native/small-text-table/overlay_001.png)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10448/native/small-text-table/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10448/native/small-text-table/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10448/native/small-text-table/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10448/native/small-text-table/overlay_002.png)

- small-text-table wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/overlay_001.png)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10448/wasm/small-text-table/overlay_002.png)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
