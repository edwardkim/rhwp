# PR #10727 리뷰 — 빈 첫 칸 병합의 불필요한 줄 제거

## 최종 판정

**승인.** 개별 주장과 관련 편집 경계의 로컬 필수 검증을 완료했다. 전체 nextest 15,941건과 fmt·Native/WASM Clippy·workspace build/Clippy 및 suite/tier 검사 모두 통과했다. 통합 code head의 CI와 trailing head 검사 성공 후 병합한다.

## 접수 및 검토

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10727](https://github.com/edwardkim/rhwp/pull/10727) / anthem82 / devel |
| 원 head | `f9066b38bc3accce695d51754b6cbd9bc24e5cf6` |
| 기준 devel·체리픽 | `d480ff322e371b579ef9feec6a57df2887f316d5` / `118a5a43b5` |
| 검토 제품·테스트 소스 | `5cdb896fdd85544c712d00372b253df9647da08c` |
| 관련 이슈 | [#10722](https://github.com/edwardkim/rhwp/issues/10722) (Closes 범위) |
| reviewer | jangster77 지정 확인, 개별 및 누적 충돌 없음 |

첫 칸이 단일 빈 문단이고 뒤 칸의 내용이 실제로 이동할 때 빈 첫 문단을 제거한다. 첫 칸에 여러 빈 문단·누름틀 등 제어가 있는 경우 유지한다.

실제 HWP/HWPX 저장·다시 열기 4/4 집중 검증 및 #7515 2/2 통과. 첫 칸 누름틀 보존을 검증하는 테스트만 `5cdb896fdd`에 추가했다. 추가 제품 코드 보정은 필요하지 않았다. [실제 fresh WASM E2E 기록](../assets/issues-oldest-batch27-20261224/browser/undo-contracts.txt).

## 시각 및 공통 검증

실제 편집 후 HWP·HWPX 저장본을 MCP 한컴 2024 데스크톱 13.0.0.4225 Hancom PDF Print로 전체 출력했다. Native와 fresh WASM 각각 8개 문서 전체 1쪽으로 100.00%를 확인했다. 원 PR에 이 문서의 페이지별 TSV는 없었으며 한컴 2022 환경의 병합 동작 표를 비교했다. 새 공식 2024 Print와 실제 편집 모델을 검증했다. [전쪽 비교](../assets/issues-oldest-batch27-20261224/visual-comparison.tsv) · [입력·인쇄본 해시](../assets/issues-oldest-batch27-20261224/input-identity.json).

![Native 실제 출력](../assets/issues-oldest-batch27-20261224/10722/merge-empty-primary-hwp/native/candidate/review_001.png)

![fresh WASM 실제 출력](../assets/issues-oldest-batch27-20261224/10722/merge-empty-primary-hwp/wasm/candidate/review_001.png)

공통 frontend unit 3,061건 통과·2건 skip, SDK 40건 및 binding 7건 통과, 타입 검사 및 fresh WASM 공급 Studio 빌드 통과. [공통 근거](../assets/issues-oldest-batch27-20261224/README.md) · [최종 로컬 검증](../assets/issues-oldest-batch27-20261224/local-validation.json). 원 PR 최종 head에 대한 원격 CI 기록과 통합 후보 검증을 구분하며 통합 PR의 정확한 code head·CI는 채번 및 실행 후 기록한다.

## Merge 후 contributor PR comment 계획

통합 merge SHA에 고정한 원 PR별 검토 문서, 실제 E2E 결과 및 Native/fresh WASM 전쪽 TSV와 review 이미지를 존댓말로 안내하고 관련 이슈 #10722의 해결 근거 댓글과 원 PR 종료를 확인한다. 통합 CI의 실제 run URL과 최종 병합 SHA를 게시한 뒤 API 재조회한다.

## 통합 CI

[통합 PR #10735](https://github.com/edwardkim/rhwp/pull/10735)의 code head `c5efd548cddd37dcd3886ea434363162fa87ef67`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51433958809)·[Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51433958393)·[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51433958524) 및 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51438525846) 모두 성공했다. 성공 33개, skip 7개, neutral 1개, 실패 0개. [통합 검토](pr_10735_review.md). trailing head의 실제 fast-pass 확인 후 병합한다.
