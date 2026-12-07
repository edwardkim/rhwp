# PR #9904 리뷰 — 쿼리 주소의 링크 종류와 책갈피 공백

## 최종 판정

**메인터너 보정 후 수용 가능 — 이 PR이 해결하는 범위의 로컬 검증 완료.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9904](https://github.com/edwardkim/rhwp/pull/9904) · `ArcSolver` |
| 원 head | `897db2174563985ea8fc192ef638b39da2dee392` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Closes #9898 |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `fa1ce5468bb9c41547b247dbaae203ded228227a` | `2a2fee9b037a895640b380fcacd28f708f2b86d3` |
| `897db2174563985ea8fc192ef638b39da2dee392` | `c5b38e2a5b6c72d7e101ab9a20e4af1a7c80ad05` |

## 변경과 검토 범위

종류 값 1의 Command가 물음표로 시작해도 주소 링크로 읽고, 책갈피 외곽의 공백을 원래 이름대로 보존한다. 주소와 책갈피의 종류 및 공백은 원 PR 변경으로 보존된다. 실제 PDF 내보내기에서 외부 주소와 같은 방식으로 책갈피의 끝 공백을 검사해 링크 주석이 누락됐다. SVG PDF와 Studio 클릭도 공통 분류를 사용한다. 내부 참조는 전체 이름을 유지하고 명명된 목적지와 연결하도록 보정했다.

## 검증 입력과 결과

[검증 입력](../../../samples/hwpx/blank_hwpx.hwpx) · [회귀 검사](../../../tests/cases/issue_9898_hyperlink_command_kind.rs)

공개 WASM v0.9.0의 일반 편집·저장 경로에서 입력을 생성했습니다.
최신 WASM으로 변경한 뒤 저장 → 다시 열기 → 재저장 → 다시 열기의 두 회차에서
값·참조를 비교했습니다. 관측값과 저장본 해시를 아래 결과에 기록했습니다.

## 메인터너 보정

커밋 `be93cbcc2b38bf1341454168bf1580cdbfdf1074`, `51b25a0403`, `99f527126f`.

해당 PR의 반복 저장 검사 4건을 두 회차씩 실행해 모두 통과했습니다. 같은 입력을 사용한 devel은 0/4건을 통과했습니다.

- hwp 책갈피 이름의 선행·후행 공백
- hwp 쿼리 주소 링크의 종류와 편집
- hwpx 책갈피 이름의 선행·후행 공백
- hwpx 쿼리 주소 링크의 종류와 편집

[기준 관측](../assets/integration_9900_9908_20261206/legacy-repeat-save-base.json) · [후보 관측 및 해시](../assets/integration_9900_9908_20261206/legacy-repeat-save.json).

HWP·HWPX의 Direct·SVG PDF 4개에서 공백이 있는 이름과 실제 링크 주석의 연결을 확인했습니다.
[내보낸 PDF 목적지 기록](../assets/integration_9900_9908_20261206/bookmark-print-destinations.json).

Studio에서는 공백과 리터럴 퍼센트 문자가 든 책갈피를 HWP·HWPX에서 각각 클릭해 같은 이름의 목적지로 이동하는 것을 확인했습니다. [실제 클릭 회귀](../../../rhwp-studio/e2e/hyperlink-bookmark-spaces-issue9898.test.mjs).

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
