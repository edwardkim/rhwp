# PR #10265 리뷰

## 최종 판정

**메인터너 보정 후 수용 가능 — #10263 해결 범위의 로컬 검증 완료.**

[통합 PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 코드 후보 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335)와 필요한 원격 검사를 통과했습니다. 문서 기록을 포함한 최신 head의 검사를 확인한 뒤 일반 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10265](https://github.com/edwardkim/rhwp/pull/10265) · `planet6897` |
| 원 head | `3c82a265ed338fdbf4d733a25fd07e77afd483af` |
| 고정 `upstream/devel` | `4c254ee93fe4cd28c96742464eab5288fca3aaaa` |
| 마지막 체리픽 | `eb066e510fcaca4003c32868b89af53de20be651` |
| 최종 검증 코드 | `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55` |
| 관련 이슈 | [#10263](https://github.com/edwardkim/rhwp/issues/10263) 종료 대상 |
| 원 PR 리뷰어 | `jangster77` |
| 원 head 상태 | 병합 가능 · 게시 검사 39개 조회 |

PR 번호 순서로 누적 체리픽했습니다. [적용 순서 및 최종 검증](../assets/integration_render_repair_20261213/README.md).

## 변경과 검토 범위

1쪽 제목 표가 어울림 머리 표 아래에 놓이는지 확인했습니다. 다음 단으로 이어지는 표의 전체 쪽수와 내용도 독립 인쇄본에 맞춰 검사했습니다.

## 검증 입력

- `samples/issue10263/press_release_square_header_title_table.hwp`의 1쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/issue10263/press_release_square_header_title_table-2024.pdf`이며 SHA-256은 `aae4aa406b2b9435a1526833146b4f0ded1499478d65cd1eac3883f7dd1da420`입니다.

기준은 데스크톱 한컴 2020·2024의 `Hancom PDF` Print 인쇄본입니다. Native Skia와 새로 빌드한 WASM Canvas2D에서 96dpi raw 실루엣을 측정했습니다.

| 문서 | 출력 | 총 쪽 | 후보 최저 | 원 PR 동등 조건 하락 |
| --- | --- | ---: | ---: | ---: |
| [square-press](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/native/silhouette.tsv) | native | 3 | 99.37% (1쪽) | 0쪽 |
| [square-press](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/wasm/silhouette.tsv) | wasm | 3 | 99.37% (1쪽) | 0쪽 |

[원 PR 제출값·기준판·최종 후보 전쪽 대조](../assets/integration_render_repair_20261213/claims/pr-10265/page-comparison.json).

## 메인터너 보정

큰 선언 높이에 바깥 여백을 더할 때 정수 범위를 넘을 수 있어 `b5903bcfcc`에서 포화 덧셈을 사용했습니다. 일반 높이에서의 조판과 신규 회귀를 같은 최종 후보에서 다시 확인했습니다.

## 직접 비교 이미지

- square-press native 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/native/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/native/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/native/p001/overlay-001.png)
- square-press wasm 1쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/wasm/p001/raw-001.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/wasm/p001/pdf-001.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/wasm/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/wasm/p001/overlay-001.png)

## 보호 문서 확인

최종 후보의 Native·fresh WASM 보호 문서 5,264쪽에서 공식 두 자리 표시값 미달과 누락은 각각 0쪽입니다. [전쪽 검증 기록](../assets/integration_render_repair_20261213/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA를 고정해 아래 review·overlay를 함께 표시합니다. 확인한 원 head, 수용 범위, 실제 CI, 메인터너 보정 이유와 개별 전쪽 검토를 연결한 뒤 원 PR에서 Comment 리뷰로 게시합니다.

- square-press native 1쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/native/p001/review-001.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10265/square-press/native/p001/overlay-001.png)
