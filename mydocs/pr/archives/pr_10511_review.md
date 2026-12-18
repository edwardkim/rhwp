# PR #10511 Studio 원 PR 2건 통합 검토

## 최종 판정

**승인 — 두 원 PR의 로컬 검증 완료, GitHub 코드 head 검증 완료.**

| 원 PR | 판정 | 검토 문서 |
| --- | --- | --- |
| [#10500](https://github.com/edwardkim/rhwp/pull/10500) | 승인 | [검토](pr_10500_review.md) |
| [#10509](https://github.com/edwardkim/rhwp/pull/10509) | 승인 | [검토](pr_10509_review.md) |

최신 기준 `72546043517bcde8b80e1b3bbbd528a56bd8243a` 위에 번호 순으로 두 원 PR을 충돌 없이 체리픽했다. Studio 코드 `67291610e14caf882f8f91838783ec068212fcff`, 최초 제출 head `b3dee32abe62e2a835a4a0bddbb2ba22c5aa9a88`. 변경은 Studio 파일 10개이고 Rust·조판 경로는 동일하다.

## 실제 로컬 검증

Studio 2,986 passed, 0 failed, 2 skipped, TypeScript 및 production build 통과. 저장 단축키 11, 머리말·꼬리말 Tab 32, 커맨드 팔레트 10, Home/End 23, 머리말·꼬리말 선택 편집 56 assertion 및 찾기·IME E2E 통과. 실제 패키징 Chrome 확장의 viewer/options/print/service worker/content script smoke 성공 및 찾기 창·팔레트 저장 단축키 처리 검증 완료. HWP·HWPX 머리말·꼬리말의 저장 반복 검사 통과. Rust 변경이 없어 기존 새 호스트 WASM의 동일 소스·파일 해시로 검증했다. 단위 및 E2E의 세부 결과는 [검증 기록](../assets/integration-20261218-10500-10509-front/studio-validation.json)에 있다.

원 PR #10509에서 확인한 기존 `ios-fallback-history-issue3415.test.mjs` manifest 미등재는 devel 동일 상태임을 확인했다. 이번 추가 E2E의 manifest 배선은 정확하다. 조판 변경이 없으므로 정본 보호 및 편람 검증 비해당.

## GitHub 검증

코드 head `b3dee32abe62e2a835a4a0bddbb2ba22c5aa9a88`의 40개 검사 중 성공 20, 정책상 생략 19, CodeQL 요약 neutral 1개. 필수 Build & Test 통과. [CI](https://github.com/edwardkim/rhwp/actions/runs/50287122387) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50287122184) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50287122342) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50287122442) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50287122146) · [Print](https://github.com/edwardkim/rhwp/actions/runs/50287122279) · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50291214712). 초기 pull_request_target controller는 job 생성 전 startup_failure였으나 실제 최종 workflow_run controller가 성공하고 exact head CI Impact Policy를 SUCCESS로 게시했다. [정확한 head 검사 기록](../assets/integration-20261218-10500-10509-front/code-ci-final.json).

이 검토 기록과 오늘할일의 문서-only trailing head 검사를 확인한 후 병합하고 원 PR 2건과 관련 이슈 2건에 검토 결과를 게시해 종료한다.
