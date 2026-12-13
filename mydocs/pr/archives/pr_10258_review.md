# PR #10258 리뷰

## 최종 판정

**승인**

[통합 PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 코드 후보 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/49132380335)와 필요한 원격 검사를 통과했습니다. 문서 기록을 포함한 최신 head의 검사를 확인한 뒤 일반 병합합니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10258](https://github.com/edwardkim/rhwp/pull/10258) · `seo-rii` |
| 원 head | `0624f3050585ab5561483915a6161b96998ea220` |
| 고정 `upstream/devel` | `4c254ee93fe4cd28c96742464eab5288fca3aaaa` |
| 마지막 체리픽 | `b962a7b281f40f7c72fcbd29c3be24a66bb52ab9` |
| 최종 검증 코드 | `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55` |
| 관련 이슈 | 별도 종료 이슈 없음 |
| 원 PR 리뷰어 | `jangster77` |
| 원 head 상태 | 병합 가능 · 게시 검사 40개 조회 |

PR 번호 순서로 누적 체리픽했습니다. [적용 순서 및 최종 검증](../assets/integration_render_repair_20261213/README.md).

## 변경과 검토 범위

배포 TTF 두 종의 `hmtx` 22,538개 전진값을 확인했습니다. 4쪽의 신청자 칸과 서명 영역은 원 PR과 같은 인쇄본으로 Native와 fresh WASM을 각각 다시 비교했습니다.

## 검증 입력

- `tests/fixtures/institution-rendering/yongin-culture-application-2026.hwpx`의 4쪽을 확대 판독 대상으로 지정했습니다. 기준 PDF는 `pdf/institution-rendering/yongin-culture-application-2026-hwpx-2024.pdf`이며 SHA-256은 `e851c72c6c03f467888eeb665eaa0c8b9d5afd5e79709c8e453c65572641ef5a`입니다.

기준은 데스크톱 한컴 2020·2024의 `Hancom PDF` Print 인쇄본입니다. Native Skia와 새로 빌드한 WASM Canvas2D에서 96dpi raw 실루엣을 측정했습니다.

| 문서 | 출력 | 총 쪽 | 후보 최저 | 원 PR 동등 조건 하락 |
| --- | --- | ---: | ---: | ---: |
| [gyeonggi](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/native/silhouette.tsv) | native | 4 | 98.42% (4쪽) | 0쪽 |
| [gyeonggi](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/wasm/silhouette.tsv) | wasm | 4 | 98.45% (4쪽) | 0쪽 |

[원 PR 제출값·기준판·최종 후보 전쪽 대조](../assets/integration_render_repair_20261213/claims/pr-10258/page-comparison.json).

제출값과 후보 사이에 차이가 관측된 출력은 원 PR head를 같은 Mac에서 다시 빌드했습니다. 같은 원본·Print PDF·글꼴 공급·96dpi로 비교했습니다. [원 head 전쪽 재측정](../assets/integration_render_repair_20261213/claims/pr-10258/source-head-comparison.json).

## 직접 비교 이미지

- gyeonggi native 4쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/native/p004/raw-004.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/native/p004/pdf-004.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/native/p004/review-004.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/native/p004/overlay-004.png)
- gyeonggi wasm 4쪽 · [raw](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/wasm/p004/raw-004.png) · [한컴 PDF](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/wasm/p004/pdf-004.png) · [review](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/wasm/p004/review-004.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/wasm/p004/overlay-004.png)

## 보호 문서 확인

최종 후보의 Native·fresh WASM 보호 문서 5,264쪽에서 공식 두 자리 표시값 미달과 누락은 각각 0쪽입니다. [전쪽 검증 기록](../assets/integration_render_repair_20261213/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA를 고정해 아래 review·overlay를 함께 표시합니다. 확인한 원 head, 수용 범위, 실제 CI, 메인터너 보정 이유와 개별 전쪽 검토를 연결한 뒤 원 PR에서 Comment 리뷰로 게시합니다.

- gyeonggi wasm 4쪽 · [review](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/wasm/p004/review-004.png) · [overlay](../assets/integration_render_repair_20261213/claims/pr-10258/gyeonggi/wasm/p004/overlay-004.png)
