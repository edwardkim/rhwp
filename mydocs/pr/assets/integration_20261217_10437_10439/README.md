# 2026-12-17 후속 기여 PR 통합 검증

기준 `198132ca0f98f1ddacf6b66eb871d3612d66b9eb` 위에 #10437, #10438, #10439를 번호순으로 적용했습니다.
최종 검증 커밋은 `f168c7cc5dcf1b4916be73eb0b607154f4134d32`입니다.

- 앞선 두 PR의 최소 글꼴 환경 전체 회귀 15,392건을 통과했습니다. 조건부 제외는 46건입니다.
- #10439의 변경은 Native Skia 전용 코드와 관계형 회귀를 포함합니다. 최종 후보의 Native Skia 집중 검사 결과와 새 Native·WASM 검사 증거를 [검증 기록](validation.json)에 담았습니다.
- Native·fresh WASM의 보호 문서 [5,264개 쪽·출력 조합](protected-validation.json)은 공식값·고정 devel 대비 하락과 누락이 모두 0건입니다.
- 최종 fresh WASM의 JS와 WASM 파일이 앞선 검토의 파일과 바이트 단위로 같아 동일한 환경의 전쪽 보호 결과를 함께 사용했습니다.
- #10438의 충돌 해소와 재정렬은 [행 높이 충돌 기록](10438-conflict.md)과 [리베이스 적용 내역](rebase-range-diff.txt)에서 확인할 수 있습니다.

[통합 PR #10441](https://github.com/edwardkim/rhwp/pull/10441)의 [코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/49912007225)와 [검사 결과](code-ci.json)를 확인했습니다.
