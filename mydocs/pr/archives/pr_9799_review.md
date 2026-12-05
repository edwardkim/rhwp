# PR #9799 리뷰 — 인라인 도형 앞 입력과 링크 끝 표지 보존

## 최종 판정

**승인 — 도형 앞 입력의 원시 위치와 HWP·HWPX 왕복 저장을 확인했다.** 검토 기록을 포함한 최신 head의 필수 검사와 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR과 작성자 | [PR #9799](https://github.com/edwardkim/rhwp/pull/9799) · `Rero0124` |
| 관련 이슈 | [#9630](https://github.com/edwardkim/rhwp/issues/9630) · 도형 앞 입력 범위 |
| 리뷰어 | `postmelee` · 2026-12-04 17:12:09 KST, GitHub API 확인 |
| 원 head | `Rero0124/rhwp:task/9630-insert-before-object-link-end` · `3019282f7df65f781360ed405b84a2b4cd46891b` |
| 기준 devel | `8f667a44b3f35d17be7793038ed39c06ec9f91d9` |

## 구현과 검증

도형과 같은 문자 위치에서 끝나는 링크 및 도형보다 앞선 빈 링크의 끝 표지를 입력한 글 앞에 유지한다. 편집 모델의 필드 범위와 원시 글자·컨트롤 위치가 일치하는지 확인했다. 빈 누름틀과 누름틀 끝 입력, 도형 뒤 입력은 기존 경계 동작을 보존한다.

| 검사 | 결과 |
| --- | --- |
| 집중 회귀 | 최소 글꼴 환경의 실제 편집·저장 경로 12건 통과. |
| 재저장 대조 | 도형 앞 입력 두 검사에서 HWP와 HWPX를 형식별로 재저장하고 다시 열었다. 메모리 문단의 글자, 원시 위치, 필드 범위와 도형 위치가 유지됐다. |
| 공백·포맷·테스트 등록 | `git diff --check`와 `cargo fmt --all -- --check` 통과. 자동 배정은 `regression_suite_007`이다. |
| 원 head CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47024360097)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47024359769), CodeQL, Adapter, Proptest 성공. 정확한 head의 전체 회귀를 재사용했다. |
| 최신 devel과의 병합 | 원 head와 `8f667a44b3f3`의 병합 모의 실행이 충돌 없이 끝났다. |

검증은 편집 모델의 필드와 개체 순서에 초점을 맞췄다. PR의 원 검증에서 편집하지 않은 문서 2,083건의 SVG 18,107개가 기존과 바이트까지 같았다. 편집 샘플의 일부 시각 변화는 링크 밖에 입력한 글에 일반 서식을 적용한 결과다. 조판·분할 알고리즘 변경은 비해당이다.

## 남은 이슈 범위

#9630의 도형 뒤 메모와 다른 편집 진입점은 이 PR의 대상 범위 밖이다. 병합 후 이슈의 열린 상태를 확인한다.
