# PR #9742 검토 — 이전 Canvas 측정 요청 거절

## 최종 판정

**승인.** Chrome과 WebKit에서 이전 세대의 글자 폭 응답을 거절하고 최신 응답만 반영했다. HWP와 HWPX 각각 두 번 저장한 뒤에도 본문과 첫 쪽 SVG가 보존됐다.

[통합 검증 기록](../assets/turbobit-20261202/validation.json) · [보호문서 전쪽 비교](../assets/turbobit-20261202/protected-comparison.tsv)

| 항목 | 확인값 |
| --- | --- |
| 작성자 · 원 PR | turbobit · [#9742](https://github.com/edwardkim/rhwp/pull/9742) |
| 관련 이슈 | [#9694](https://github.com/edwardkim/rhwp/issues/9694) |
| 원 head | `717dc1b82f21e0e6b97c22eac591890d862f3fe9` |
| 통합 기준 · 검증 후보 | `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a` · `b12c034fd2672ab42ad126d146db52b31b2045f1` |
| 검토 커밋 | 원 PR 체리픽 `92bb90636c` |
| 원 PR 접수 상태 | Open · 대상 `devel` · reviewer `jangster77` · [Build & Test 통과](https://github.com/edwardkim/rhwp/actions/runs/46736975184/job/142983195306) |

## 검증 입력과 결과

빈 문서에 `가😀🫠`를 넣어 실제 브라우저 측정 대상 두 글자를 만들었다. 같은 문서 객체에서 이전에 발급한 요청에 37px의 응답을 보내고, 이어서 새 요청에 `CanvasRenderingContext2D.measureText`로 읽은 너비를 보냈다. 기준은 이전 응답을 수락해 두 글자의 너비를 각각 2,775 HWPUNIT으로 적용하고 최신 응답에 `ContextMismatch`를 반환했다. 후보에서는 이전 응답을 거절한 뒤 최신 응답을 수락했다. 실제 글꼴 판단 기록의 너비도 브라우저 실측값과 일치했다.

| 브라우저 | 전환 | 기준 요청 번호 | 후보 요청 번호 | 후보가 적용한 😀 · 🫠의 실측 너비(px) |
| --- | --- | --- | --- | --- |
| Chrome/158.0.8127.89 | 글꼴 세대 9 → 10 → 9 | 1 → 1 | 1 → 3 | 17 · 17 |
| Chrome/158.0.8127.89 | 빈 문서 재생성 | 1 → 1 | 1 → 2 | 17 · 17 |
| WebKit 26.5 | 글꼴 세대 9 → 10 → 9 | 1 → 1 | 1 → 3 | 18 · 18 |
| WebKit 26.5 | 빈 문서 재생성 | 1 → 1 | 1 → 2 | 18 · 18 |

요청 번호는 문서 객체가 소유하며 JavaScript의 안전 정수 최댓값에서 다음 발급을 거절한다. 기존 객체에 새 바이트를 읽어들이는 Rust 호출은 `tests/cases/issue_9694_canvas_metric_ticket.rs`에서 같은 HWPX를 다시 열어 확인한다. 브라우저는 같은 객체의 글꼴 세대 전환과 빈 문서 재생성을 검증했다. [원 PR 검토 의견](https://github.com/edwardkim/rhwp/pull/9742#pullrequestreview-6151061561)

두 브라우저에서 보충 측정을 끈 일반 화면 SVG, 인쇄 SVG 및 Canvas 픽셀 해시는 각각 기준과 후보가 같았다. HWP와 HWPX는 각각 저장·재열기·재저장·재열기 후 본문과 첫 쪽 SVG를 보존했다. 원 PR의 검증 기준은 실제 측정 요청과 응답, 일반 출력의 동일성이며 원 PR은 Visual Sweep TSV를 제출하지 않았다.

| 기준 · 이전 37px 응답 적용 | 통합 후보 · 현재 실측 응답 적용 |
| --- | --- |
| ![기준에서 이전 응답을 적용한 Chrome Canvas](../assets/turbobit-20261202/browser-api/9742/base-chrome.png) | ![후보가 최신 응답을 적용한 Chrome Canvas](../assets/turbobit-20261202/browser-api/9742/candidate-chrome.png) |

브라우저별 요청 번호, 글자 너비, 저장 왕복 결과 및 빌드 해시를 남겼다. 병합 후 원 PR에 이 결과와 양쪽 Canvas 이미지를 연결한다. [실행 기록](../assets/turbobit-20261202/browser-api/9742/browser-results.json)

macOS 최소 글꼴 환경에서 `release-test` 집중 검사 15건이 모두 통과했다(nextest `03cc36b1-e59d-43b1-b614-0a588ba2dd97`). 이 PR의 공개 Rust API 검사 1건이 포함됐다. 해당 검사만 재현하려면 `node scripts/run-rust-test.mjs issue_9694_canvas_metric_ticket -- --cargo-profile release-test`를 실행한다. [검사 소스](../../../tests/cases/issue_9694_canvas_metric_ticket.rs)

## Merge 후 contributor PR comment 계획

- [원 PR](https://github.com/edwardkim/rhwp/pull/9742)에 감사 인사와 통합 PR·실제 merge SHA·최종 CI 링크, [관련 이슈](https://github.com/edwardkim/rhwp/issues/9694)의 처리 상태를 한국어 존댓말로 남긴다. 글꼴 세대 전환 시 요청 번호 1 → 3, 빈 문서 재생성 시 1 → 2를 확인했다. 기준은 37px의 지연 응답을 적용했고 후보는 이를 거절한 뒤 새 실측값인 Chrome 17px, WebKit 18px를 적용했다. 첫 쪽 일반 화면·인쇄 및 HWP/HWPX 두 차례 저장 확인 결과도 함께 전한다.
- 원 PR에서 확인한 동작에 대응하는 [브라우저 결과](../assets/turbobit-20261202/browser-api/9742/browser-results.json), [기준 PNG](../assets/turbobit-20261202/browser-api/9742/base-chrome.png), [후보 PNG](../assets/turbobit-20261202/browser-api/9742/candidate-chrome.png)를 사용한다. 게시 전에 merge SHA의 두 PNG 응답을 내려받아 기록된 SHA-256과 대조하고, 코멘트에 두 이미지를 직접 표시한다.
- `--body-file`로 게시한 뒤 GitHub API 본문과 이미지 표시를 확인한다. [병합 후 절차 7.4](../../manual/pr_review/post_merge.md#74-contributor-pr-comment)
