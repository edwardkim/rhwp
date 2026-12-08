# PR #10091 검토 — 번호·HWPX 재저장·Studio·Desk 개선 PR 6건 통합

## 최종 판정

**메인터너 보정 후 승인**

| 항목 | 값 |
| --- | --- |
| 통합 PR | [#10091](https://github.com/edwardkim/rhwp/pull/10091) |
| 제품 head | `1a2e633f4ce4b53568c6d742359a492894d451a8` |
| 통합 PR 검증 head | `5d1e2a54aa45df1da18e9b97d76cd6a0dc16cfe3` |
| 제출 기준 devel | `f84501f32706473f7cdf9535fe9783792d3d1039` |
| 병합 SHA | `b3c0511ba41f259a1f145fabdfae3ebc9f86bf96` |
| GitHub 전체 CI | [실행 #48073184503](https://github.com/edwardkim/rhwp/actions/runs/48073184503) · 성공 |
| Render Diff | [실행 #48073184514](https://github.com/edwardkim/rhwp/actions/runs/48073184514) · 성공 |
| CodeQL | [실행 #48073184720](https://github.com/edwardkim/rhwp/actions/runs/48073184720) · 성공 |
| Adapter inter-diff | [실행 #48073184745](https://github.com/edwardkim/rhwp/actions/runs/48073184745) · 성공 |
| Proptest roundtrip | [실행 #48073184570](https://github.com/edwardkim/rhwp/actions/runs/48073184570) · 성공 |
| Print receipt index | [실행 #48073184482](https://github.com/edwardkim/rhwp/actions/runs/48073184482) · 성공 |

## 원 PR별 검토

- [#10063](pr_10063_review.md) 개요 번호 정의 시작 번호 분리
- [#10068](pr_10068_review.md) HWPX 누름틀 시작·끝 표시 보존
- [#10070](pr_10070_review.md) 개요 번호 형식의 `^` 처리
- [#10080](pr_10080_review.md) 외부 수정 HWPX의 낡은 줄 배열 회귀 검사
- [#10083](pr_10083_review.md) Studio AI 편집 후 배치 검토
- [#10088](pr_10088_review.md) Desk 문서 전환과 페이지 탐색

#10083의 반복 머리말 경고 누락은 [분석](../assets/integration_20261208_numbering_studio_desk/10083/cause.md) `c6d5ee603a`을 기록한 뒤 `1a2e633f4c`에서 보정했다.

## 검증

최소 글꼴 macOS의 전체 회귀 14,814건과 Native Skia 검사 4,251건이 통과했다. 최신 devel을 반영한 뒤 HWPML과 원 PR 집중 검사 24건 및 frontend 9건이 통과했다.
#10070의 두 쪽은 Native·fresh WASM 모두 100.00%였다. 보호문서 5,264쪽에는 하락이 없다.
[로컬 검증과 시각 증적](../assets/integration_20261208_numbering_studio_desk/README.md) · [정본 비교표](../assets/integration_20261208_numbering_studio_desk/protected-pages.tsv)
