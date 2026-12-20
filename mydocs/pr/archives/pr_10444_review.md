# PR #10444 검토 — Native GL·Flutter 및 D3D12 대기, 선택형 Vulkan

## 최종 판정

**메인터너 보정 후 수용 가능**

- 원 PR head `956778d17ad159fe3aa0dac24273ddd86dec2758` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10444](https://github.com/edwardkim/rhwp/pull/10444) · 작성자 `seo-rii` · reviewer `jangster77`
- 관련 이슈 #10367 참조 유지

## 체리픽 적용

- `a2bbd85fc43c95f6b3f68f8a3894061d4c2f5cc1` → `277f6d93f7c8acb6e638732b32b6539f150b6cf1`
- `000e831d59e8ae0638dfee5b4848ca1a6c4f8114` → `9ef215249e69281491e4f3a88dd2eef1d45cae4e`
- `7c61ca833c82ed1f8683c50ff332c0fa4b8ac2e9` → `0b01790177291ea98dc27050b94c4e39785ad0cd`
- `f66266e1e0b31fdd878353849cd78c6a388174af` → `9c5fc51e3bb22bcd8686e660a154a2f13cfc749a`
- `2e848be088cf854cf7442a02373ddd9c47ad29dc` → `5076c4be4daa1fde6084f43a2bff33fb13f16a2b`
- `2326eea54e8d1ab45009f1b4cfc04bec2efadf90` → `020e958458c8232502681de2123d3d45fe81f864`
- `956778d17ad159fe3aa0dac24273ddd86dec2758` → `816d1be028fb2015f37f87fea3e93939054e9544`

## 변경 범위와 검토

소유 스레드 및 텍스처 상태 확인, 단일 worker 완료 대기, GL 타일 부분 재생, D3D12 이벤트 기반 fence, 선택형 Vulkan 기능을 검토했습니다.

Linux Flutter owner 계약 32건, C++ texture 23건/419단언, llvmpipe GL 및 tile/recovery 계약, 42→3 레이어 방문, Windows D3D12 체크와 fence 3건, Vulkan software 1·2·4 sample 및 Clippy 통과. 독립 probe Cargo.lock의 기존 `image` 의존성에 `image-webp` 잠금 항목이 누락돼 locked build 실패를 확인했습니다. 한 줄 보정 후 정상 빌드·probe 검증을 마쳤습니다. [메인터너 보정 근거](../assets/integration_20261217_10442_10453/10444-vulkan-lock-repair.md). 실물 Metal·D3D12·Vulkan 장치에서의 VRAM·프레임 수치는 원 PR과 마찬가지로 별도 확인 범위입니다.

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## 전쪽 비교와 대표 증적

| 문서 | 출력 | 페이지 | 기준 최저 | 원 PR 최저 | 통합 최저 | 원 PR 대비 낮은 행 |
|---|---|---:|---:|---:|---:|---:|
| kmcc | native | 2 | 99.96% | 99.04% | 99.96% | 0 |
| nifs | native | 4 | 99.97% | 98.90% | 99.97% | 0 |
| south | native | 3 | 99.99% | 99.97% | 99.99% | 0 |
| west | native | 6 | 99.86% | 97.06% | 99.86% | 0 |
| kmcc | wasm | 2 | 99.85% | 99.59% | 99.85% | 0 |
| nifs | wasm | 4 | 99.97% | 99.82% | 99.97% | 0 |
| south | wasm | 3 | 99.99% | 99.94% | 99.99% | 0 |
| west | wasm | 6 | 99.86% | 97.17% | 99.86% | 0 |

원 PR·후보의 같은 조건 재실측 및 하락 분석은 [source 비교 기록](../assets/integration_20261217_10442_10453/source-identity.json)에 연결합니다. 공식 기준 PDF는 제출 자료의 `pdfinfo`에서 확인한 데스크톱 한컴 2020 또는 2024의 Hancom PDF Print입니다.

- kmcc native 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/native/kmcc/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/native/kmcc/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/native/kmcc/silhouette.tsv)
  - 1쪽 99.99% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/kmcc/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/kmcc/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10444/native/kmcc/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/kmcc/overlay_001.png)
  - 2쪽 99.96% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/kmcc/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/kmcc/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/native/kmcc/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/kmcc/overlay_002.png)

- nifs native 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/native/nifs/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/native/nifs/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/native/nifs/silhouette.tsv)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/nifs/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/nifs/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/native/nifs/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/nifs/overlay_002.png)
  - 4쪽 99.97% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/nifs/raw/rhwp_004.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/nifs/raw/pdf_004.png) · [review](../assets/integration_20261217_10442_10453/10444/native/nifs/review_004.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/nifs/overlay_004.png)

- south native 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/native/south/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/native/south/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/native/south/silhouette.tsv)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/south/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/south/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/native/south/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/south/overlay_002.png)
  - 3쪽 99.99% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/south/raw/rhwp_003.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/south/raw/pdf_003.png) · [review](../assets/integration_20261217_10442_10453/10444/native/south/review_003.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/south/overlay_003.png)

- west native 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/native/west/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/native/west/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/native/west/silhouette.tsv)
  - 1쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/west/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/west/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10444/native/west/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/west/overlay_001.png)
  - 2쪽 99.86% [raw PNG](../assets/integration_20261217_10442_10453/10444/native/west/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/native/west/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/native/west/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/native/west/overlay_002.png)

- kmcc wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/silhouette.tsv)
  - 1쪽 99.85% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/overlay_001.png)
  - 2쪽 99.96% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/kmcc/overlay_002.png)

- nifs wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/wasm/nifs/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/wasm/nifs/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/wasm/nifs/silhouette.tsv)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/nifs/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/nifs/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/nifs/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/nifs/overlay_002.png)
  - 4쪽 99.97% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/nifs/raw/rhwp_004.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/nifs/raw/pdf_004.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/nifs/review_004.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/nifs/overlay_004.png)

- south wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/wasm/south/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/wasm/south/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/wasm/south/silhouette.tsv)
  - 2쪽 100.00% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/south/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/south/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/south/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/south/overlay_002.png)
  - 3쪽 99.99% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/south/raw/rhwp_003.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/south/raw/pdf_003.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/south/review_003.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/south/overlay_003.png)

- west wasm 전쪽 [기준](../assets/integration_20261217_10442_10453/10444/wasm/west/base.tsv) · [원 PR](../assets/integration_20261217_10442_10453/10444/wasm/west/original.tsv) · [통합](../assets/integration_20261217_10442_10453/10444/wasm/west/silhouette.tsv)
  - 1쪽 99.88% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/west/raw/rhwp_001.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/west/raw/pdf_001.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/west/review_001.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/west/overlay_001.png)
  - 2쪽 99.86% [raw PNG](../assets/integration_20261217_10442_10453/10444/wasm/west/raw/rhwp_002.png) · [PDF PNG](../assets/integration_20261217_10442_10453/10444/wasm/west/raw/pdf_002.png) · [review](../assets/integration_20261217_10442_10453/10444/wasm/west/review_002.png) · [overlay](../assets/integration_20261217_10442_10453/10444/wasm/west/overlay_002.png)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
