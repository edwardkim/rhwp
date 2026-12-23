# PR #10731 리뷰 — 셀 내부·외부 테두리 적용 범위

## 최종 판정

**메인터너 보정 후 수용 가능 — #10726 해결 범위의 로컬 검증 완료.** 전체 nextest 15,941건과 fmt·Native/WASM Clippy·workspace build/Clippy 및 suite/tier 검사 모두 통과했다. 통합 code head의 CI와 trailing head 검사 성공 후 병합한다.

## 접수 및 검토

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10731](https://github.com/edwardkim/rhwp/pull/10731) / anthem82 / devel |
| 원 head | `bed492153b765f14368ddd454eb680377850a12c` |
| 기준 devel·체리픽 | `d480ff322e371b579ef9feec6a57df2887f316d5` / `fb3632deba` |
| 검토 제품·테스트 소스 | `5cdb896fdd85544c712d00372b253df9647da08c` |
| 관련 이슈 | [#10726](https://github.com/edwardkim/rhwp/issues/10726) (Closes 범위) |
| reviewer | jangster77 지정 확인, 개별 및 누적 충돌 없음 |

범위 안쪽과 바깥쪽 선을 셀마다 계산하는 원 기여의 수정은 유효하다. 다만 방향 단추의 선택 방식에 따라 기존 왼쪽 단추에서 오른쪽 변경 mask도 전달되는 반례를 확인했다.

`5f815aeb5e`에서 방향별 명시 선택 상태를 유지하고 내부/외부 mask를 합성할 때 원래 방향의 mask만 보낸다. 원 코드에서 실패한 실제 요청 단언을 추가했다. 공유 변 동기화는 코어의 기존 계약을 유지하며 본문 표·중첩 표·실행취소·단일 셀/모든 셀 및 방향별 전달 mask E2E가 통과했다. [실제 fresh WASM E2E 기록](../assets/issues-oldest-batch27-20261224/browser/cell-border-inside.txt).

## 시각 및 공통 검증

Studio 인터랙션 또는 SDK 경로 변경으로 기존 문서 조판·렌더링 코드는 그대로이며 해당 경계의 실제 브라우저 검증을 사용했다. 별도 PDF·Visual Sweep 수치는 해당하지 않는다.

공통 frontend unit 3,061건 통과·2건 skip, SDK 40건 및 binding 7건 통과, 타입 검사 및 fresh WASM 공급 Studio 빌드 통과. [공통 근거](../assets/issues-oldest-batch27-20261224/README.md) · [최종 로컬 검증](../assets/issues-oldest-batch27-20261224/local-validation.json). 원 PR 최종 head에 대한 원격 CI 기록과 통합 후보 검증을 구분하며 통합 PR의 정확한 code head·CI는 채번 및 실행 후 기록한다.

## Merge 후 contributor PR comment 계획

통합 merge SHA에 고정한 원 PR별 검토 문서, 실제 E2E 결과를 존댓말로 안내하고 관련 이슈 #10726의 해결 근거 댓글과 원 PR 종료를 확인한다. 통합 CI의 실제 run URL과 최종 병합 SHA를 게시한 뒤 API 재조회한다.
추가 보정은 [별도 분석](../../tech/investigations/issue10726/maintainer-review.md)에 연결한다.

## 통합 CI

[통합 PR #10735](https://github.com/edwardkim/rhwp/pull/10735)의 code head `c5efd548cddd37dcd3886ea434363162fa87ef67`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51433958809)·[Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51433958393)·[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51433958524) 및 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51438525846) 모두 성공했다. 성공 33개, skip 7개, neutral 1개, 실패 0개. [통합 검토](pr_10735_review.md). trailing head의 실제 fast-pass 확인 후 병합한다.
