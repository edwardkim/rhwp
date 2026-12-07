# PR #9903 리뷰 — 누름틀 안내문·메모 원문 보존

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9903](https://github.com/edwardkim/rhwp/pull/9903) · `ArcSolver` |
| 원 head | `9be263d7b47aa3c4a6fa49caae4064c6f67ee65c` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Closes #9897 |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `667ebf265ce9ff3006ecd24d574a08bc595fc860` | `845e42866050fcf3515f0e0db3113c74bdd66588` |
| `9be263d7b47aa3c4a6fa49caae4064c6f67ee65c` | `12f0aca166b31ad6547a78cf3a9e296e19c84a25` |

## 변경과 검토 범위

누름틀 안내문·메모는 WString의 UTF-16 길이를 읽어 값 안쪽의 키워드와 앞뒤 공백을 유지한다. 저장 길이와 맞지 않는 기존 명령은 키워드 방식으로 읽는 경로를 사용한다. 명령 구조가 정상일 때 안내문 안의 HelpState와 메모 앞뒤 공백까지 보존하는지 대조했다.

## 검증 입력과 결과

[검증 입력](../../../samples/hwpx/blank_hwpx.hwpx) · [회귀 검사](../../../tests/cases/issue_9897_clickhere_wstring_values.rs)

공개 WASM v0.9.0의 일반 편집·저장 경로에서 입력을 생성했습니다.
최신 WASM으로 변경한 뒤 저장 → 다시 열기 → 재저장 → 다시 열기의 두 회차에서
값·참조를 비교했습니다. 관측값과 저장본 해시를 아래 결과에 기록했습니다.

해당 PR의 반복 저장 검사 2건을 두 회차씩 실행해 모두 통과했습니다. 같은 입력을 사용한 devel은 0/2건을 통과했습니다.

- hwp 누름틀의 내장 키워드와 공백
- hwpx 누름틀의 내장 키워드와 공백

[기준 관측](../assets/integration_9900_9908_20261206/legacy-repeat-save-base.json) · [후보 관측 및 해시](../assets/integration_9900_9908_20261206/legacy-repeat-save.json).

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
