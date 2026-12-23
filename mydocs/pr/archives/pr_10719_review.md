# PR #10719 리뷰 — Studio 초기화 실패의 원인 전달

## 최종 판정

**승인.** 개별 주장과 관련 편집 경계의 로컬 필수 검증을 완료했다. 전체 nextest 15,941건과 fmt·Native/WASM Clippy·workspace build/Clippy 및 suite/tier 검사 모두 통과했다. 통합 code head의 CI와 trailing head 검사 성공 후 병합한다.

## 접수 및 검토

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10719](https://github.com/edwardkim/rhwp/pull/10719) / kunner / devel |
| 원 head | `3699c1ae114c57e63f4fe03b435d445b406ceb37` |
| 기준 devel·체리픽 | `d480ff322e371b579ef9feec6a57df2887f316d5` / `5135c227e1` |
| 검토 제품·테스트 소스 | `5cdb896fdd85544c712d00372b253df9647da08c` |
| 관련 이슈 | [#10718](https://github.com/edwardkim/rhwp/issues/10718) (Closes 범위) |
| reviewer | jangster77 지정 확인, 개별 및 누적 충돌 없음 |

초기화 실패 시 `ready()`가 `STUDIO_INIT_FAILED`와 실제 원인을 전달하고, SDK가 같은 실패를 재시도하지 않으며 실패한 iframe을 제거한다. 기존 성공 경로와 legacy request/response 계약을 유지한다.

`embed-init-failure`에서 실패 코드·원인 `Failed to fetch`·iframe 0개를 확인했다. `embed-transport`, SDK 40건 및 binding 계약 7건도 통과했다. [실제 fresh WASM E2E 기록](../assets/issues-oldest-batch27-20261224/browser/embed-init-failure.txt).

## 시각 및 공통 검증

Studio 인터랙션 또는 SDK 경로 변경으로 기존 문서 조판·렌더링 코드는 그대로이며 해당 경계의 실제 브라우저 검증을 사용했다. 별도 PDF·Visual Sweep 수치는 해당하지 않는다.

공통 frontend unit 3,061건 통과·2건 skip, SDK 40건 및 binding 7건 통과, 타입 검사 및 fresh WASM 공급 Studio 빌드 통과. [공통 근거](../assets/issues-oldest-batch27-20261224/README.md) · [최종 로컬 검증](../assets/issues-oldest-batch27-20261224/local-validation.json). 원 PR 최종 head에 대한 원격 CI 기록과 통합 후보 검증을 구분하며 통합 PR의 정확한 code head·CI는 채번 및 실행 후 기록한다.

## Merge 후 contributor PR comment 계획

통합 merge SHA에 고정한 원 PR별 검토 문서, 실제 E2E 결과를 존댓말로 안내하고 관련 이슈 #10718의 해결 근거 댓글과 원 PR 종료를 확인한다. 통합 CI의 실제 run URL과 최종 병합 SHA를 게시한 뒤 API 재조회한다.

## 통합 CI

[통합 PR #10735](https://github.com/edwardkim/rhwp/pull/10735)의 code head `c5efd548cddd37dcd3886ea434363162fa87ef67`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51433958809)·[Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51433958393)·[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51433958524) 및 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51438525846) 모두 성공했다. 성공 33개, skip 7개, neutral 1개, 실패 0개. [통합 검토](pr_10735_review.md). trailing head의 실제 fast-pass 확인 후 병합한다.
