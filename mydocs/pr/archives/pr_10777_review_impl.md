# PR #10777 통합 순서와 검증 기록

- 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`에 [원 커밋 6개](../assets/issues-oldest-batch33-20261224/cherry-picks.json)를 순서대로 적용했다. 개별 커밋의 트리를 시뮬레이션과 대조했다.
- 제품 코드 `57f210ab5e83915fae3a3f1d4dd5198eded6a355`에서 [원본·저장본·인쇄본](../assets/issues-oldest-batch33-20261224/input-commit-manifest.json)을 확인했다. 기여 지침과 검토 기록은 별도 커밋이다.
- Mac에서 `sample10` WASM 최초 실행에 연결 그림을 누락해 1쪽이 31.60%였다. 세 원본 그림을 공급한 뒤 양쪽 모두 1쪽 99.96%, 전체 763쪽 최저 99.57%였다. [전쪽 비교](../assets/issues-oldest-batch33-20261224/protected-validation.json).
- 원 PR별 재측정은 원 head의 소스와 동일한 글꼴·PDF로 실행했다. #10763의 최초 빌드에서는 다른 원 PR의 산출물이 재사용돼 해당 소스를 다시 컴파일했다. 재빌드 후 첫 줄 678.4px와 원본 대비 후보의 PNG·TSV 동일성을 확인했다.
- [통합 검토](pr_10777_review.md) · [#10760](pr_10760_review.md) · [#10763](pr_10763_review.md).
