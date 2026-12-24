# PR #10767 검토 — 수정: HWPX 저장에서 숨은 설명 앞뒤의 글자 모양과 줄 정보를 보존 (문서 #1279)

## 최종 판정

**승인.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

숨은 설명 앞뒤의 글자 모양과 줄 정보가 재저장 후에도 유지됐다.


검토한 원 head `d79b4efc40e716ef4a5620f2d207ed289d288f90` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10767](https://github.com/edwardkim/rhwp/pull/10767) · planet6897 · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `d79b4efc40e716ef4a5620f2d207ed289d288f90`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `dd8d62716a388132377a091c15e2e8632b961bdc` | `0d43909b6e846d5d36109a1634104229771ed5bd` |
| `7c9494deb3413f8fb50ba0a34fac7eb5c5967749` | `839c784a69fd31ab17636eff979c2bc474811d6f` |
| `d79b4efc40e716ef4a5620f2d207ed289d288f90` | `eaedaebd7936902e01188d619ac2de2433c24e95` |


통합 순서 3번째로 고유 커밋 26개 중 7~9번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 4건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51561005781)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

숨은 설명 앞뒤의 글자 모양, 저장 줄과 숨은 설명의 순서를 두 번 저장하고 대조한다.

## 검증 결과

원본 2775407·3085409의 숨은 설명과 글자 모양을 구분했다. 두 번 저장하고 다시 열어도 글자 모양과 줄 정보 검증을 통과했다. 내부 문단의 ID가 다시 매겨지고 빈 텍스트 요소가 하나씩 추가됐다. 이 두 차이를 제외한 숨은 설명의 내용·서식·자식 순서는 원본과 같았고 두 저장본 사이에는 XML 차이가 없었다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

[16개 HWPX의 두 차례 저장·재열기](../assets/oldest-batch34-20261225/hwpx-roundtrip.json) · [입력 확인](../assets/oldest-batch34-20261225/inputs.json)

저장·재열기에서 확인한 항목은 HWPX 요소의 보존과 쪽수다. 원본과 저장본의 모든 XML 바이트가 같다는 주장은 적용하지 않는다.


## 조판 원칙 준수 검토

**비해당.** 숨은 설명의 저장 요소와 위치 보존을 확인했다. 이 원 PR의 변경 범위에서 조판 계산과 출력 규칙은 유지된다. 통합 후보의 보호문서 검사는 별도로 수행했다.

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

원 PR에서 검증한 동작과 남은 차이, 통합 PR 및 병합 SHA와 검토 링크를 적는다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
