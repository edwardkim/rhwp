# #9432 단 오른쪽 어울림 표의 왼쪽 본문 배치

원 이슈의 재현 스크립트가 만드는 HWPX를 저장하고 한컴 2020 Print로 대조했다. 단 기준 `horzOffset`으로 정의된 표가 오른쪽에 있음에도 후속 LEFT LINE 1~3 문단이 표 아래로 이동했다. `square_table_left_lane_end`가 문단 기준 좌측 띠만 인정했다. 단 기준에서 실제 표의 왼쪽 외곽 경계와 저장 줄 띠가 일치하는 경우도 인식하도록 수정했다. 기존 문단 기준 계산은 보존한다.

입력 `samples/issue9432/right-square-table-left-lane.hwpx`, 정본 `pdf/issue9432/right-square-table-left-lane-2020.pdf`. 회귀 검사는 제목, 표와 후속 3줄의 수직·수평 관계 및 다음 표/문단의 경계를 검사한다.

Mac 최소 글꼴 집중 검사 PASS (`current-focused-v2.log`).
