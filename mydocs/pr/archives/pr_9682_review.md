# PR #9682 검토 · 표 조판과 Windows 설치 글꼴 통합

**승인**

[통합 PR #9682](https://github.com/edwardkim/rhwp/pull/9682)의 제출 head `0654f13aee8f627ae5d64c7d9772acce9eb323a6`를 검토했다.
[#9626](https://github.com/edwardkim/rhwp/pull/9626)을 포함한 `devel` `ded4a8391fbf0cc1fdcb09df71e66f9bcc219c46`를 기준으로 검증했다.

| 원 PR 검토 | 반영 범위 |
| --- | --- |
| [#9612](pr_9612_review.md) | 인라인 표 뒤의 첫 문단과 로고를 앞 간격과 함께 다음 쪽으로 이월했다. |
| [#9625](pr_9625_review.md) | 빈 자리차지 표 앵커 뒤의 인라인 표를 조판과 그리기에서 같은 원점으로 배치했다. |
| [#9666](pr_9666_review.md) | 장식 표 옆 인라인 표와 회전 중첩 묶음의 원점을 보정했다. 감사 서식의 공개 제공 조건을 확인한 뒤 독립 HWPX와 Print 두 쌍을 공개 회귀에 추가했다. |
| [#9674](pr_9674_review.md) | 걸침 칸이 있는 행 블록을 쪽 경계에서 분할했다. 반복 머리행을 여는 어울림 표의 저장 컷과 이어받는 높이를 메인터너 보정으로 보존했다. |
| [#9676](pr_9676_review.md) | Windows에서 설치 글꼴을 확인해 Arial을 그대로 사용했다. |

[원 PR과 체리픽 SHA](../assets/issue_9574/maintainer/source-commits.tsv) · [리베이스 전후 SHA](../assets/issue_9574/maintainer/rebase-commits.tsv)

## 검증

- macOS의 최소 글꼴 환경에서 전체 Nextest 14,362건, Native Skia 라이브러리 4,035건 및 21개 통합 모듈 194건이 통과했다.
  집중 회귀 56건, 브라우저 Canvas 27건, macOS Visual Sweep Python 272건과 Rust lint 묶음도 통과했다.
- 원 PR head와 최종 후보를 같은 입력·Print·글꼴로 다시 실행했다. Native와 fresh WASM 각각 19쪽의 PNG 해시가 같았다.
  반복 머리행 문서는 같은 글꼴에서 Native와 fresh WASM 전쪽 100.00%를 확인했다.
  [원 PR과 비교](../assets/issue_9574/maintainer/source-comparison.json) · [반복 머리행 10쪽](../assets/issue_8715/maintainer-repeated-header/README.md)
- 정본 보호 23개 문서의 Native·fresh WASM 각각 2,023쪽에서 기존 하한 대비 하락과 누락은 각각 0쪽이었다.
  리베이스 뒤 보호 입력·측정 코드·글꼴·실행 파일의 동일성을 확인하고, 재현 7건을 다시 출력해 각 백엔드 31쪽의 PNG 일치를 확인했다.
  [보호 전쪽 기록](../assets/issue_9574/maintainer/protected-pages.tsv) · [리베이스 후 증거](../assets/issue_9574/maintainer/rebase-validation.json)
- 새 `devel`이 추가한 Print 두 건은 최신 기준과 후보에서 같은 1쪽과 3쪽이었다.
  Rust 쪽수 회귀 17건, 영수증·PDF 선택 Python 156건, 테스트 수집 48개 타깃이 통과했다.
- `win10-ted`의 Windows 10 PowerShell에서 Arial 실제 출력과 파일 직접 지정 출력의 SHA-256 일치와 집중 테스트 17건의 통과를 확인했다.
  전체 Python 테스트의 경로 비교 실패는 기준과 후보에서 모두 재현됐다. [Windows 실행 기록](../assets/issue_9675/validation.json)

리베이스 뒤 전체 Nextest를 추가 실행해 14,362건 통과와 45건의 프로필 제외를 다시 확인했다.

제출 이후 [#9681](https://github.com/edwardkim/rhwp/pull/9681)이 병합되어 기준이
`0c4d41320c8fcfea63ec7c4a2a97e58092b8950c`로 전진했다.
추가된 한컴 Print 영수증 색인 11개 파일의 199행을 검사했다.
빈 문단과 중첩 표 앵커 표본을 최신 기준과 후보에서 Native와 fresh WASM으로 각각 출력했다.
두 표본 모두 1쪽이었으며 4개 백엔드·표본 조합에서 raw 실루엣 100.00%와 기준·후보의 PNG SHA-256 일치를 확인했다.
[한컴 Print와 영수증](../assets/issue9627/receipts.json)

## 제출 head의 GitHub 검사

| 검사 | 결과 |
| --- | --- |
| [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46454525906/job/141999781539) | 성공 |
| [Native Skia tests](https://github.com/edwardkim/rhwp/actions/runs/46454525906/job/141975234326) | 성공 |
| [Lint (fmt, clippy, WASM check)](https://github.com/edwardkim/rhwp/actions/runs/46454525906/job/141975234593) | 성공 |
| [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46454525902) | 성공 |
| [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46454525915) | 성공 |
| [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46454526116) | 성공 |
| [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46454526279) | 성공 |
| [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46454526007) | 성공 |
| [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46461867894) | 성공 |

## 후속 처리

병합 후 최신 `devel`을 확인한다. 해결 이슈 #9574, #9618, #9628, #9629, #8715, #9675에 병합 커밋과 증거를 남기고 종료를 확인한다.
원 PR 다섯 건에는 실제 검증 결과와 병합 SHA로 고정한 관련 증거를 남겨 통합 PR로 대체 종료한다.
