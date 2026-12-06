# PR #9654 셀프 리뷰 — Native 부분 렌더링과 여러 줄 IME 확정

원 기여는 [#9596](https://github.com/edwardkim/rhwp/pull/9596)의 두 Native API 커밋이다. 원 작성자와 전체 SHA를 체리픽 커밋에 기록했다. 기존 WinUI 입력 경로를 검토 기준으로 삼았고, Skia 화면 패치는 고정 타일의 준비 결과를 공유하는 경로에 추가했다. 여러 줄 IME 편집의 본문·표 셀 입력, 실행 취소와 HWP/HWPX 반복 저장을 확인했다. [상세 검토](pr_9596_review.md)

- 제출 커밋 `1b2604ff57221aec8858cbd1fa6c68423e40811d`, 검증 기준 `8db4993c06f2d2bb3dcce10a487dad40057462c5`.
- 로컬 전체 회귀 14,329건, Native Skia 4,231건, FFI 세션·worker와 필수 lint가 통과했다.
- 최신 `devel`과 Native·WASM 출력 72쌍의 PNG와 쪽별 점수가 같았다. 원 PR의 한컴 2024 Print 17쪽 대비 최저는 Native 98.56%, WASM 98.54%다. [최신 devel 대조](../assets/pr9596/current-devel-comparison.tsv) · [원 PR 인쇄 대조](../assets/pr9596/original-print-comparison.tsv)
- 제출 커밋의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46344288129/job/141638581009), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46344288064), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46344288035), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/46344288141), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46344288122)와 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/46355552703)가 통과했다.

기록 커밋의 필수 검사와 현재 `devel` 병합 가능성을 확인한 뒤 일반 병합한다. 원 PR에는 부분 수용 결과를 기록하고 닫으며, [#8701](https://github.com/edwardkim/rhwp/issues/8701)은 전체 로드맵의 참조 이슈다.
