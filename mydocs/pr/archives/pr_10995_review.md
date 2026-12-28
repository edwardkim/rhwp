# PR #10995 검토 — 농식품부 제안요구서의 표 조각 소속

## 최종 판정

**승인**

아래 원본 변경을 통합 후보에서 검증했다. 검증한 코드와 입력은 `86adadace9dd`이다. [통합 PR #11070](https://github.com/edwardkim/rhwp/pull/11070)의 [코드 제출본 `7bc15a150148`의 CI](https://github.com/edwardkim/rhwp/actions/runs/52259450797)가 통과했다. 최종 문서 커밋의 검사와 병합 가능 여부를 다시 확인한다.

## 반영 범위

[seo-rii의 원 PR](https://github.com/edwardkim/rhwp/pull/10995)에서 검토한 head는 `24558b969a1fd628903336d052a3e48b774822bb`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 19 | `b007625ca9b7cf525cb2aa5f0cdcc3000eaf27ed` | `ed28a9df70244b829e753955893fa04c80c5d62f` |
| 20 | `edbf70bb02162eb8da9b69a16685fe5ac9d24ace` | `76c9e616908d3bafa088162e163e047e951fd553` |
| 21 | `24558b969a1fd628903336d052a3e48b774822bb` | `645059b7ad156701381daa5466404adfa94d533c` |

## 조판 원칙과 구현 검증

[관련 이슈 #8302](https://github.com/edwardkim/rhwp/issues/8302)와 [기존 HWPX 수정 #10190](https://github.com/edwardkim/rhwp/pull/10190)을 확인했다. `row_physical_band.rs`에서 HWPX 저장 줄을 이어받은 HWP의 원점·되감김에 같은 조각 경계를 적용한다. 편집하거나 재분할한 줄과 실제 높이가 예산을 넘는 경우를 저장 줄과 구분한다.

29쪽이라는 전체 쪽수만으로는 제목이 한 쪽씩 당겨지는 문제를 알 수 없다. 4번 과제 제목이 8쪽, 난방·환경관리 문장이 9쪽에 남는지 HWP와 HWPX를 번갈아 저장하며 검사했다. #10993의 버전 보존과 함께 검증했다.

[`mafra_stored_row_fragment`](../../../tests/cases/mafra_stored_row_fragment.rs) 3건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| mafra | 29 | 99.80% | 99.79% |
| mafra-source | 29 | 99.80% | 99.79% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 4건은 같은 환경에서 원 head를 다시 빌드해 확인했다. 후보와 원 head의 PNG 해시가 전부 일치했다. [쪽별 수치와 재측정](../assets/layout9-20261228/drops.tsv)에서 PR 번호 10995을 확인할 수 있다.

[원 PR이 제출한 편람 383쪽과 공통 문서 8행](../assets/layout9-20261228/protection-submitted.tsv)도 후보와 대조했다. 하락한 값이 없다.

## Merge 후 contributor PR comment 계획

원 head와 위 커밋 대조표를 기준으로 [통합 검토](pr_11070_review.md)의 병합 SHA, 원 저자, 보정 범위와 검증 결과를 Comment 리뷰에 남긴다.

제안요구서의 표가 6~7쪽 경계에서 이어지고 4번 과제 제목은 8쪽, 난방·환경관리 문장은 9쪽에 남았습니다. HWP와 HWPX를 번갈아 저장하고 다시 열어도 29쪽과 본문 순서가 유지됐습니다.

독립 인쇄본과 대조한 아래 25개 출력의 [판독·겹침 이미지](../assets/layout9-20261228/closing/)를 병합 SHA에 고정한다. [전체 수치](../assets/layout9-20261228/closing.tsv)의 pixel match와 visual_accuracy_proxy_percent는 자동 일치율 보조값이다. 최종 판정에는 위 본문·개체 관계와 원본 대조를 함께 적용했다.

| 입력과 쪽 | 경로 | 픽셀 일치율(%) | 내용 픽셀 일치율(%) | 실루엣(%) |
| --- | --- | ---: | ---: | ---: |
| mafra 6쪽 | [native](../assets/layout9-20261228/closing/native/mafra-006.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-006-overlay.png) | 89.51663 | 62.38961 | 99.98 |
| mafra 6쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-006.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-006-overlay.png) | 88.12787 | 58.51653 | 99.99 |
| mafra 7쪽 | [native](../assets/layout9-20261228/closing/native/mafra-007.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-007-overlay.png) | 88.83920 | 22.85047 | 99.96 |
| mafra 7쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-007.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-007-overlay.png) | 87.05656 | 19.18689 | 99.99 |
| mafra 8쪽 | [native](../assets/layout9-20261228/closing/native/mafra-008.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-008-overlay.png) | 89.91860 | 62.34898 | 99.99 |
| mafra 8쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-008.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-008-overlay.png) | 88.61885 | 58.51772 | 99.99 |
| mafra 9쪽 | [native](../assets/layout9-20261228/closing/native/mafra-009.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-009-overlay.png) | 93.82366 | 25.28211 | 99.95 |
| mafra 9쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-009.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-009-overlay.png) | 92.88379 | 21.52892 | 99.99 |
| mafra-source 6쪽 | [native](../assets/layout9-20261228/closing/native/mafra-source-006.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-source-006-overlay.png) | 89.51663 | 62.38961 | 99.98 |
| mafra-source 6쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-source-006.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-source-006-overlay.png) | 88.12787 | 58.51653 | 99.99 |
| mafra-source 7쪽 | [native](../assets/layout9-20261228/closing/native/mafra-source-007.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-source-007-overlay.png) | 88.83920 | 22.85047 | 99.96 |
| mafra-source 7쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-source-007.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-source-007-overlay.png) | 87.05656 | 19.18689 | 99.99 |
| mafra-source 8쪽 | [native](../assets/layout9-20261228/closing/native/mafra-source-008.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-source-008-overlay.png) | 89.91860 | 62.34898 | 99.99 |
| mafra-source 8쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-source-008.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-source-008-overlay.png) | 88.61885 | 58.51772 | 99.99 |
| mafra-source 9쪽 | [native](../assets/layout9-20261228/closing/native/mafra-source-009.png) · [겹침](../assets/layout9-20261228/closing/native/mafra-source-009-overlay.png) | 93.82366 | 25.28211 | 99.95 |
| mafra-source 9쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mafra-source-009.png) · [겹침](../assets/layout9-20261228/closing/wasm/mafra-source-009-overlay.png) | 92.88379 | 21.52892 | 99.99 |
| handbook-hwpx 130쪽 | [native](../assets/layout9-20261228/closing/native/handbook-hwpx-130.png) · [겹침](../assets/layout9-20261228/closing/native/handbook-hwpx-130-overlay.png) | 96.74144 | 63.12085 | 99.97 |
| seo-re-03-latin 1쪽 | [native](../assets/layout9-20261228/closing/native/seo-re-03-latin-001.png) · [겹침](../assets/layout9-20261228/closing/native/seo-re-03-latin-001-overlay.png) | 99.57379 | 50.85426 | 100.00 |
| seo-re-03-latin 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/seo-re-03-latin-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/seo-re-03-latin-001-overlay.png) | 99.42876 | 35.40239 | 100.00 |
| angle-narrow 1쪽 | [native](../assets/layout9-20261228/closing/native/angle-narrow-001.png) · [겹침](../assets/layout9-20261228/closing/native/angle-narrow-001-overlay.png) | 99.97048 | 47.40000 | 100.00 |
| angle-narrow 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/angle-narrow-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/angle-narrow-001-overlay.png) | 99.96150 | 32.34714 | 100.00 |
| seo-pic-crop-01 1쪽 | [native](../assets/layout9-20261228/closing/native/seo-pic-crop-01-001.png) · [겹침](../assets/layout9-20261228/closing/native/seo-pic-crop-01-001-overlay.png) | 98.59474 | 69.48000 | 100.00 |
| seo-pic-crop-01 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/seo-pic-crop-01-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/seo-pic-crop-01-001-overlay.png) | 98.65053 | 70.69306 | 100.00 |
| seo-shape-group-02 1쪽 | [native](../assets/layout9-20261228/closing/native/seo-shape-group-02-001.png) · [겹침](../assets/layout9-20261228/closing/native/seo-shape-group-02-001-overlay.png) | 99.85812 | 99.01522 | 100.00 |
| seo-shape-group-02 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/seo-shape-group-02-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/seo-shape-group-02-001-overlay.png) | 99.85800 | 99.01443 | 100.00 |
