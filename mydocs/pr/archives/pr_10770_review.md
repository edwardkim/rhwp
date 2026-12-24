# PR #10770 검토 — 수정: HWPX 저장에서 그림 효과·매개변수, 프레젠테이션, 라벨 용지 설정을 보존 (문서 #1272, #1274, #1283, #1284)

## 최종 판정

**승인.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

그림 효과·매개변수, 프레젠테이션과 라벨 설정을 재저장해 확인했다.


검토한 원 head `2ca08ce6bcc432f58f0d7c48cfafcd0047729397` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10770](https://github.com/edwardkim/rhwp/pull/10770) · planet6897 · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `2ca08ce6bcc432f58f0d7c48cfafcd0047729397`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `bbe5755bd5aa97127530c1b40fc67a1472d33696` | `83bd18fdff84f3e1f540e62fd7a69d2b8fa3c145` |
| `1255ebfd2ac54e01305b65b06b6cd45853519230` | `60d9f566bb79af9f07f221a5d6050f74049dbb27` |
| `897f450fd232cdcc6faf59a52c3a21a2e9a92b14` | `31b9f9d3af25fb4a835c8fe289dcc74416b63532` |
| `42c5dfaaf0fb643175c784b08afbfcf492ee10a3` | `921f6fec0a932b9efa1926de7043437fbfaba176` |
| `76928c90c57af9a48ff85b9466e16fb546ac1453` | `b301e4f533cbd12164ffe7497e7fddc2831f4f20` |
| `2ca08ce6bcc432f58f0d7c48cfafcd0047729397` | `07bc021eba4427908c3ecedfa2f8e55bf2a2c1dd` |


통합 순서 5번째로 고유 커밋 26개 중 12~17번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 5건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51567979025)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

그림 효과·매개변수, 프레젠테이션, 라벨 설정의 XML과 재열기 결과를 두 번 비교한다.

## 검증 결과

라벨 2건, 프레젠테이션 2건, 그림 매개변수 4건, 효과 3건을 두 번씩 내보냈다. 기록한 대상 요소가 모든 회차에서 같고 재열기 검사와 쪽 수 검사를 통과했다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

[16개 HWPX의 두 차례 저장·재열기](../assets/oldest-batch34-20261225/hwpx-roundtrip.json) · [입력 확인](../assets/oldest-batch34-20261225/inputs.json)

저장·재열기에서 확인한 항목은 HWPX 요소의 보존과 쪽수다. 원본과 저장본의 모든 XML 바이트가 같다는 주장은 적용하지 않는다.


## 조판 원칙 준수 검토

**비해당.** HWPX 효과와 용지 설정의 저장을 확인했다. 이 원 PR의 변경 범위에서 조판 계산과 출력 규칙은 유지된다. 통합 후보의 보호문서 검사는 별도로 수행했다.

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

원 PR에서 검증한 동작과 남은 차이, 통합 PR 및 병합 SHA와 검토 링크를 적는다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
