# PR #10730 리뷰 — 셀 테두리 굵기 선택 범위 확대

## 최종 판정

**승인.** 개별 주장과 관련 편집 경계의 로컬 필수 검증을 완료했다. 전체 nextest 15,941건과 fmt·Native/WASM Clippy·workspace build/Clippy 및 suite/tier 검사 모두 통과했다. 통합 code head의 CI와 trailing head 검사 성공 후 병합한다.

## 접수 및 검토

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10730](https://github.com/edwardkim/rhwp/pull/10730) / anthem82 / devel |
| 원 head | `4585cee0311270c21ed7d62f5b3b111c24038ff0` |
| 기준 devel·체리픽 | `d480ff322e371b579ef9feec6a57df2887f316d5` / `15b05e2397` |
| 검토 제품·테스트 소스 | `5cdb896fdd85544c712d00372b253df9647da08c` |
| 관련 이슈 | [#10725](https://github.com/edwardkim/rhwp/issues/10725) (Closes 범위) |
| reviewer | jangster77 지정 확인, 개별 및 누적 충돌 없음 |

두 대화상자가 공통 16개 굵기(0.1~5.0mm)를 사용하며 미리보기만 제한하고 저장하는 굵기 인덱스를 유지한다.

실제 창에서 5.0mm 적용 값 15와 기존 1.5mm 표시를 E2E로 확인했다. 비활성화된 자동 경계선 설정은 원 PR 범위에 포함되지 않는다. [실제 fresh WASM E2E 기록](../assets/issues-oldest-batch27-20261224/browser/table-border-width-list.txt).

## 시각 및 공통 검증

Studio 인터랙션 또는 SDK 경로 변경으로 기존 문서 조판·렌더링 코드는 그대로이며 해당 경계의 실제 브라우저 검증을 사용했다. 별도 PDF·Visual Sweep 수치는 해당하지 않는다.

공통 frontend unit 3,061건 통과·2건 skip, SDK 40건 및 binding 7건 통과, 타입 검사 및 fresh WASM 공급 Studio 빌드 통과. [공통 근거](../assets/issues-oldest-batch27-20261224/README.md) · [최종 로컬 검증](../assets/issues-oldest-batch27-20261224/local-validation.json). 원 PR 최종 head에 대한 원격 CI 기록과 통합 후보 검증을 구분하며 통합 PR의 정확한 code head·CI는 채번 및 실행 후 기록한다.

## Merge 후 contributor PR comment 계획

통합 merge SHA에 고정한 원 PR별 검토 문서, 실제 E2E 결과를 존댓말로 안내하고 관련 이슈 #10725의 해결 근거 댓글과 원 PR 종료를 확인한다. 통합 CI의 실제 run URL과 최종 병합 SHA를 게시한 뒤 API 재조회한다.

## 통합 CI

[통합 PR #10735](https://github.com/edwardkim/rhwp/pull/10735)의 code head `c5efd548cddd37dcd3886ea434363162fa87ef67`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51433958809)·[Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51433958393)·[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51433958524) 및 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51438525846) 모두 성공했다. 성공 33개, skip 7개, neutral 1개, 실패 0개. [통합 검토](pr_10735_review.md). trailing head의 실제 fast-pass 확인 후 병합한다.
