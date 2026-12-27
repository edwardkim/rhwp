# PR #10941 리뷰 — 한 칸짜리 표 안에 이어진 한 행 표들의 쪽 경계와 하이퍼링크 앞 공백을 한/글에 맞춤 (#10914, #10915)

## 최종 판정

**승인**

`7beec71115`는 제출 TSV의 줄바꿈만 통일했다. 제품 구현과 측정값은 유지했다. [통합 PR #10961](https://github.com/edwardkim/rhwp/pull/10961)의 코드 후보 `94db4e76b456`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52085050352/job/161059319106)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52088618474)가 통과했다. [통합 검토](pr_10961_review.md)에서 확인 범위와 남은 조건을 설명한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR·기여자 | [#10941](https://github.com/edwardkim/rhwp/pull/10941) · planet6897 · 2커밋, 30파일 |
| 원 head | `c2a03b1fd9d5b2a4c09ca70466fd095165b802c3` · `claude/project-thread-a91lea` |
| 접수 당시 devel | `5b180ce8d7772227a3bf285ff3c542149c748371` |
| 통합 기준·코드 후보 | `5b180ce8d7772227a3bf285ff3c542149c748371` → `6b3a18fbfdc27afd693715f12775093b2fa25c0e` |
| 연결 이슈 | Closes #10914, Closes #10915 |
| 접수 상태 | Open, 일반 PR, MERGEABLE. 리뷰어 미지정 확인 후 jangster77 지정. [원 CI](https://github.com/edwardkim/rhwp/actions/runs/52056520561) 성공 32, 생략 8, 중립 1. |

## 변경과 검토 범위

한 칸짜리 부모 표의 쪽 경계에서 글줄 뒤 간격과 자식 표의 물리 하단을 구별한다. 책갈피와 함께 있는 표 뒤의 빈 줄, 줄 위치가 되감기는 행의 분할, 그림의 위치를 별도로 검토했다. 하이퍼링크 시작 제어 뒤 첫 공백만 양쪽 정렬에 참여한다.

누적 적용 시 각 원본과 체리픽 커밋의 대응은 `8c60aa45cc` → `620f140fb6` · `c2a03b1fd9` → `a8bce923de`이다. 각 적용 결과를 사전 병합 시뮬레이션의 트리와 대조했다.

## 검증 입력과 결과

issue_10914_one_row_child_tables의 행별 소속, 분할·비분할, 빈 줄, 그림 및 하이퍼링크 공백을 확인했다. 필드가 없는 첫 공백이 늘어나지 않는 대조군도 포함한다. 제출 TSV 네 파일은 줄바꿈만 LF로 맞췄다.

[통합 검증 기록](../assets/integration_10920_10946_20261227/README.md)에 실행 조건·결과·미검증 범위를 정리했다. 실행 중 로그 경로는 `output/pr-review/integration-10920-10946-20261227/logs/`다. 병합 후에는 위 검증 기록을 참조한다.

## 시각 증적과 남은 차이

[입력 문서](../../../samples/issue10914/one-cell-row-list-table.hwp)와 [한컴 2020 Hancom PDF 인쇄본](../../../pdf/issue10914/one-cell-row-list-table-2020.pdf)을 96 DPI에서 비교한다. 지표는 2px 이웃의 색상 경계 보정 전 raw 실루엣 일치율이다. 소수 둘째 자리로 표시한 쪽별 값으로 판정한다. 아래 단위는 %다.

| 경로 | 쪽 | devel | 제출 | 원 head 재측정 | 통합 |
| --- | ---: | ---: | ---: | ---: | ---: |
| native | 1 | 100.00 | 100.00 | 100.00 | 100.00 |
| native | 3 | 98.61 | 98.60 | 98.61 | 98.61 |
| native | 5 | 87.17 | 100.00 | 100.00 | 100.00 |
| native | 7 | 29.11 | 100.00 | 100.00 | 100.00 |
| native | 8 | 29.35 | 100.00 | 100.00 | 100.00 |
| native | 10 | 32.56 | 99.57 | 99.63 | 99.63 |
| wasm | 1 | 98.95 | 100.00 | 98.95 | 98.95 |
| wasm | 3 | 98.58 | 98.58 | 98.58 | 98.58 |
| wasm | 5 | 87.33 | 100.00 | 100.00 | 100.00 |
| wasm | 7 | 29.05 | 99.96 | 100.00 | 100.00 |
| wasm | 8 | 29.50 | 100.00 | 100.00 | 100.00 |
| wasm | 10 | 32.27 | 99.52 | 99.44 | 99.44 |

원 PR 제출표 [Native](https://github.com/planet6897/rhwp/blob/c2a03b1fd9d5b2a4c09ca70466fd095165b802c3/mydocs/pr/assets/issue_10914/native/one-cell-row-list-table_silhouette.tsv) · [WASM](https://github.com/planet6897/rhwp/blob/c2a03b1fd9d5b2a4c09ca70466fd095165b802c3/mydocs/pr/assets/issue_10914/wasm/one-cell-row-list-table_silhouette.tsv).

[Native 전쪽](../assets/integration_10920_10946_20261227/table-native.tsv) · [fresh WASM 전쪽](../assets/integration_10920_10946_20261227/table-wasm.tsv). 임시 위치는 `output/pr-review/integration-10920-10946-20261227/claims-table/`다. [제출표보다 낮았던 쪽 재검사](../assets/integration_10920_10946_20261227/rechecked.tsv)에서 원 head와 통합 후보의 같은 환경 출력이 일치했다. 입력·인쇄본·글꼴 공급·실행 조건은 [통합 검증 기록](../assets/integration_10920_10946_20261227/README.md)에서 확인할 수 있다.

7쪽에서 고친 행의 쪽 소속과 10쪽에서 인쇄본보다 약 1.9px 위에 놓이는 잔차를 구분했다. 작성자가 조사한 비공개 말뭉치의 전체 검사 결과를 통합 검증 건수에 포함하지 않았다.

native 5쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/native/review_005.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/native/overlay_005.png)

native 7쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/native/review_007.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/native/overlay_007.png)

native 8쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/native/review_008.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/native/overlay_008.png)

