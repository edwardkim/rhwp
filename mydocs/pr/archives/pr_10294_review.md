# PR #10294 리뷰 — CI: Archive D·C·E를 빌드 checkout에서 실행하고 건수 검증 공유 (#9911)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10294) · 작성자 `postmelee` · reviewer `jangster77`
- 원 head `c1c3b67280b59169a36a7d6013f4bde373c34b83`, 체리픽 순서 11/16, 적용 전 `972f44ce940a7b525ecaaa247ccd15f5b52cace7`, 적용 후 `44df47929bf982878d060f7201a5af2e04f96fb9`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10294/applied-commits.txt)

## 변경과 검토 범위

B~E는 컴파일에 쓴 checkout에서 동일 Cargo 대상과 필터로 nextest를 실행합니다. 소요 시간은 실행 워커가 게시하고 별도 워커는 양수 개수의 일치를 확인합니다. 충돌을 해소하면서 실행 워커의 nextest 설치 액션 v2.90.19를 유지했습니다. 후속 기록을 게시하는 단계가 승인되면 옵션 2를 적용합니다.

## 메인터너 보정

실행 워커의 nextest 설치 액션 v2.90.19를 유지했습니다. 별도 워커는 동일한 실행 건수를 검증합니다. CI 변경 후속 기록에는 옵션 2를 적용합니다.

## 검증

검사 항목은 `actionlint`, `Python workflow 계약 285건`, `Node workflow 계약 340건`입니다.

- [워크플로 계약 검사](../assets/integration_20261214_unassigned/10294/verification/workflow-results.txt)

## 검토 상태

공통 검증과 남은 판정 조건을 기록했습니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)
