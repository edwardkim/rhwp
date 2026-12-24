# PR #10772 검토 — fix(studio): 입력을 실행 취소하면 저장된 줄 배치까지 되돌린다 (#10771)

## 최종 판정

**승인.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

Chrome에서 입력·실행 취소·다시 실행을 거쳐 저장 줄과 편집 위치를 확인했다.


검토한 원 head `a46f0153bb116dbafe92a9fbf79349655712415d` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10772](https://github.com/edwardkim/rhwp/pull/10772) · turbobit · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `a46f0153bb116dbafe92a9fbf79349655712415d`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `a46f0153bb116dbafe92a9fbf79349655712415d` | `f7b83c603527679c0cbc10c7fefbdfa3eea41fe6` |


통합 순서 6번째로 고유 커밋 26개 중 18번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 6건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51573330242)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

입력 후 실행 취소에서 편집 전의 저장 줄과 위치를 복원하는지 실제 Studio에서 확인한다.

## 검증 결과

Chrome에서 저장 줄을 가진 입력에 문자를 삽입하고 실행 취소와 다시 실행을 수행했다. 기존 줄 위치의 복원과 편집 후 상태를 확인했다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

실제 Chrome에서 입력·실행 취소·다시 실행을 검사했다. 쪽 수가 바뀌는 문서 4건을 포함했다.

Chrome의 실행 취소 검사는 60건 통과했다. 변경 경로는 Studio의 편집 이력으로, 조판 엔진 전체의 보호문서 검증은 통합 후보에서 함께 수행했다.


## 조판 원칙 준수 검토

**비해당.** 편집 이력의 복원을 확인했다. 이 원 PR의 변경 범위에서 조판 계산과 출력 규칙은 유지된다. 통합 후보의 보호문서 검사는 별도로 수행했다.

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

원 PR에서 검증한 동작과 남은 차이, 통합 PR 및 병합 SHA와 검토 링크를 적는다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
