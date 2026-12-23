# PR #10721 리뷰 — 외부 HTML 붙여넣기 글자색 정합

## 최종 판정

**승인.** 개별 주장과 관련 편집 경계의 로컬 필수 검증을 완료했다. 전체 nextest 15,941건과 fmt·Native/WASM Clippy·workspace build/Clippy 및 suite/tier 검사 모두 통과했다. 통합 code head의 CI와 trailing head 검사 성공 후 병합한다.

## 접수 및 검토

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10721](https://github.com/edwardkim/rhwp/pull/10721) / kunner / devel |
| 원 head | `4d83f395ab394449883adac29afb9a43a38926ab` |
| 기준 devel·체리픽 | `d480ff322e371b579ef9feec6a57df2887f316d5` / `7a54264399` |
| 검토 제품·테스트 소스 | `5cdb896fdd85544c712d00372b253df9647da08c` |
| 관련 이슈 | [#10720](https://github.com/edwardkim/rhwp/issues/10720) (Closes 범위) |
| reviewer | jangster77 지정 확인, 개별 및 누적 충돌 없음 |

외부 HTML 붙여넣기 경로에서 흰 종이에서 읽기 어려운 무채색과 어두운 배경 지정을 제거하고 유채색과 어두운 표 칸의 밝은 글자를 유지한다. 문서 모델의 복사·붙여넣기와 평문 경로는 기존 코드로 유지된다.

`paste-invisible-text-color`에서 다크 화면 기본 흰 글씨 및 배경 제거, 빨강 보존을 확인했다. 기존 평문·HwpJSON·클립보드 우선순위 E2E도 통과했다. 별도 실제 브라우저 검증에서 본문 흰색·빨간색, 어두운 칸의 흰색·밝은 칸의 검정색을 각각 HWP와 HWPX로 두 번 저장·재열기해 모두 일치함을 확인했다. Safari 실기 확인은 하지 않았다. [반복 저장 결과](../assets/issues-oldest-batch27-20261224/browser/paste-save-repeat.txt). [실제 fresh WASM E2E 기록](../assets/issues-oldest-batch27-20261224/browser/paste-invisible-text-color.txt).

## 시각 및 공통 검증

Studio 인터랙션 또는 SDK 경로 변경으로 기존 문서 조판·렌더링 코드는 그대로이며 해당 경계의 실제 브라우저 검증을 사용했다. 별도 PDF·Visual Sweep 수치는 해당하지 않는다.

공통 frontend unit 3,061건 통과·2건 skip, SDK 40건 및 binding 7건 통과, 타입 검사 및 fresh WASM 공급 Studio 빌드 통과. [공통 근거](../assets/issues-oldest-batch27-20261224/README.md) · [최종 로컬 검증](../assets/issues-oldest-batch27-20261224/local-validation.json). 원 PR 최종 head에 대한 원격 CI 기록과 통합 후보 검증을 구분하며 통합 PR의 정확한 code head·CI는 채번 및 실행 후 기록한다.

## Merge 후 contributor PR comment 계획

통합 merge SHA에 고정한 원 PR별 검토 문서, 실제 E2E 결과를 존댓말로 안내하고 관련 이슈 #10720의 해결 근거 댓글과 원 PR 종료를 확인한다. 통합 CI의 실제 run URL과 최종 병합 SHA를 게시한 뒤 API 재조회한다.

## 통합 CI

[통합 PR #10735](https://github.com/edwardkim/rhwp/pull/10735)의 code head `c5efd548cddd37dcd3886ea434363162fa87ef67`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51433958809)·[Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51433958393)·[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51433958524) 및 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51438525846) 모두 성공했다. 성공 33개, skip 7개, neutral 1개, 실패 0개. [통합 검토](pr_10735_review.md). trailing head의 실제 fast-pass 확인 후 병합한다.
