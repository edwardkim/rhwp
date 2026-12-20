# PR #10451 검토 — 081226 최종보고서 그림·개요·줄 경계 및 인쇄 기호

## 최종 판정

**승인**

- 원 PR head `e58b1ce5fc452bb67d0fb04a77663a12c2fbf885` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10451](https://github.com/edwardkim/rhwp/pull/10451) · 작성자 `planet6897` · reviewer `jangster77`
- 관련 이슈 #8483 전체 해결이 아닌 116쪽 보고서 참조

## 체리픽 적용

- `b0c8758d6aba6c0dba830f08584bcb2c25eab6e7` → `c8083dd89560ed8ab62c835d16a0344e2c130ec2`
- `e72881a063b35def0ac9b7584f41b48b344de077` → `b3396e72798fe15c2c5d8f8b42c2ae0e957ff579`
- `a8d3c795debff2cce7563e25a5adfef28c917990` → `c739d3c3e745367aece0968e0ba49f974be1995a`
- `899912fbe36026c580c605a9e038f4f082b52df0` → `7a58347114e90fb1f67eec0df4678877eee84512`
- `004ddf5683bd9608485b9ae6a022722d0e3279c0` → `66151d025d2585b9c7a3e1b4c60d8fe04c88cc06`
- `d1ebd9c9db8885227a575d870389204b660cef19` → `9d7d39d5d62a7b6e0ccdada4aac476608b0a5588`
- `50f5d549c00783f95920b131d894edb55768f52e` → `c4f32acaaf385fe50ec5d9bfac33e387daeb2ed2`
- `067bbe568cce7725c7a00bd5fda44fd1dc02d095` → `12fbe9be03a24b5612d78f5abcb16003ffbc6226`
- `a774b75247134a915a5fd423d5e210993956e708` → `2cdb5b0f7d5d16cd9f0ff885a6c1fa6b200dfcb9`
- `1b42e81d17d23e64683e538557789fc2b2edadf2` → `0fb951997d9b1c78296858a1df7b0e892188c44d`
- `e58b1ce5fc452bb67d0fb04a77663a12c2fbf885` → `04078194f54bf459e4d23783a18892256f86d274`

## 변경 범위와 검토

저장 줄과 캡션이 점유하는 그림 띠의 원점, 개요 생략 수준, 굵은 개요 기호와 다음 줄의 순서, 인쇄 BMP와 원본 기호 공급을 조정합니다.

66·67쪽 그림 위치, 67·68쪽 개요 번호, 92·93쪽 문단 경계, 95쪽 개요, 100·105쪽 인쇄 기호 및 각 쪽 원문 보존 검증. 한컴 2024 Print 및 명시한 원본 글꼴 환경 사용.

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## 전쪽 비교와 대표 증적

| 문서 | 출력 | 페이지 | 기준 최저 | 원 PR 최저 | 통합 최저 | 원 PR 대비 낮은 행 |
|---|---|---:|---:|---:|---:|---:|
| report | native | 116 | 73.62% | 98.18% | 98.15% | 59 |
| report | wasm | 116 | 73.84% | 98.18% | 98.18% | 46 |

원 PR·후보의 같은 조건 재실측 및 하락 분석은 [source 비교 기록](../assets/integration_20261217_10442_10453/source-identity.json)에 연결합니다. 공식 기준 PDF는 제출 자료의 `pdfinfo`에서 확인한 데스크톱 한컴 2020 또는 2024의 Hancom PDF Print입니다.

- report native 전쪽 [기준](../assets/integration_20261217_10442_10453/10451/native/report/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10451/native/report/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10451/native/report/silhouette.tsv)
  - 19쪽 99.90% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_019.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_019.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_019.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_019.png)
  - 34쪽 98.15% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_034.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_034.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_034.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_034.png)
  - 66쪽 99.90% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_066.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_066.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_066.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_066.png)
  - 67쪽 99.89% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_067.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_067.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_067.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_067.png)
  - 68쪽 99.37% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_068.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_068.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_068.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_068.png)
  - 92쪽 99.74% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_092.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_092.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_092.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_092.png)
  - 93쪽 99.70% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_093.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_093.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_093.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_093.png)
  - 95쪽 99.53% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_095.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_095.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_095.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_095.png)
  - 100쪽 99.61% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_100.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_100.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_100.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_100.png)
  - 105쪽 99.61% [raw PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/rhwp_105.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/native/report/raw/pdf_105.png) · [review](../assets/integration_20261217_10442_10453/10451/native/report/review_105.png) · [overlay](../assets/integration_20261217_10442_10453/10451/native/report/overlay_105.png)

- report wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10451/wasm/report/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10451/wasm/report/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10451/wasm/report/silhouette.tsv)
  - 19쪽 99.90% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_019.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_019.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_019.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_019.png)
  - 34쪽 98.18% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_034.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_034.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_034.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_034.png)
  - 66쪽 99.90% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_066.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_066.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_066.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_066.png)
  - 67쪽 99.90% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_067.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_067.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_067.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_067.png)
  - 68쪽 99.40% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_068.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_068.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_068.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_068.png)
  - 92쪽 99.75% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_092.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_092.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_092.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_092.png)
  - 93쪽 99.72% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_093.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_093.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_093.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_093.png)
  - 95쪽 99.56% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_095.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_095.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_095.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_095.png)
  - 100쪽 99.63% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_100.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_100.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_100.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_100.png)
  - 105쪽 99.63% [raw PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/rhwp_105.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10451/wasm/report/raw/pdf_105.png) · [review](../assets/integration_20261217_10442_10453/10451/wasm/report/review_105.png) · [overlay](../assets/integration_20261217_10442_10453/10451/wasm/report/overlay_105.png)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
