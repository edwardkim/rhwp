# PR #9757 검토 — 공개 뷰어에서 스크롤·확대에 맞는 쪽 예약

## 최종 판정

**메인터너 보정 후 승인.** 32쪽 문서에서 스크롤 위치를 바꾼 1,000회 모두 목표 쪽을 선택했다. 높이를 처음 받기 전의 첫 쪽 렌더 예약과 쪽 사이 공백도 검사했다.

[통합 검증 기록](../assets/turbobit-20261202/validation.json) · [보호문서 전쪽 비교](../assets/turbobit-20261202/protected-comparison.tsv)

| 항목 | 확인값 |
| --- | --- |
| 작성자 · 원 PR | turbobit · [#9757](https://github.com/edwardkim/rhwp/pull/9757) |
| 관련 이슈 | [#9755](https://github.com/edwardkim/rhwp/issues/9755) |
| 원 head | `061f9213c35d5faf1e07f208d4e03152e0a38dea` |
| 통합 기준 · 검증 후보 | `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a` · `b12c034fd2672ab42ad126d146db52b31b2045f1` |
| 검토 커밋 | 원 PR 체리픽 `9b84d07d75 · cc6962e1a1`, 메인터너 보정 `750e24971b` |
| 원 PR 접수 상태 | Open · 대상 `devel` · reviewer `jangster77` · [Build & Test 통과](https://github.com/edwardkim/rhwp/actions/runs/46812032503/job/143238513173) |

## 검증 입력과 메인터너 보정

`HwpDocument`에서 세로 첫 쪽과 가로 둘째 쪽을 만들고, HWP와 HWPX로 저장해 `HwpViewer`에 다시 열었다. 기준은 둘째 쪽에 스크롤해도 첫 쪽을 반환했다. 통합 후보는 문서별 쪽 높이를 읽고 확대 배율을 다음 뷰포트 갱신에 전달한다. 아래 인덱스는 0부터 시작한다.

| 뷰포트 | 기준 | 후보 |
| --- | --- | --- |
| 둘째 쪽 안, 배율 1 | [0] | [1] |
| 두 쪽 사이 10px 공백 / 마지막 쪽 아래 | [0] / [0] | [] / [] |
| 배율 2에서 같은 CSS 위치 / 둘째 쪽으로 두 배 이동 | [0] / [0] | [0] / [1] |
| 이어서 배율 0 전달 | [0] | [1] |

Chrome과 WebKit에서 두 저장 형식에 같은 결과를 확인했다. 32쪽 입력에서 서로 떨어진 쪽으로 1,000회 이동했을 때 목표 쪽을 올바르게 표시한 횟수는 기준 31회에서 후보 1,000회로 늘었다. 후보의 최대 대기 작업은 5개였다. 원 PR의 10,000쪽 검사는 스케줄러 단독 측정이다. 여기서는 브라우저에 올린 32쪽의 공개 뷰어를 사용했다. 각 쪽의 스크롤 전후 SVG 및 같은 쪽의 기준·후보 SVG 해시가 일치했다.

원 PR에서 Rust의 `RenderScheduler::new(2)`를 직접 쓰면 높이를 처음 공급하기 전에 표시 쪽과 대기 작업이 비었다. 메인터너 보정으로 최초 높이 등록까지 첫 쪽 표시와 인접 쪽 예약을 유지했다. 공개 API 회귀는 첫 뷰포트에서 표시 [0]·대기 2건, 높이 등록 뒤 쪽 사이 공백에서 표시·대기 0건, 빈 문서에서 0건을 검사한다. [원 PR 검토 의견](https://github.com/edwardkim/rhwp/pull/9757#pullrequestreview-6151062505) · [회귀 검사](../../../tests/cases/viewer_visible_pages.rs)

| 기준 · 둘째 쪽 위치에서 선택된 첫 쪽 | 후보 · 같은 위치에서 선택된 둘째 쪽 |
| --- | --- |
| ![기준이 반환한 첫 쪽의 화면 SVG를 Chrome에서 표시](../assets/turbobit-20261202/browser-api/9757/base-chrome.png) | ![후보가 반환한 둘째 쪽의 화면 SVG를 Chrome에서 표시](../assets/turbobit-20261202/browser-api/9757/candidate-chrome.png) |

이미지는 뷰어가 반환한 쪽의 화면 SVG를 Chrome에서 PNG로 표시한 결과다. 원 PR은 표시할 쪽과 대기 작업을 검사했으며 Visual Sweep TSV를 제출하지 않았다. 병합 후 원 PR에 스크롤 검증 결과와 두 이미지를 연결한다. [브라우저 측정과 빌드 해시](../assets/turbobit-20261202/browser-api/9757/browser-results.json)

macOS 최소 글꼴 환경에서 `release-test` 집중 검사 15건이 모두 통과했다(nextest `03cc36b1-e59d-43b1-b614-0a588ba2dd97`). 이 PR의 공개 Rust API 검사 4건이 포함됐다. 해당 검사만 재현하려면 `node scripts/run-rust-test.mjs viewer_visible_pages -- --cargo-profile release-test`를 실행한다. [검사 소스](../../../tests/cases/viewer_visible_pages.rs)

## Merge 후 contributor PR comment 계획

- [원 PR](https://github.com/edwardkim/rhwp/pull/9757)에 감사 인사와 통합 PR·실제 merge SHA·최종 CI 링크, [관련 이슈](https://github.com/edwardkim/rhwp/issues/9755)의 처리 상태를 한국어 존댓말로 남긴다. 원 기여가 서로 다른 쪽 높이와 확대 배율을 뷰포트에 반영한 점을 설명한다. HWP/HWPX 둘째 쪽 인덱스 0 → 1, 쪽 사이 빈 구간의 표시 쪽 0개, 32쪽 문서에서 목표 쪽 선택 성공 31/1,000 → 1,000/1,000 및 후보 최대 대기 5건을 전한다. 높이 등록 전 Rust 직접 호출의 첫 쪽 예약을 보존한 메인터너 보정도 함께 설명한다.
- 원 PR에서 확인한 동작에 대응하는 [브라우저 결과](../assets/turbobit-20261202/browser-api/9757/browser-results.json), [기준 PNG](../assets/turbobit-20261202/browser-api/9757/base-chrome.png), [후보 PNG](../assets/turbobit-20261202/browser-api/9757/candidate-chrome.png)를 사용한다. 게시 전에 merge SHA의 두 PNG 응답을 내려받아 기록된 SHA-256과 대조하고, 코멘트에 두 이미지를 직접 표시한다.
- `--body-file`로 게시한 뒤 GitHub API 본문과 이미지 표시를 확인한다. [병합 후 절차 7.4](../../manual/pr_review/post_merge.md#74-contributor-pr-comment)
