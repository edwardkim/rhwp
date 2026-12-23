# PR #10708 리뷰 — 새 표의 문단 위 간격 저장 보존

## 최종 판정

**승인.** 원 PR의 수정과 실제 저장본을 검증했고 메인터너 제품 코드 보정은 필요하지 않다. 통합 전체 로컬 검사 및 통합 PR #10733의 code head CI가 모두 통과했다.

## 접수 및 검토

- [원 PR #10708](https://github.com/edwardkim/rhwp/pull/10708), turbobit, 원 head `d5ffce2fab871f04fc7c444681f20245bda38d92`. 리뷰어 `jangster77` 지정. 원 PR의 기능 커밋 3개를 최신 통합 기준에 적용했다.
- 대상 [#10704](https://github.com/edwardkim/rhwp/issues/10704). 새 표의 칸 첫 문단 위 간격은 편집 중 별도로 적용되지만 HWPX 저장 시 줄의 `vertpos`가 0으로 기록되었다. 다시 열면 칸의 저장 위 여백이 사라져 3쪽이 2쪽으로 바뀌고 첫 쪽 내용이 용지를 넘었다. 저장 사본의 새 칸 줄에 위 간격을 공통 원점으로 반영하는 변경을 확인했다. 원본 저장 의미와 이미 존재하는 기존 칸의 위치도 보존한다.

최신 devel `6ec1a81de9a0f0e4c1e7207be5cdf3101148165b` 위에 재정렬한 원 PR 체리픽은 `3bbfa188b5`, `d52ff62d6e`, `6df4c57ea3`이다. 리베이스 전 제품 및 테스트 소스와 동일하고 병합 시뮬레이션과 최종 tree가 일치했다. 전체 nextest 15,932건, Ubuntu Native Skia 279건 및 보호 전 5,264쪽 통과. [최종 사전검증](../assets/issues-oldest-batch26-20261224/local-validation.json).

## 독립 한컴 대조

원 PR의 `samples/issue-10704/spaced-cell-table.hwpx`와 한컴 2024 PDF `pdf/issue10704/spaced-cell-table-2024.pdf`를 사용했다. 최종 통합 제품 Native와 fresh WASM의 3쪽 모두 **100.00%**로 원 PR의 주장과 일치한다. [Native 결과](../assets/issues-oldest-batch26-20261224/10708/native/spaced-cell-table/overlay/overlay_metrics.json) · [WASM 결과](../assets/issues-oldest-batch26-20261224/10708/wasm/spaced-cell-table/overlay/overlay_metrics.json).

![최종 Native 1쪽](../assets/issues-oldest-batch26-20261224/10708/native/spaced-cell-table/review/review_001.png)

## 통합 CI

[통합 PR #10733](https://github.com/edwardkim/rhwp/pull/10733)의 code head `d9e205f51894bda3e7cf3be678cd206d32665bfc` [CI](https://github.com/edwardkim/rhwp/actions/runs/51415409150), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51415408788), [최종 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/51422526039)을 포함한 검사 34개가 성공했다. 7개는 정책상 skip이었다. trailing head 판정 후 병합 및 원 PR 종료를 수행한다.
