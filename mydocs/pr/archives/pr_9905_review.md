# PR #9905 리뷰 — 영문 줄나눔 단위의 편집과 재개방

## 최종 판정

**메인터너 보정 후 수용 가능 — 이 PR이 해결하는 범위의 로컬 검증 완료.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9905](https://github.com/edwardkim/rhwp/pull/9905) · `ArcSolver` |
| 원 head | `38146e9db696e3bff433ef50ff98f4315302c3fa` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Closes #9899 |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `230875a158c1a5baf8e7009f6b48244da4a513cc` | `32621014ecfc9782cbe56fb975c40226deddd129` |
| `38146e9db696e3bff433ef50ff98f4315302c3fa` | `c47cc752dfc1b3688fb300cd0c0421cb7ef3facf` |

## 변경과 검토 범위

영문 줄나눔 단위를 편집할 때 HWPX에서 가져온 원문 토큰을 문단 모양 비트와 함께 갱신한다. 메인터너 검증에서 HWPX가 HYPHENATION을 저장하고도 재개방 시 속성을 0으로 돌려주는 문제를 확인했다. 토큰에서 속성 비트를 복원하도록 보정하고 세 모드의 재저장 회귀를 강화했다.

## 검증 입력과 결과

[검증 입력](../../../samples/hwpx/blank_hwpx.hwpx) · [회귀 검사](../../../tests/cases/issue_9899_english_break_unit_edit.rs)

공개 WASM v0.9.0의 일반 편집·저장 경로에서 입력을 생성했습니다.
최신 WASM으로 변경한 뒤 저장 → 다시 열기 → 재저장 → 다시 열기의 두 회차에서
값·참조를 비교했습니다. 관측값과 저장본 해시를 아래 결과에 기록했습니다.

## 메인터너 보정

커밋 `1f7ab0e762fc85f32502c7f963261c06b257332b`.

해당 PR의 반복 저장 검사 2건을 두 회차씩 실행해 모두 통과했습니다. 같은 입력을 사용한 devel은 0/2건을 통과했습니다.

- hwp 기존 HWPX 문단의 영문 줄바꿈 옵션
- hwpx 기존 HWPX 문단의 영문 줄바꿈 옵션

[기준 관측](../assets/integration_9900_9908_20261206/legacy-repeat-save-base.json) · [후보 관측 및 해시](../assets/integration_9900_9908_20261206/legacy-repeat-save.json).

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
