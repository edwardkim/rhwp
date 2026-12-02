# PR #9746 검토 — 본문과 중첩 셀 그림의 잠금 보존

## 최종 판정

**메인터너 보정 후 승인.** 개체 목록의 잠금 상태가 본문과 표 안 그림의 실제 속성과 일치했다. 중첩 속성에 같은 이름의 키가 있어도 최상위 잠금 상태를 보존했다.

[통합 검증 기록](../assets/turbobit-20261202/validation.json) · [보호문서 전쪽 비교](../assets/turbobit-20261202/protected-comparison.tsv)

| 항목 | 확인값 |
| --- | --- |
| 작성자 · 원 PR | turbobit · [#9746](https://github.com/edwardkim/rhwp/pull/9746) |
| 관련 이슈 | [#9667](https://github.com/edwardkim/rhwp/issues/9667) |
| 원 head | `f311e48a3496d7362c3d460bfb305f35d97b81d5` |
| 통합 기준 · 검증 후보 | `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a` · `b12c034fd2672ab42ad126d146db52b31b2045f1` |
| 검토 커밋 | 원 PR 체리픽 `3929deaff6`, 메인터너 보정 `4fbd612858` |
| 원 PR 접수 상태 | Open · 대상 `devel` · reviewer `jangster77` · [Build & Test 통과](https://github.com/edwardkim/rhwp/actions/runs/46770557948/job/143098791020) |

## 검증 입력과 메인터너 보정

1×1 PNG 한 개를 본문에 삽입하고, 1×1 외부 표 안의 1×2 중첩 표 양쪽 셀에도 같은 이미지를 삽입했다. 본문·왼쪽 셀·오른쪽 셀의 폭은 각각 2,500·2,300·2,100 HWPUNIT으로 구분했다. 본문은 `setControlLock`, 왼쪽 셀은 `setCellPicturePropertiesByPath`로 잠갔다. 기준은 본문만 잠겼고 HWPX 저장 후에는 그 잠금도 풀렸다.

원 PR은 HWP 개체 잠금 비트와 HWPX 그림의 잠금 속성을 함께 반영했다. 그러나 `{"metadata":{"locked":true},"locked":false}`를 셀 그림에 전달하면 중첩 키를 먼저 읽어 잠금 해제가 잠금으로 처리됐다. 메인터너 보정은 최상위 불리언을 읽도록 했다. 중첩 키만 전달한 경우와 중첩 값이 최상위 값에 반대인 경우를 잠금·해제 양방향으로 확인했다. [원 PR 검토 의견](https://github.com/edwardkim/rhwp/pull/9746#pullrequestreview-6151061999)

| 호출 또는 재열기 | 기준 개체 잠금(본문·왼쪽·오른쪽) | 후보 개체 잠금(본문·왼쪽·오른쪽) |
| --- | --- | --- |
| 본문과 왼쪽 셀을 잠근 직후 | 1 · 0 · 0 | 1 · 1 · 0 |
| 잠긴 상태로 HWPX 저장 후 재열기 | 0 · 0 · 0 | 1 · 1 · 0 |
| 두 대상의 잠금 해제 후 재저장 | 0 · 0 · 0 | 0 · 0 · 0 |

Chrome과 WebKit에서 각각 20단계의 개체 목록과 경로 지정 속성을 읽었다. HWP→HWP, HWP→HWPX, HWPX→HWP, HWPX→HWPX로 두 차례 저장해 다시 열었을 때 본문·왼쪽 셀의 잠금과 오른쪽 셀의 해제 상태가 유지됐다. 잠금 해제 후 같은 네 경로에서도 세 그림 모두 해제 상태였다. 모든 단계에서 세 그림의 폭과 PNG 바이트가 보존됐고, 잠금 전후 첫 쪽 SVG 해시도 같았다. PNG SHA-256은 `a5b61ea54391bb7ceb3202e1d9ff974259f21efad60c1f60434ada1b2c1669b5`이다.

원 PR의 판정 대상은 저장·재열기에서의 편집 속성이다. 원 PR은 Visual Sweep TSV를 제출하지 않았으며, 검토에는 같은 그림의 개체 목록·주소별 속성과 저장본을 직접 사용했다. 병합 후 원 PR에 저장 형식별 검증과 메인터너 보정 근거를 남긴다. [전체 단계와 빌드 해시](../assets/turbobit-20261202/browser-api/9746/browser-results.json)

| 기준 · 잠금 속성 읽기 | 후보 · 같은 문서와 같은 호출 |
| --- | --- |
| ![기준에서 두 차례 HWPX 저장 뒤 사라진 본문·왼쪽 셀 잠금](../assets/turbobit-20261202/browser-api/9746/base-chrome.png) | ![후보에서 두 차례 HWPX 저장 뒤 유지된 본문·왼쪽 셀 잠금](../assets/turbobit-20261202/browser-api/9746/candidate-chrome.png) |

두 그림은 실제 WASM 공개 API의 응답을 Chrome 기본 JSON 뷰어에서 캡처했다. 각 배열은 본문·중첩 표 왼쪽·오른쪽 순이다. `locked-hwpx-hwpx` 행은 두 번 저장하고 재열었을 때 세 개체의 상태를 보여 준다.

macOS 최소 글꼴 환경에서 `release-test` 집중 검사 15건이 모두 통과했다(nextest `03cc36b1-e59d-43b1-b614-0a588ba2dd97`). 이 PR의 공개 Rust API 검사 1건이 포함됐다. 해당 검사만 재현하려면 `node scripts/run-rust-test.mjs issue_9667_picture_lock -- --cargo-profile release-test`를 실행한다. [검사 소스](../../../tests/cases/issue_9667_picture_lock.rs)

## Merge 후 contributor PR comment 계획

- [원 PR](https://github.com/edwardkim/rhwp/pull/9746)에 감사 인사와 통합 PR·실제 merge SHA·최종 CI 링크, [관련 이슈](https://github.com/edwardkim/rhwp/issues/9667)의 처리 상태를 한국어 존댓말로 남긴다. 원 기여가 본문과 중첩 셀의 그림 잠금을 HWP 및 HWPX 저장에 반영한 점을 먼저 설명한다. 두 번 HWPX 저장 뒤 본문·왼쪽·오른쪽 잠금이 기준 [0, 0, 0]에서 후보 [1, 1, 0]이 됐고, 두 브라우저 각각 20단계에서 그림 바이트와 폭을 보존했다. 최상위 키와 다른 중첩 키의 우선순위를 수정한 메인터너 보정과 반례를 덧붙인다.
- 원 PR에서 확인한 동작에 대응하는 [브라우저 결과](../assets/turbobit-20261202/browser-api/9746/browser-results.json), [기준 PNG](../assets/turbobit-20261202/browser-api/9746/base-chrome.png), [후보 PNG](../assets/turbobit-20261202/browser-api/9746/candidate-chrome.png)를 사용한다. 게시 전에 merge SHA의 두 PNG 응답을 내려받아 기록된 SHA-256과 대조하고, 코멘트에 두 이미지를 직접 표시한다.
- `--body-file`로 게시한 뒤 GitHub API 본문과 이미지 표시를 확인한다. [병합 후 절차 7.4](../../manual/pr_review/post_merge.md#74-contributor-pr-comment)
