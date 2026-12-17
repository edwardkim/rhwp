# PR #10453 검토 — 서로게이트 원문 코드 단위·저장 표 높이·자리차지 표 경계

## 최종 판정

**승인**

- 원 PR head `23b82cf9926e1d7f45d4b535c72aebdef3920083` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10453](https://github.com/edwardkim/rhwp/pull/10453) · 작성자 `planet6897` · reviewer `jangster77`
- 관련 이슈 #10343, #10247, #10284 종료 대상

## 체리픽 적용

- `892686c73952a4b848391a494fc65b6fdebcee9b` → `dd315ee7bddf205e9d4289fb67aa0ced628a2504`
- `762ee48cb2c98ef4171a08728caf44deae143b9c` → `5c3b9033ecac457630fa5ee5ca572637e9568ba2`
- `c6a3146e160edad171b328a336272ff31616fe61` → `6cc6fed4b63e8f4a0098a03c06edf01640613ce1`
- `acb4825ba598d409fb66377bff9c856c6b68b5d6` → `9b713c009cbf39bc9a22665923342d6114bb8a20`
- `fffc57663640f915eb8b394cdc21db3109834bbf` → `1d0c02726f110750032e25dc0f14c38d9285aec9`
- `8266d18e644833f85bae83b1c7b9ad17c39728f9` → `af9d253dd79c624296c10b843f716e4124ebfc70`
- `23b82cf9926e1d7f45d4b535c72aebdef3920083` → `53fc4608ade65ca64ac08c0c131878b07ac6cc15`

## 변경 범위와 검토

짝 없는 하위 UTF-16 반쪽의 전진을 0으로 유지하되 저장 시 원래 코드 단위를 기록합니다. 저장 줄 있는 칸과 없는 칸이 섞인 표의 낡은 높이만 다시 계산하고 저장 줄 없는 빈 호스트 뒤 글자처럼 표 줄을 자리차지 띠 밖에 배치합니다.

상주 별지, 3개 결재 HWPX, 규제영향분석서 발췌본과 #8968 기존 반례를 실제 Print와 전쪽 대조합니다. 원 PR 제공 한컴 재저장 표본 및 저장-재열기 계약도 확인합니다. 상주 서식의 Type 3 원형 기호가 `SPMJ.otf`의 윤곽과 일치하고, 규제영향분석서의 PDF 내장 `H2gtrM`이 문서 지정 대체 글꼴과 일치함을 확인해 두 출력 경로에 같은 실제 프로그램을 공급했습니다. [글꼴 선택 근거](../assets/integration_20261217_10442_10453/10453/print-font-evidence/README.md).

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## 전쪽 비교와 대표 증적

| 문서 | 출력 | 페이지 | 기준 최저 | 원 PR 최저 | 통합 최저 | 원 PR 대비 낮은 행 |
|---|---|---:|---:|---:|---:|---:|
| sangju | native | 1 | 88.31% | 99.16% | 100.00% | 0 |
| stale-36443652 | native | 1 | 64.39% | 100.00% | 100.00% | 0 |
| stale-36411048 | native | 2 | 65.34% | 100.00% | 100.00% | 0 |
| stale-36321423 | native | 1 | 80.97% | 100.00% | 100.00% | 0 |
| regulatory | native | 2 | 62.16% | 99.66% | 99.91% | 0 |
| stored-8968 | native | 1 | 100.00% | 100.00% | 100.00% | 0 |
| sangju | wasm | 1 | 88.33% | 99.11% | 99.93% | 0 |
| stale-36443652 | wasm | 1 | 64.00% | 100.00% | 100.00% | 0 |
| stale-36411048 | wasm | 2 | 65.57% | 100.00% | 100.00% | 0 |
| stale-36321423 | wasm | 1 | 80.73% | 100.00% | 100.00% | 0 |
| regulatory | wasm | 2 | 62.19% | 99.68% | 99.92% | 0 |
| stored-8968 | wasm | 1 | 100.00% | 100.00% | 100.00% | 0 |

원 PR·후보의 같은 조건 재실측 및 하락 분석은 [source 비교 기록](../assets/integration_20261217_10442_10453/source-identity.json)에 연결합니다. 공식 기준 PDF는 제출 자료의 `pdfinfo`에서 확인한 데스크톱 한컴 2020 또는 2024의 Hancom PDF Print입니다.

- sangju native 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/native/sangju/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/native/sangju/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/native/sangju/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/sangju/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/sangju/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/native/sangju/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/sangju/overlay_001.png)

- stale-36443652 native 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/native/stale-36443652/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/native/stale-36443652/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/native/stale-36443652/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36443652/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36443652/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/native/stale-36443652/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/stale-36443652/overlay_001.png)

- stale-36411048 native 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/overlay_001.png)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/stale-36411048/overlay_002.png)

- stale-36321423 native 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/native/stale-36321423/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/native/stale-36321423/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/native/stale-36321423/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36321423/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/stale-36321423/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/native/stale-36321423/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/stale-36321423/overlay_001.png)

- regulatory native 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/native/regulatory/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/native/regulatory/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/native/regulatory/silhouette.tsv)
  - 1쪽 99.91% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/regulatory/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/regulatory/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/native/regulatory/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/regulatory/overlay_001.png)
  - 2쪽 99.96% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/regulatory/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/regulatory/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10453/native/regulatory/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/regulatory/overlay_002.png)

- stored-8968 native 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/native/stored-8968/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/native/stored-8968/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/native/stored-8968/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/native/stored-8968/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/native/stored-8968/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/native/stored-8968/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/native/stored-8968/overlay_001.png)

- sangju wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/wasm/sangju/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/wasm/sangju/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/wasm/sangju/silhouette.tsv)
  - 1쪽 99.93% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/sangju/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/sangju/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/sangju/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/sangju/overlay_001.png)

- stale-36443652 wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/wasm/stale-36443652/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/wasm/stale-36443652/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/wasm/stale-36443652/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36443652/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36443652/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/stale-36443652/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/stale-36443652/overlay_001.png)

- stale-36411048 wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/overlay_001.png)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/stale-36411048/overlay_002.png)

- stale-36321423 wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/wasm/stale-36321423/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/wasm/stale-36321423/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/wasm/stale-36321423/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36321423/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/stale-36321423/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/stale-36321423/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/stale-36321423/overlay_001.png)

- regulatory wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/silhouette.tsv)
  - 1쪽 99.92% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/overlay_001.png)
  - 2쪽 99.96% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/regulatory/overlay_002.png)

- stored-8968 wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10453/wasm/stored-8968/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10453/wasm/stored-8968/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10453/wasm/stored-8968/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10453/wasm/stored-8968/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10453/wasm/stored-8968/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10453/wasm/stored-8968/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10453/wasm/stored-8968/overlay_001.png)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
