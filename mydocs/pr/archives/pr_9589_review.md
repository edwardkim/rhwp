# PR #9589 자체 검토 — 배열형 한컴 Print 실행 기록 색인

**승인.** postmelee가 devel `da166daca`에 대한 제출 커밋 `b416ed08c1adeaaff6b8b3ecbe26daee15ad1e75`의 변경 파일 네 개를 검토했다. [#8340의 실행 기록](../assets/pr8340-maintainer-20261101/print-execution.json)을 기존 위치에서 조회할 수 있으며, [공통 색인](../../../tools/oracle_public/print_receipt_index.json)이 고정한 원문 SHA-256은 `b4d36a0a1008925b77cbc431e96137d3f7e90cbeb842146e24e1df489316beb4`이다.

- 새 형식은 최상위 배열에서 기존 원본·PDF 경로 쌍의 중복과 해시 형식을 검사하고, 출력 쪽수와 바이트 수에 양의 정수를 요구한다. 객체로 감싸거나 기존 두 형식으로 잘못 지정한 배열, 중복된 쌍, 잘못된 해시·쪽수·크기를 거부하는 검사를 확인했다.
- 실제 색인 검증으로 원문 4개(66·34·16·31행)의 해시가 일치했다. Python 3.14에서 관련 테스트 56건과 이를 포함한 oracle_public 전체 테스트 136건이 통과했다.
- 새 원문의 16행 중 전처리가 `none`인 HWPX 14개는 실제 원본·PDF SHA-256, 출력 바이트 수 및 PDF 실물 쪽수(각 1쪽)가 기록과 일치했다. 해당 작업은 한컴 2024 빌드 13.0.0.3901의 method 0·frame one-up으로 기록돼 있다. 나머지 두 행은 `scripts_disabled`로 보존한다. 원문을 색인하는 단계와 각 작업의 출력 조건 검증을 구분했다.
- 제출 커밋에서 [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46234426671/job/141257203335)와 [필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46234426774/job/141265687208)가 성공했다. 최종 집계는 성공 33건, 정책상 생략 5건이다. 이 기록을 포함한 최종 커밋의 필수 검사와 병합 승인 확인 후 통합한다.
