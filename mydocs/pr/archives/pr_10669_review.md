# PR #10669 리뷰 — fix(pdf): 편집용 가져오기에서 원본 쪽과 출력 구역 연결 유지 (#7911)

## 최종 판정

**승인.** 원 PR의 출력 구역 대응을 두 PDF 입력의 실제 fresh WASM 및 Native 공개 회귀로 확인했다. 공통 CI 성공 후 수용한다.

반복 머리말만 있는 2쪽과 용지가 달라지는 4쪽 선택 가져오기에서 원본 쪽과 출력 구역의 대응이 각각 `[(0,0),(1,1)]`, `[(1,0),(2,0),(3,1),(4,2)]`이다. HWP/HWPX 각각 3회 재저장·재열기, 총 12회에 걸쳐 본문과 쪽 수를 보존했다. Native PDF frontend 회귀 19건 통과. [실행 결과](../assets/issues-oldest-batch21-20261223/10669/mixed-sections-results.jsonl).

기존 광범위 PDF WASM 검사에는 전각 공백과 문단 소유 실패가 있다. 최신 devel과 후보에서 같은 실패와 동일한 HWPX 내부 XML 해시를 확인했다. [별도 이슈 #10672](https://github.com/edwardkim/rhwp/issues/10672)에 근거를 남겼으며 기존 검사를 그대로 유지했다. [기준·후보 대조](../assets/issues-oldest-batch21-20261223/10669/baseline-existing-pdf-failure.md).

## 접수와 적용 범위

[원 PR #10669](https://github.com/edwardkim/rhwp/pull/10669), seo-rii, 원 head `ff535f21bfdca48488afafac42380bab74e088fd`. 기준 devel `05615001a3d4bd24b3fab6f28410cd028850627c`. 원 저자의 커밋을 순서대로 충돌 없이 적용했다. 최종 통합 제품 SHA `d62de3650feb17665c3a0b93ce4d9656017f2ee5`.

[공통 보호 검증](../assets/issues-oldest-batch21-20261223/protected-validation.json).

## Merge 후 contributor PR comment 계획

[통합 PR #10673](https://github.com/edwardkim/rhwp/pull/10673), 병합 SHA `9c0c76ff4864dd0030b2510c521905598521af0d` 및 [통합 리뷰](pr_10673_review.md)의 실제 최종 CI를 연결한다. 승인·두 PDF에서 구역 대응과 두 저장 형식의 편집·저장·재열기 12회, Native 회귀 19건을 기록한다. [구역 대응 실행 결과](../assets/issues-oldest-batch21-20261223/10669/mixed-sections-results.jsonl) 및 기존 동일 실패 [#10672](https://github.com/edwardkim/rhwp/issues/10672)를 연결한다. 원 PR의 기준은 구역 대응 및 저장 계약이다. 원 기여 코드는 추가 메인터너 제품 보정 없이 수용했다. 지정 리뷰어가 Comment 리뷰 제출 후 대기 리뷰 요청이 빈 상태임을 확인하고 원 PR을 종료한다.
