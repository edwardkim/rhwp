# PR #9902 리뷰 — HWPX 차트 다음에 넣은 그림 저장

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9902](https://github.com/edwardkim/rhwp/pull/9902) · `ArcSolver` |
| 원 head | `7e5456e8a442c95bbceadf7ff8e49522e98b017c` |
| 정책 기준 `upstream/devel` | `14b9250ea9a03b805cba67c16637f710bbbb851a` |
| 검증 후보 코드 | `51b25a0403a6124e1ed4277e52f8ad668738ac4d` |
| 관련 이슈 | Closes #9896 |
| 원 PR 검토 담당 | `jangster77` |

| 원 commit | 통합 적용 commit |
| --- | --- |
| `23ebf58f486738c4a969110490ea529082164094` | `3105268688fe794e9dd839c364691b2a26fd25f5` |
| `570c46a6ad698d37bd1892949b36e76e9776d18e` | `d21be57d9202bb0b616c3568b0c750ebb680e542` |
| `7e5456e8a442c95bbceadf7ff8e49522e98b017c` | `e8746425dae6d0407f184e41452b95699f25bd34` |

## 변경과 검토 범위

HWPX 차트 파트와 그림 리소스의 저장 순번 축이 달라도 그림이 가리키는 실제 BinData 콘텐츠를 찾는다. 차트가 앞에 있는 문서에 PNG 두 개를 넣었다. HWPX를 다시 열 때 원래 두 PNG의 해시와 차트 데이터가 유지되는지 확인했다.

## 검증 입력과 결과

[검증 입력](../../../samples/issue7406/7406_OLE__CHART.hwpx) · [회귀 검사](../../../tests/cases/issue_9896_hwpx_picture_after_chart.rs)

공개 WASM v0.9.0의 일반 편집·저장 경로에서 입력을 생성했습니다.
최신 WASM으로 변경한 뒤 저장 → 다시 열기 → 재저장 → 다시 열기의 두 회차에서
값·참조를 비교했습니다. 관측값과 저장본 해시를 아래 결과에 기록했습니다.

해당 PR의 반복 저장 검사 1건을 두 회차씩 실행해 모두 통과했습니다. 같은 입력을 사용한 devel은 0/1건을 통과했습니다.

- HWPX 차트 다음 그림 두 개의 바이트·차트 값

[기준 관측](../assets/integration_9900_9908_20261206/legacy-repeat-save-base.json) · [후보 관측 및 해시](../assets/integration_9900_9908_20261206/legacy-repeat-save.json).

## Merge 후 contributor PR comment 계획

통합 PR과 개별 검토를 연결합니다. 메인터너 보정이 필요한 경우 원인과 검증 범위를 설명합니다.
시각 검증이 있는 경우 실제 쪽별 값과 병합 SHA에 고정한 raw·review·overlay 링크를 게시합니다.
