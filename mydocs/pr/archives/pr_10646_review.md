# PR #10646 검토 — perf(studio): 본문 Enter·문단 합치기 뒤 문서 전체의 글자 폭 조회를 건너뛴다

## 최종 판정

**승인**. 실제 편집 성능 개선과 저장·쪽수·문단 동등성을 검증했다. 통합 후보의 프런트엔드 변경은 기존 문서 조판을 바꾸지 않는다. 통합 PR 최신 head의 CI와 mergeability를 확인한 뒤 사용자 승인에 따라 병합한다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10646](https://github.com/edwardkim/rhwp/pull/10646) / holelung |
| 원 head | `ba29d87f850bc22b92d406db814f936b46493238` |
| 기준 devel | `c89c19eca75fbce342af8e1dc09292ddfe863c9c` |
| 검토 브랜치 | `review/integration-20261222-batch18` |
| 지정 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `ba29d87f850bc22b92d406db814f936b46493238` | `f84129eb6d9280986bc4405d9308ac99a753c481` |

## 변경 및 개별 검증

첫 기여자의 본문 문단 나누기·합치기 때 전체 Canvas 글자 폭 조회를 줄이는 변경. 기존 편집 및 Undo/Redo 계약은 유지한다. Studio 타입 검사와 단위 3,008건 통과·2건 생략, 해당 실제 브라우저 E2E 15건 통과. 같은 실제 브라우저에서 원래 전체 조회 경로를 강제로 사용한 경우와 후보를 대조한 5개 문서(77~763쪽)에서 각 편집의 전체 조회 1회가 0회가 됐고, 저장 HWP SHA-256과 쪽수·본문 문단 수가 전부 일치한다. 기여자 제출의 성능 개선과 결과 동일성을 재현했다.

[실측 표와 JSON](../assets/issues-oldest-batch18-20261222/10646/README.md).

## 최종 공통 검증

공통 Native·WASM 보호문서 각 24개·2,632쪽은 기존 공식값과 정확히 일치한다. 최신 Studio 단위 3,009건 통과·2건 생략, fresh WASM Studio build와 본문 재구조화 E2E 15건 통과. 최종 전체 Rust 회귀 15,843건 통과·43건 생략, 실패 0건. [통합 검토](../assets/issues-oldest-batch18-20261222/README.md).

## Merge 후 contributor PR comment 계획

첫 기여에 감사드리고 통합 PR 및 merge SHA를 링크한다. 77~763쪽 5개 실제 문서에서 실제 Enter와 문단 합치기 후 전체 폭 조회 1→0회 및 저장 HWP 해시, 쪽수, 문단 수 동일성을 검증한 결과를 설명한다. 표본 실측과 원 PR의 성능 주장을 함께 대조하고 환경·변동성을 명시한다. 최종 Studio 테스트와 실제 browser E2E 결과, 위 실측 및 최종 검토 permalink를 게시한다. 원 PR reviewer 요청 정리와 종료 상태를 확인한다.