native 10쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/native/review_010.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/native/overlay_010.png)

wasm 5쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/wasm/review_005.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/wasm/overlay_005.png)

wasm 7쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/wasm/review_007.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/wasm/overlay_007.png)

wasm 8쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/wasm/review_008.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/wasm/overlay_008.png)

wasm 10쪽 [나란히 보기](../assets/integration_10920_10946_20261227/table/wasm/review_010.png) · [겹쳐 보기](../assets/integration_10920_10946_20261227/table/wasm/overlay_010.png)

## 조판 원칙 준수 검토

| 확인 항목 | 근거 |
| --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 원격 CI와 별개로 통합 코드에서 관련 검사와 전체 회귀를 수행했다. |
| 기존 이슈와 선행 구현 | 기존 #10888에서 정한 마지막 조각의 여백과 새 한 행 표의 상자 높이를 중복 가산하지 않는지 대조했다. 하이퍼링크 시작 위치를 찾을 때 필드 시작 제어를 반영한다. 공백만 있는 줄과 책갈피가 있는 표는 줄의 실제 소속을 기준으로 구분한다. |
| 구현 일반성과 측정·배치 | 원본 저장 줄과 표의 실제 점유 영역을 확인했다. |
| 선행 PR 보존 | 기준 브랜치의 변경과 원 커밋을 충돌 없이 누적했다. |
| 최종 출력과 분할·줄 소속 | 표 안 쪽 경계 판정은 저장된 줄과 남은 물리 높이를 사용한다. 문서명과 임의의 쪽 보정값을 넣지 않았다. |
| 독립성·기준값·회귀 선행 조건 | 기존 보호 하한·골든 허용치는 그대로 유지했다. 데스크톱 인쇄본과 전쪽 비교표를 대조했다. |
| 확대 판독과 주장 범위 | 대표 그림과 전쪽 TSV를 위에 연결했다. |

## Merge 후 contributor PR comment 계획

planet6897님께 원 기여가 해결한 범위와 실제 검증 결과와 적용 범위을 설명한다. 통합 PR과 병합 SHA, CI, 이 검토 문서를 연결하고 반영 여부를 확인한 뒤 원 PR을 종료한다.
