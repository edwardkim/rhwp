# PR #10246 리뷰

## 최종 판정

**승인**

[통합 PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 코드 후보 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335)와 필요한 원격 검사를 통과했습니다. 문서 기록을 포함한 최신 head의 검사를 확인한 뒤 일반 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10246](https://github.com/edwardkim/rhwp/pull/10246) · `planet6897` |
| 원 head | `7b3b18072f1e610e14355b5773d07c8811b54b05` |
| 고정 `upstream/devel` | `4c254ee93fe4cd28c96742464eab5288fca3aaaa` |
| 마지막 체리픽 | `99f3e0a299fa557523784fe6baa6eda3a69a4e24` |
| 최종 검증 코드 | `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55` |
| 관련 이슈 | [#10233](https://github.com/edwardkim/rhwp/issues/10233) 종료 대상 |
| 원 PR 리뷰어 | `jangster77` |
| 원 head 상태 | 병합 가능 · 게시 검사 39개 조회 |

PR 번호 순서로 누적 체리픽했습니다. [적용 순서 및 최종 검증](../assets/integration_render_repair_20261213/README.md).

## 변경과 검토 범위

결재 표 아래의 여러 줄 본문의 저장 위치가 유지되고 파란 표와 결재 제목이 같은 1쪽에 놓입니다.

## 검증 입력

- `samples/issue10233/approval_header_inline_table.hwpx`의 1쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/issue10233/approval_header_inline_table-2020.pdf`이며 SHA-256은 `12346fbb5e58380629fa81ed19673fc6548363339635013d3c0068b7062da033`입니다.

기준은 데스크톱 한컴 2020·2024의 `Hancom PDF` Print 인쇄본입니다. Native Skia와 새로 빌드한 WASM Canvas2D에서 96dpi raw 실루엣을 측정했습니다.

| 문서 | 출력 | 총 쪽 | 후보 최저 | 원 PR 동등 조건 하락 |
| --- | --- | ---: | ---: | ---: |
| [approval](../assets/integration_render_repair_20261213/claims/pr-10246/approval/native/silhouette.tsv) | native | 1 | 100.00% (1쪽) | 0쪽 |
| [approval](../assets/integration_render_repair_20261213/claims/pr-10246/approval/wasm/silhouette.tsv) | wasm | 1 | 100.00% (1쪽) | 0쪽 |

[원 PR 제출값·기준판·최종 후보 전쪽 대조](../assets/integration_render_repair_20261213/claims/pr-10246/page-comparison.json).

## 직접 비교 이미지

- approval native 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10246/approval/native/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10246/approval/native/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10246/approval/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10246/approval/native/p001/overlay-001.png)
- approval wasm 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10246/approval/wasm/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10246/approval/wasm/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10246/approval/wasm/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10246/approval/wasm/p001/overlay-001.png)

## 보호 문서 확인

최종 후보의 Native·fresh WASM 보호 문서 5,264쪽에서 공식 두 자리 표시값 미달과 누락은 각각 0쪽입니다. [전쪽 검증 기록](../assets/integration_render_repair_20261213/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA를 고정해 아래 review·overlay를 함께 표시합니다. 확인한 원 head, 수용 범위, 실제 CI, 메인터너 보정 이유와 개별 전쪽 검토를 연결한 뒤 원 PR에서 Comment 리뷰로 게시합니다.

- approval native 1쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10246/approval/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10246/approval/native/p001/overlay-001.png)
