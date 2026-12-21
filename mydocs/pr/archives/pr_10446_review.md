# PR #10446 검토 — 단 기준점 아래 이월 그림의 다음 쪽 배치

## 최종 판정

**승인**

- 원 PR head `f8abb69172d2cbee99b843f5800c2121225c9b4f` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10446](https://github.com/edwardkim/rhwp/pull/10446) · 작성자 `planet6897` · reviewer `jangster77`
- 관련 이슈 #10404 종료 대상

## 체리픽 적용

- `7bdea03d8e8a77e431f38de25bc562703db26dfb` → `70f4cb65f7ac6487c5a42adbf5416a07f09c5768`
- `5e12dd3c747d26676247587d9711678499a5bb7b` → `f0131a68771803272b395946d4852e4ffbd0e490`
- `f8abb69172d2cbee99b843f5800c2121225c9b4f` → `ccb50159685a2a4faf79b801d5a352d0e62d2e63`

## 변경 범위와 검토

쪽 머리에서 이월된 그림이 점유한 세로 공간을 저장 줄 원점에 더해, 기준 문단의 다음 그림이 본문 아래로 벗어날 때 다음 쪽으로 넘깁니다.

`issue_10404_carried_picture_host_top` 1건. 7쪽 발췌본의 6·7쪽과 전체 131쪽의 22·23쪽 대응. #10452에서 같은 원본 전체의 다른 그림 겹침도 보정합니다. 131쪽 원본/Print는 #10452에서 제공한 동일 보고서(`samples/issue10447/donghae-2006-report.hwp`, `pdf/issue10447/donghae-2006-report-hancom2020.pdf`)입니다. [전체 보고서 최종 대조](../assets/integration_20261217_10442_10453/10452/).

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## 전쪽 비교와 대표 증적

| 문서 | 출력 | 페이지 | 기준 최저 | 원 PR 최저 | 통합 최저 | 원 PR 대비 낮은 행 |
|---|---|---:|---:|---:|---:|---:|
| donghae-excerpt | native | 7 | 1.46% | 99.30% | 99.29% | 3 |
| donghae-excerpt | wasm | 7 | 1.47% | 99.27% | 99.29% | 2 |

원 PR·후보의 같은 조건 재실측 및 하락 분석은 [source 비교 기록](../assets/integration_20261217_10442_10453/source-identity.json)에 연결합니다. 공식 기준 PDF는 제출 자료의 `pdfinfo`에서 확인한 데스크톱 한컴 2020 또는 2024의 Hancom PDF Print입니다.

- donghae-excerpt native 전쪽 [기준](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/silhouette.tsv)
  - 5쪽 99.29% [raw PNG](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/raw/rhwp_005.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/raw/pdf_005.png) · [review](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/review_005.png) · [overlay](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/overlay_005.png)
  - 6쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/raw/rhwp_006.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/raw/pdf_006.png) · [review](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/review_006.png) · [overlay](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/overlay_006.png)
  - 7쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/raw/rhwp_007.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/raw/pdf_007.png) · [review](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/review_007.png) · [overlay](../assets/integration_20261217_10442_10453/10446/native/donghae-excerpt/overlay_007.png)

- donghae-excerpt wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/silhouette.tsv)
  - 5쪽 99.29% [raw PNG](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/raw/rhwp_005.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/raw/pdf_005.png) · [review](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/review_005.png) · [overlay](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/overlay_005.png)
  - 6쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/raw/rhwp_006.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/raw/pdf_006.png) · [review](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/review_006.png) · [overlay](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/overlay_006.png)
  - 7쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/raw/rhwp_007.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/raw/pdf_007.png) · [review](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/review_007.png) · [overlay](../assets/integration_20261217_10442_10453/10446/wasm/donghae-excerpt/overlay_007.png)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
