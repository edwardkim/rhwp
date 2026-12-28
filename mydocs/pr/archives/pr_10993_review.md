# PR #10993 검토 — 왕복 저장한 문서의 버전과 기호 폭

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. [통합 PR #11070](https://github.com/edwardkim/rhwp/pull/11070)의 [코드 제출본 `7bc15a150148`의 CI](https://github.com/edwardkim/rhwp/actions/runs/52259450797)가 통과했다. 최종 문서 커밋의 검사와 병합 가능 여부를 다시 확인한다.

## 반영 범위

[seo-rii의 원 PR](https://github.com/edwardkim/rhwp/pull/10993)에서 검토한 head는 `cecdba520cac231b7d4d0ed26277fa5dbcf2440d`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 16 | `2be5dcb494d1c2dc6855b14e0c61b9f25d94f8cf` | `ebec2ce9c877ed7a92357e1ff7872a21f6ec307b` |
| 17 | `cd3e3f6db9c622d514bc6793966c670df180d3e2` | `6e8988f426d24b6c2fc191590a2b0d2912800f14` |
| 18 | `cecdba520cac231b7d4d0ed26277fa5dbcf2440d` | `c9eb97ece28670db922a848f25c60d5799d489d0` |

## 조판 원칙과 구현 검증

[관련 이슈 #8302](https://github.com/edwardkim/rhwp/issues/8302)의 HWPX `appVersion`과 HWP 요약의 저장 버전을 대조했다. 합성 요약에서만 기존 문자열 공간 안에 네 숫자를 쓰며 값을 읽을 수 없거나 공간이 부족하면 임의로 자릿수를 자르지 않는다. 원래 `version.xml`이 있으면 그 값을 우선한다. 이전 HWP5 계보의 저장 줄에서만 기호의 반각 조건이 성립한다.

36쪽 반려동물 문서와 37쪽 치유농업 문서의 변환본을 대조했다. 치유농업 8쪽의 ‘광역 거점기관 구축’ 시작 위치, 양쪽 형식의 번갈아 저장과 과거 저장본 재편집을 확인했다. #10995가 사용하는 저장 형식의 계보와 관련돼 함께 검사했다. [재열기 기록](../assets/layout9-20261228/reopen.tsv)을 참조한다.

[`issue_8302_roundtrip_lineage`](../../../tests/cases/issue_8302_roundtrip_lineage.rs) 5건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| mafra-pet-feed-center-2026 | 36 | 97.88% | 97.80% |
| rda-care-farming-plan-2023 | 37 | 98.36% | 97.58% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 53건은 같은 환경에서 원 head를 다시 빌드해 확인했다. 후보와 원 head의 PNG 해시가 전부 일치했다. [쪽별 수치와 재측정](../assets/layout9-20261228/drops.tsv)에서 PR 번호 10993을 확인할 수 있다.

[원 PR이 제출한 편람 383쪽과 공통 문서 8행](../assets/layout9-20261228/protection-submitted.tsv)도 후보와 대조했다. 하락한 값이 없다.

## Merge 후 contributor PR comment 계획

원 head와 위 커밋 대조표를 기준으로 [통합 검토](pr_11070_review.md)의 병합 SHA, 원 저자, 보정 범위와 검증 결과를 Comment 리뷰에 남긴다.

저장 프로그램 버전과 기호 폭이 두 형식의 변환과 재저장 뒤에도 유지됐습니다. 치유농업 문서 8쪽의 ‘광역 거점기관 구축’ 시작 위치와 반려동물 문서의 기호 뒤 글자 위치를 대조했습니다. 표지 글꼴 차이는 같은 환경에서 원 PR과 같았습니다.

독립 인쇄본과 대조한 아래 17개 출력의 [판독·겹침 이미지](../assets/layout9-20261228/closing/)를 병합 SHA에 고정한다. [전체 수치](../assets/layout9-20261228/closing.tsv)의 pixel match와 visual_accuracy_proxy_percent는 자동 일치율 보조값이다. 최종 판정에는 위 본문·개체 관계와 원본 대조를 함께 적용했다.

| 입력과 쪽 | 경로 | 픽셀 일치율(%) | 내용 픽셀 일치율(%) | 실루엣(%) |
| --- | --- | ---: | ---: | ---: |
| rda-care-farming-plan-2023 1쪽 | [native](../assets/layout9-20261228/closing/native/rda-care-farming-plan-2023-001.png) · [겹침](../assets/layout9-20261228/closing/native/rda-care-farming-plan-2023-001-overlay.png) | 97.88005 | 57.85692 | 98.36 |
| rda-care-farming-plan-2023 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/rda-care-farming-plan-2023-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/rda-care-farming-plan-2023-001-overlay.png) | 97.64387 | 54.18531 | 97.58 |
| rda-care-farming-plan-2023 8쪽 | [native](../assets/layout9-20261228/closing/native/rda-care-farming-plan-2023-008.png) · [겹침](../assets/layout9-20261228/closing/native/rda-care-farming-plan-2023-008-overlay.png) | 89.57017 | 19.58458 | 98.73 |
| rda-care-farming-plan-2023 8쪽 | [wasm](../assets/layout9-20261228/closing/wasm/rda-care-farming-plan-2023-008.png) · [겹침](../assets/layout9-20261228/closing/wasm/rda-care-farming-plan-2023-008-overlay.png) | 91.36977 | 27.36102 | 99.72 |
| mafra-pet-feed-center-2026 2쪽 | [native](../assets/layout9-20261228/closing/native/mafra-pet-feed-center-2026-002.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-pet-feed-center-2026-002-overlay.png) | 97.99106 | 56.98147 | 97.93 |
| mafra-pet-feed-center-2026 2쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-pet-feed-center-2026-002.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-pet-feed-center-2026-002-overlay.png) | 97.87937 | 55.43394 | 97.80 |
| mafra-pet-feed-center-2026 4쪽 | [native](../assets/layout9-20261228/closing/native/mafra-pet-feed-center-2026-004.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-pet-feed-center-2026-004-overlay.png) | 91.74322 | 42.92775 | 99.53 |
| mafra-pet-feed-center-2026 4쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-pet-feed-center-2026-004.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-pet-feed-center-2026-004-overlay.png) | 92.88918 | 47.75509 | 99.75 |
| handbook-hwpx 130쪽 | [native](../assets/layout9-20261228/closing/native/handbook-hwpx-130.png) · [겹침](../assets/layout9-20261228/closing/native/handbook-hwpx-130-overlay.png) | 96.74144 | 63.12085 | 99.97 |
| seo-re-03-latin 1쪽 | [native](../assets/layout9-20261228/closing/native/seo-re-03-latin-001.png) · [겹침](../assets/layout9-20261228/closing/native/seo-re-03-latin-001-overlay.png) | 99.57379 | 50.85426 | 100.00 |
| seo-re-03-latin 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/seo-re-03-latin-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/seo-re-03-latin-001-overlay.png) | 99.42876 | 35.40239 | 100.00 |
| angle-narrow 1쪽 | [native](../assets/layout9-20261228/closing/native/angle-narrow-001.png) · [겹침](../assets/layout9-20261228/closing/native/angle-narrow-001-overlay.png) | 99.97048 | 47.40000 | 100.00 |
| angle-narrow 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/angle-narrow-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/angle-narrow-001-overlay.png) | 99.96150 | 32.34714 | 100.00 |
| seo-pic-crop-01 1쪽 | [native](../assets/layout9-20261228/closing/native/seo-pic-crop-01-001.png) · [겹침](../assets/layout9-20261228/closing/native/seo-pic-crop-01-001-overlay.png) | 98.59474 | 69.48000 | 100.00 |
| seo-pic-crop-01 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/seo-pic-crop-01-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/seo-pic-crop-01-001-overlay.png) | 98.65053 | 70.69306 | 100.00 |
| seo-shape-group-02 1쪽 | [native](../assets/layout9-20261228/closing/native/seo-shape-group-02-001.png) · [겹침](../assets/layout9-20261228/closing/native/seo-shape-group-02-001-overlay.png) | 99.85812 | 99.01522 | 100.00 |
| seo-shape-group-02 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/seo-shape-group-02-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/seo-shape-group-02-001-overlay.png) | 99.85800 | 99.01443 | 100.00 |
