# #9432 단 오른쪽 어울림 표의 왼쪽 본문 배치

원 이슈의 재현 스크립트가 만드는 HWPX를 저장하고 한컴 2020 Print로 대조했다. 단 기준 `horzOffset`으로 정의된 표가 오른쪽에 있음에도 후속 LEFT LINE 1~3 문단이 표 아래로 이동했다. `square_table_left_lane_end`가 문단 기준 좌측 띠만 인정했다. 단 기준에서 실제 표의 왼쪽 외곽 경계와 저장 줄 띠가 일치하는 경우도 인식하도록 수정했다. 기존 문단 기준 계산은 보존한다.

입력 `samples/issue9432/right-square-table-left-lane.hwpx`, 정본 `pdf/issue9432/right-square-table-left-lane-2020.pdf`. 회귀 검사는 제목, 표와 후속 3줄의 수직·수평 관계 및 다음 표/문단의 경계를 검사한다.

Mac 최소 글꼴 집중 검사 PASS (`current-focused-v2.log`).

후속 Native 1쪽 진단에서 표의 실제 위치만 283HU 위로 어긋났다(58.35%). 단 기준 오프셋과 저장 왼쪽 띠가 동일 경계를 증명하므로 표의 위 바깥여백도 실제 프레임 원점에 반영했다. 158.71px의 명시적 좌표 검사를 추가해 Mac 최소 글꼴 및 native-skia 집중 회귀 PASS (`9432-margin-focused.log`).
