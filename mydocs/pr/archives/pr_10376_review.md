# PR #10376 리뷰 — 재생 비용과 문단 가져오기 통합

**승인.** 두 원 PR의 검토 결과를 반영했다.

| 원 PR | 판정 | 검토 문서 |
| --- | --- | --- |
| #10366 | 승인 | [재생 비용](pr_10366_review.md) |
| #10369 | 메인터너 보정 후 수용 가능 | [문단 가져오기와 주석 번호](pr_10369_review.md) |

## 검증과 후속 처리

- 검증 기준 devel `39de0c7a465e065ccd130d130c8f7fa106e7e8f0` · 최종 코드 `2220004e28ccb983ef35d78676e65f5716bb62ae`.
- 최소 글꼴 환경의 전체 회귀 15,238건, Native Skia 4,280건을 통과했다. [검증 기록](../assets/integration_10366_10369_20261215/validation.json)
- 원 PR 주장과 대조군을 최종 코드로 다시 출력해 Native/fresh WASM 합계 50개 쪽·출력 경로의 PNG와 TSV가 새 devel과 일치했다. 보호 문서 24종 5,264개 쪽·경로의 기준 하락과 누락은 없다. [전쪽 대조](../assets/integration_10366_10369_20261215/claim-pages.tsv) · [보호 판정](../assets/integration_10366_10369_20261215/protected-verdict.json)
- 코드 후보 `cc01afc5f920499f130783e2de6313c7f39a9f90`의 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49583230693/job/152698772768)가 성공했다. 문서 기록 head의 fast pass와 병합 상태를 확인한 뒤 병합한다.
- #10262에 검증 근거를 게시하고 종료를 확인한다. 원 PR 두 건에 검토 결과를 남기고 리뷰 요청 정리 후 닫는다.
