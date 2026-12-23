# PR #10743 통합 리뷰 — 결재문서 표 배치 및 병합 행 이중선

## 최종 판정

**메인터너 보정 후 수용 가능 — #10680·#10681·#10686 해결 범위의 로컬 검증 완료.** 원 PR [#10734](https://github.com/edwardkim/rhwp/pull/10734)의 최종 head 네 커밋을 최신 devel에 적용했다. 개별 판정과 선행 자료는 [#10734 리뷰](pr_10734_review.md)에 기록했다.

고정 code head `02eab59a8f98473f41c8864f0e1dc3e1d1b778de`의 CI는 성공 34개, skip 7개, neutral 0개, 실패 0개이다. 문서-only trailing head의 CI와 병합 조건을 최종 확인한다. [CI](https://github.com/edwardkim/rhwp/actions/runs/51452548202) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51452548146) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51452548208) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51452548253) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51452548197) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/51452548125) · [정책 판정](https://github.com/edwardkim/rhwp/actions/runs/51457566939).

## 검증 결과

- 공개 견본 8쪽 Native·fresh WASM 전쪽 98% 이상. 실제 원본 두 건도 독립 한컴 2020 MCP Print로 재출력해 전쪽 98% 이상.
- 원 PR 실제 최종 head 및 최신 devel 위 체리픽 직후의 보정 전 WASM을 동일 Mac에서 재생했다. 원 PR 제출 공개 8쪽 중 7쪽 PNG와 render tree 해시가 최종 후보와 일치하고 4쪽 99.69% → 99.93%로 개선됐다.
- 이중선 하단 81.76px 끊김은 회귀 실패를 확인한 후 전체 폭을 연속하도록 보정했다. Native 4쪽 원 PR 제출 99.70% → 99.94%. [보정 분석](../../tech/investigations/issue10686/maintainer-review.md).
- 최소 글꼴 격리 Mac nextest 15,949건, Ubuntu Native Skia 279건, Visual Sweep Python 292건, Native/WASM Clippy, workspace build/Clippy, fmt 및 suite/tier 검사 통과. [로컬 검증](../assets/issues-oldest-batch28-20261224/local-validation.json).
- 보호문서 24종 Native/WASM 5,264쪽 하락·누락 0쪽. 농업직업교육 보고서 28쪽 Native/WASM 99.96% → 100.00% 상향 반영. [전쪽 근거](../assets/issues-oldest-batch28-20261224/protected-validation.json).
- [원 PR 비교표](../assets/issues-oldest-batch28-20261224/10734/all-page-comparison.json) · [코드 head CI](../assets/issues-oldest-batch28-20261224/code-ci.json) · [오래된 이슈 접수 검토](../assets/issues-oldest-batch28-20261224/old-issues-review.md).

## 병합 후 후속 처리

최신 trailing head 검증 및 병합 후, #10680·#10681·#10686의 실제 반영과 증적을 확인하여 각각 댓글과 종료를 수행한다. 원 PR #10734에는 개별 리뷰 문서의 댓글 계획을 따라 공식 Comment 리뷰를 게시하고 요청자가 남아 있지 않음을 확인해 종료한다. devel 동기화와 이번 임시 브랜치·검증 산출물 정리를 마친다.
