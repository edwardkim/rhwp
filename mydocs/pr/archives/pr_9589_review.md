# PR #9589 자체 검토 — 배열형 한컴 Print 실행 기록 색인

## 최종 판정

**승인.** 공개된 Print 기록을 원래 경로에서 발견하고 무결성을 검사할 수 있다. 병합 전에는 이 문서를 포함한 최신 head의 필수 검사와 병합 승인을 확인한다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| PR·작성자·검토자 | [#9589](https://github.com/edwardkim/rhwp/pull/9589) · postmelee 자체 검토 |
| 변경 범위 | 코드 후보의 원장·검증기·테스트·도구 설명 4개 파일 |
| base·검토한 코드 | devel `da166daca` · 후보 `b416ed08c1adeaaff6b8b3ecbe26daee15ad1e75` |
| 이슈·PR 상태 | [#9588](https://github.com/edwardkim/rhwp/issues/9588) 종료 대상. 문서 보완 전 head `5fb3fc17`은 Open·MERGEABLE, 지정 reviewer 없이 필수 검사가 통과했다. |

## 변경과 검증

[#8340의 원문](../assets/pr8340-maintainer-20261101/print-execution.json) 16행을 `mcp-print-execution-list-v1`으로 등록했다. [공통 색인](../../../tools/oracle_public/print_receipt_index.json)이 고정한 원문 SHA-256은 `b4d36a0a1008925b77cbc431e96137d3f7e90cbeb842146e24e1df489316beb4`이다.

- `python3 tools/oracle_public/verify_print_receipt_index.py --repo-root .`에서 등록된 원문 4개(66·34·16·31행)의 해시가 일치했다. 배열에 기록된 각 원본·PDF 경로 쌍과 두 해시, 양의 정수인 출력 쪽수와 크기를 검사한다. 테스트에서는 중복 경로, 잘못된 형식·해시·쪽수·크기를 거부했고, Python 3.14에서 관련 56건과 이를 포함한 oracle_public 전체 136건이 통과했다.
- 등록 원문에 기재된 HWPX 14개에서 실제 원본·PDF SHA-256과 출력 크기가 일치하고 PDF는 각각 1쪽이었다. 원문은 한컴 2024 빌드 13.0.0.3901의 method 0·frame one-up과 입력 전처리 `none`을 기록한다. 다른 두 행의 `scripts_disabled` 상태도 보존한다. 각 파일 경로와 해시는 위 원문에서 확인할 수 있다.
- 코드 후보의 [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46234426671/job/141257203335)와 [필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46234426774/job/141265687208)가 성공했다. 전체 결과는 성공 33건, 정책상 생략 5건이다. 첫 검토 기록을 포함한 head도 [필수 검사](https://github.com/edwardkim/rhwp/actions/runs/46237338752/job/141266389489)를 통과했다.

## 시각 검증의 적용 범위

변경한 도구는 보관된 영수증을 조회하고 구조와 해시를 검사한다. 조판·렌더링 코드, 회귀 입력과 비교 기대값은 이 PR의 변경 범위 밖이다. Native·WASM 재렌더나 쪽별 시각 충실도 판정은 수행하지 않았다.
