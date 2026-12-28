# PR #10950 리뷰 — fix(edit): 찾아 바꾸기가 앞에 놓인 개체와 필드 경계를 제자리에 둔다 (#10948)

## 최종 판정

**승인**

별도 메인터너 코드 보정은 없다. 표 칸 안에서 찾기 창의 단건 바꾸기가 쓰는 조합 입력 경로와 개체를 가로지르는 문자열 검색은 이 변경으로 해결됐다고 보지 않는다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR | [#10950](https://github.com/edwardkim/rhwp/pull/10950) · @anthem82 · `task/10948-replace-keeps-inline-objects` |
| 접수 | 일반 PR, MERGEABLE, 리뷰어 미지정 확인 후 jangster77 지정 |
| 원 head | `ddeb7933f57e070fd9243d819595253a8fda7055` |
| 원 base · 통합 devel | `5b180ce8d7772227a3bf285ff3c542149c748371` · `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 인쇄 조판 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 최종 코드 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 관련 이슈 | Closes [#10948](https://github.com/edwardkim/rhwp/issues/10948) |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52075732268) | 성공 31, 생략 8, 중립 1 |

체리픽 대응은 [ddeb7933f5](https://github.com/edwardkim/rhwp/commit/ddeb7933f57e070fd9243d819595253a8fda7055) → `b6fa3d0156`이다.

## 변경과 검토 범위

삭제 전에 원시 시작 위치를 보존해 개체 앞뒤의 텍스트 순서와 글자 모양을 이어간다. 그림이 포함된 본문·표 칸 예제 24곳 및 각주·수식·웹 링크·누름틀 예제 17곳에서 ‘나나’를 ‘새글자’로 바꾸고 개체 순서와 글자별 굵기를 한/글 2022 편집 저장본과 대조했다. 모두 바꾸기, 본문 단건·좌표 치환을 검사하고 HWP·HWPX로 두 차례씩 저장하고 다시 열었다. 최신 devel에서 달랐던 8개 조합 모두 통합본에서는 직후와 두 재열기 시점에 한컴 편집본과 일치했다. 입력·기대값은 한/글에서 편집한 HWPX 쌍이며 인쇄 외형을 주장하지 않는다.

## 검증 입력과 결과

- [replace_keeps_inline_objects](../../../tests/cases/replace_keeps_inline_objects.rs)
- [fields_after.hwpx](../../../samples/replace_keeps_inline_objects/fields_after.hwpx) · SHA-256 `2f950ea7d4c083935078590cc50276e24f5905d3dc9813cdd065fa4f177b1350`
- [fields_before.hwpx](../../../samples/replace_keeps_inline_objects/fields_before.hwpx) · SHA-256 `e0c494c8bd08cfb6d53d5358cf6bd5cfed16b0babc16fb134be76996d58d2a57`
- [objects_after.hwpx](../../../samples/replace_keeps_inline_objects/objects_after.hwpx) · SHA-256 `ad0d06e0b0f9637f4a915d20428ca53b1ee4d50327c752ada66c9e6d5008a403`
- [objects_before.hwpx](../../../samples/replace_keeps_inline_objects/objects_before.hwpx) · SHA-256 `6b0d73a9c0fe19e62e30c2e2163bbd57a4dfae1c23808ddf5762d9f2c258ca79`

[#10981 반영 후 교차 검증](../assets/integration_10947_10960_20261227/overlap.md) · [로컬 검증 결과](../assets/integration_10947_10960_20261227/local.md) · [보호 기준 대조](../assets/integration_10947_10960_20261227/protected.tsv) · [통합 검증과 미검증 범위](../assets/integration_10947_10960_20261227/README.md).
검증 중 로그 위치는 `output/pr-review/integration-20261227-1848/logs/`다.


## 후속 처리

통합 PR의 최종 CI와 병합 커밋을 확인한 뒤 원 PR에 위 판정과 근거를 남기고 리뷰 요청을 정리한다.

## 조판 원칙 준수 검토와 검증 입력 커밋 확인

기존 쪽 조판을 직접 바꾸지 않는 편집이다. 원시 개체 순서와 서식 보존을 확인했다. 재현본과 한글에서 편집한 기대 HWPX는 검토 커밋에 포함했다.

## Merge 후 contributor PR comment 계획

원 PR head와 반영 범위, 편집 결과, 검증한 통합 PR과 CI 링크를 정식 Comment 리뷰로 전달한다. 요청 목록을 다시 확인하고 원 PR을 종료한다.
