# PR #10773 검토 — 수정: HWPX 저장에서 0으로 명시된 그림 꼭짓점 좌표를 보존 (문서 #1278)

## 최종 판정

**승인.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

명시된 0 좌표가 생략되지 않고 두 번의 저장에서 유지됐다.


검토한 원 head `4db85332d14a0fae5065a42bdc43065515cd0aa8` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10773](https://github.com/edwardkim/rhwp/pull/10773) · planet6897 · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `4db85332d14a0fae5065a42bdc43065515cd0aa8`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `4db85332d14a0fae5065a42bdc43065515cd0aa8` | `f18ceb954dcbf24ea9a280232873ecac8c36aeb9` |


통합 순서 7번째로 고유 커밋 26개 중 19번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 5건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51576421066)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

그림 꼭짓점 좌표가 명시된 0인 경우와 좌표가 생략된 경우를 구별해 다시 저장한다.

## 검증 결과

3197903의 그림 꼭짓점 imgRect를 확인했다. 두 회차 모두 원본의 꼭짓점 좌표 및 요소 구조와 일치했다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

[16개 HWPX의 두 차례 저장·재열기](../assets/oldest-batch34-20261225/hwpx-roundtrip.json) · [입력 확인](../assets/oldest-batch34-20261225/inputs.json)

저장·재열기에서 확인한 항목은 HWPX 요소의 보존과 쪽수다. 원본과 저장본의 모든 XML 바이트가 같다는 주장은 적용하지 않는다.


## 조판 원칙 준수 검토

**비해당.** 그림의 명시적 영 좌표 저장을 확인했다. 이 원 PR의 변경 범위에서 조판 계산과 출력 규칙은 유지된다. 통합 후보의 보호문서 검사는 별도로 수행했다.

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

원 PR에서 검증한 동작과 남은 차이, 통합 PR 및 병합 SHA와 검토 링크를 적는다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
