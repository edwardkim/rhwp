# PR #10240 리뷰

## 최종 판정

**승인**

[통합 PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 코드 후보 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335)와 필요한 원격 검사를 통과했습니다. 문서 기록을 포함한 최신 head의 검사를 확인한 뒤 일반 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10240](https://github.com/edwardkim/rhwp/pull/10240) · `planet6897` |
| 원 head | `1d4143815f17a785796ab5f84b5e25f6f9234a02` |
| 고정 `upstream/devel` | `4c254ee93fe4cd28c96742464eab5288fca3aaaa` |
| 마지막 체리픽 | `61e4ee971dc3cc14b5b963ac6135cfa16eace30c` |
| 최종 검증 코드 | `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55` |
| 관련 이슈 | [#10235](https://github.com/edwardkim/rhwp/issues/10235) 종료 대상 |
| 원 PR 리뷰어 | `jangster77` |
| 원 head 상태 | 병합 가능 · 게시 검사 40개 조회 |

PR 번호 순서로 누적 체리픽했습니다. [적용 순서 및 최종 검증](../assets/integration_render_repair_20261213/README.md).

## 변경과 검토 범위

한컴 인쇄본과 같이 30쪽으로 유지됩니다. 19쪽의 표 이어짐, 24쪽의 이어받은 병합 칸, 25쪽의 되감김 뒤 첫 조각을 확대 대조했습니다.

## 검증 입력

- `samples/issue10235/lips_small_business_loan_notice.hwp`의 3·19·24·25쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/issue10235/lips_small_business_loan_notice-hancom2024.pdf`이며 SHA-256은 `13ab1b3d6ba54708e7fa6522ed3fb316639ac7ad9d90a90ab937f6e3c4e588cc`입니다.

기준은 데스크톱 한컴 2020·2024의 `Hancom PDF` Print 인쇄본입니다. Native Skia와 새로 빌드한 WASM Canvas2D에서 96dpi raw 실루엣을 측정했습니다.

| 문서 | 출력 | 총 쪽 | 후보 최저 | 원 PR 동등 조건 하락 |
| --- | --- | ---: | ---: | ---: |
| [lips](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/silhouette.tsv) | native | 30 | 97.00% (3쪽) | 0쪽 |
| [lips](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/silhouette.tsv) | wasm | 30 | 97.03% (3쪽) | 0쪽 |

[원 PR 제출값·기준판·최종 후보 전쪽 대조](../assets/integration_render_repair_20261213/claims/pr-10240/page-comparison.json).

제출값과 후보 사이에 차이가 관측된 출력은 원 PR head를 같은 Mac에서 다시 빌드했습니다. 같은 원본·Print PDF·글꼴 공급·96dpi로 비교했습니다. [원 head 전쪽 재측정](../assets/integration_render_repair_20261213/claims/pr-10240/source-head-comparison.json).

### 3쪽의 인쇄본 버전 차이

원 제출 한컴 2024 인쇄본의 3쪽은 `법인등`까지 첫 줄에 두었습니다. HWP의 저장 줄은 `등`에서 다음 줄을 시작합니다. 같은 원본을 MCP에서 `Hancom PDF` 한 쪽씩 인쇄로 다시 출력한 13.0.0.4225 인쇄본도 `등`을 둘째 줄에 두었습니다. RHWP의 해당 쪽 PNG는 두 기준을 사용한 실행에서 바이트까지 같습니다. 양쪽 원본을 변경하지 않은 상태에서 PDF의 줄 차이를 확인했습니다.

새 인쇄본은 Native·fresh WASM 3쪽에서 각각 99.87%이며, 전 30쪽 최저는 Native 98.37%, WASM 98.35%입니다. 원 PR head에도 같은 PDF 픽셀을 적용해 전쪽 하락이 없음을 확인했습니다. 기존 제출본 대조에서는 3쪽의 Native 97.00%, WASM 97.03%를 그대로 보존했습니다. [인쇄 영수증 및 양쪽 전쪽 대조](../assets/integration_render_repair_20261213/claims/pr-10240/lips-reprint/comparison.json).

## 직접 비교 이미지

- lips native 3쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p003/raw-003.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p003/pdf-003.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p003/review-003.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p003/overlay-003.png)
- lips native 19쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p019/raw-019.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p019/pdf-019.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p019/review-019.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p019/overlay-019.png)
- lips native 24쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p024/raw-024.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p024/pdf-024.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p024/review-024.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p024/overlay-024.png)
- lips native 25쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p025/raw-025.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p025/pdf-025.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p025/review-025.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/native/p025/overlay-025.png)
- lips wasm 3쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p003/raw-003.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p003/pdf-003.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p003/review-003.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p003/overlay-003.png)
- lips wasm 19쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p019/raw-019.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p019/pdf-019.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p019/review-019.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p019/overlay-019.png)
- lips wasm 24쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p024/raw-024.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p024/pdf-024.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p024/review-024.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p024/overlay-024.png)
- lips wasm 25쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p025/raw-025.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p025/pdf-025.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p025/review-025.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips/wasm/p025/overlay-025.png)

## 보호 문서 확인

최종 후보의 Native·fresh WASM 보호 문서 5,264쪽에서 공식 두 자리 표시값 미달과 누락은 각각 0쪽입니다. [전쪽 검증 기록](../assets/integration_render_repair_20261213/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA를 고정해 아래 review·overlay를 함께 표시합니다. 확인한 원 head, 수용 범위, 실제 CI, 메인터너 보정 이유와 개별 전쪽 검토를 연결한 뒤 원 PR에서 Comment 리뷰로 게시합니다.

- lips-reprint native 19쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips-reprint/native/p019/review-019.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips-reprint/native/p019/overlay-019.png)
- lips-reprint native 24쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips-reprint/native/p024/review-024.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips-reprint/native/p024/overlay-024.png)
- lips-reprint native 25쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10240/lips-reprint/native/p025/review-025.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10240/lips-reprint/native/p025/overlay-025.png)
