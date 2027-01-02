# 편집 뒤 표 분할과 그림 이월 — 8건 통합 검토

turbobit이 제출한 8건의 동작을 함께 유지한다. 표가 다음 쪽에 걸쳐 이어질 때 편집 직후와 재열기의 결과가 달라지는 문제를 메인테이너가 보정했다. 기여자의 원본 커밋 21개와 작성자·공동 작성자 기록을 보존했다.

| 원 PR | 이슈 | 검토 | 변경 | 원 head |
| --- | --- | --- | --- | --- |
| [#11255](https://github.com/edwardkim/rhwp/pull/11255) | [#11228](https://github.com/edwardkim/rhwp/issues/11228) | [검토 기록](pr_11255_review.md) | Enter로 나눈 문단 뒤의 표·그림·도형 | `a0e2e7a81455` |
| [#11273](https://github.com/edwardkim/rhwp/pull/11273) | [#11231](https://github.com/edwardkim/rhwp/issues/11231) | [검토 기록](pr_11273_review.md) | 쪽 끝에 걸친 표의 빈 아랫부분 | `2e9cb1c27264` |
| [#11277](https://github.com/edwardkim/rhwp/pull/11277) | [#11234](https://github.com/edwardkim/rhwp/issues/11234) | [검토 기록](pr_11277_review.md) | 나뉜 표의 마지막 조각 뒤 간격 | `29c1ee4c01bf` |
| [#11301](https://github.com/edwardkim/rhwp/pull/11301) | [#11208](https://github.com/edwardkim/rhwp/issues/11208) | [검토 기록](pr_11301_review.md) | 그림만 넘어갈 때 앞 쪽에 남는 설명 글 | `2c27d31a7759` |
| [#11304](https://github.com/edwardkim/rhwp/pull/11304) | [#11289](https://github.com/edwardkim/rhwp/issues/11289) | [검토 기록](pr_11304_review.md) | 앞 쪽에서 넘어온 그림 아래의 쪽 시작 | `401bf78bd406` |
| [#11308](https://github.com/edwardkim/rhwp/pull/11308) | [#11292](https://github.com/edwardkim/rhwp/issues/11292) | [검토 기록](pr_11308_review.md) | 이월된 그림·글상자·도형 뒤의 쪽 나눔 | `84481812c839` |
| [#11311](https://github.com/edwardkim/rhwp/pull/11311) | [#11264](https://github.com/edwardkim/rhwp/issues/11264) | [검토 기록](pr_11311_review.md) | 표를 단 글 문단의 위 간격과 첫 행 | `7d2f192d8939` |
| [#11314](https://github.com/edwardkim/rhwp/pull/11314) | [#11272](https://github.com/edwardkim/rhwp/issues/11272) | [검토 기록](pr_11314_review.md) | 편집으로 밀린 여러 쪽 표의 첫 조각과 재저장 | `0dc56c8d3a53` |

## 함께 검토한 이유

#11255·#11301은 문단을 나눈 뒤의 이동량을 공유한다. #11304가 그림 아래 글줄의 위치를 복원하고 #11308은 그 뒤의 강제 쪽 나눔을 보존한다. #11273·#11277은 표의 마지막 조각과 뒤 글을, #11311·#11314는 첫 조각과 표 원점을 바꾼다. 양쪽 경계가 모두 필요한 연속 표로 저장 전후를 대조했다.

1. 기준 커밋 `13600a8811f2bd4fad1d0a6ef35e5f8b137cbca0` 위에 원 PR 번호 순서로 [21개 커밋](../assets/edit-flow-11228/commits.tsv)을 적용했다. #11314 두 번째 커밋의 충돌은 병합 칸의 줄이 바뀐 경우와 표 밖만 편집한 경우를 구분해 풀었다. 이후 기여자가 같은 기준판을 병합한 `0dc56c8d3a53453f3f0d94324bdac309a1db3973`은 기능 커밋 목록에서 제외했다.
2. `38cb176866`에서 첫 조각의 위치를 보존하고 다음 쪽에서 같은 오프셋을 두 번 더하지 않게 했다. #11304의 3쪽 검사는 설명의 소속과 순서를 보도록 바꿨다. #11311의 신규 6개 검사는 독립 인쇄본을 갖춘 같은 본문의 발췌본에 적용했다.
3. #11333 반영 후 드러난 위 캡션 표의 이월을 `c39541aa60`에서 보정했다. [#11314의 경계 검증](pr_11314_review.md)에 높이 계산과 반례를 정리했다. 최종 코드 `808d763a921236bc318e990fb49f2dc486238fae`은 충돌을 해소한 분기의 줄바꿈까지 정리한 결과다.

## 로컬 판정

[실행 조건과 검증 자료](../assets/edit-flow-11228/README.md)에서 주 문서 54쪽의 Native·fresh WASM 최저값은 98.10 / 98.38%다. #11301과 #11304의 Native 첫 쪽은 원본 커밋을 같은 환경에서 다시 열어 출력이 동일함을 확인했다. 보호 문서 5,264건에서 같은 조건의 기준판보다 낮은 결과는 없었다. 전체 nextest 17,263건과 Native Skia 4,273건이 통과했다.

#8742 마지막 쪽의 기존 줄바꿈, #8891의 미세한 세로 위치 차이, 이미 잘못 저장된 표의 자동 복구까지 해결한 것으로 간주하지 않는다.

## 통합 절차

각 원 PR의 CI가 모두 성공했다. 원본 브랜치는 유지한다. 통합 PR의 CI와 검토가 끝나고 병합된 뒤에 원 PR별 반영 내역과 관련 이슈의 종료 상태를 확인한다.

[통합 PR #11355](https://github.com/edwardkim/rhwp/pull/11355)의 [코드 후보 검토와 CI 결과](pr_11355_review.md)를 확인했다.
