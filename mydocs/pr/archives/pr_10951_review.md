# PR #10951 리뷰 — fix(studio): 고른 개체를 지운 뒤 캐럿을 개체가 있던 자리에 둔다 (#10949)

## 최종 판정

**승인**

별도 메인터너 코드 보정은 없다. 표 전체를 지우는 별도 경로와 도형·수식의 한/글 실측은 이 검증에 포함하지 않았다. 판정 대상은 입력 위치와 문단 소유이므로 인쇄 대조를 개별 판정에 사용하지 않았다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR | [#10951](https://github.com/edwardkim/rhwp/pull/10951) · @anthem82 · `task/10949-deleted-object-caret` |
| 접수 | 일반 PR, MERGEABLE, 리뷰어 미지정 확인 후 jangster77 지정 |
| 원 head | `9e094c7be872c273cc1280d848642ca3fb714572` |
| 원 base · 통합 devel | `5b180ce8d7772227a3bf285ff3c542149c748371` · `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 인쇄 조판 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 최종 코드 후보 | `de57376f03a5334741283321bf12b5bebf47db56` |
| 관련 이슈 | Closes [#10949](https://github.com/edwardkim/rhwp/issues/10949) |
| [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52075756537) | 성공 33, 생략 7, 중립 0 |

체리픽 대응은 [9e094c7be8](https://github.com/edwardkim/rhwp/commit/9e094c7be872c273cc1280d848642ca3fb714572) → `b158b4e872`이다.

## 변경과 검토 범위

삭제 전에 선택한 개체의 소유 문단과 논리 위치를 경로로 구한다. 표 칸을 벗어나 다음 본문 문단으로 이동하지 않는지 실제 Chrome에서 마우스로 그림을 선택해 확인했다. 본문·표 칸·중첩 칸의 글자처럼 취급한 그림과 떠 있는 그림에 대해 Delete, 이어 쓰기, 실행 취소·다시 실행 및 붙여넣기를 검사했다. 한/글 2022 실측은 본문·표 칸 그림이고 중첩 칸은 같은 규칙을 적용한 회귀 검사다.

## 검증 입력과 결과

- [deleted-object-caret](../../../rhwp-studio/e2e/deleted-object-caret.test.mjs)

[#10981 반영 후 교차 검증](../assets/integration_10947_10960_20261227/overlap.md) · [로컬 검증 결과](../assets/integration_10947_10960_20261227/local.md) · [보호 기준 대조](../assets/integration_10947_10960_20261227/protected.tsv) · [통합 검증과 미검증 범위](../assets/integration_10947_10960_20261227/README.md).
검증 중 로그 위치는 `output/pr-review/integration-20261227-1848/logs/`다.


## 후속 처리

통합 PR의 최종 CI와 병합 커밋을 확인한 뒤 원 PR에 위 판정과 근거를 남기고 리뷰 요청을 정리한다.

## 조판 원칙 준수 검토와 검증 입력 커밋 확인

개체 삭제와 붙여넣기 뒤의 입력 위치를 변경한다. 조판 규칙 변경은 없다. 실제 Chrome 테스트에서 문서를 생성하므로 외부 입력 파일이 필요 없다.

## Merge 후 contributor PR comment 계획

원 PR head와 반영 범위, 편집 결과, 검증한 통합 PR과 CI 링크를 정식 Comment 리뷰로 전달한다. 요청 목록을 다시 확인하고 원 PR을 종료한다.
