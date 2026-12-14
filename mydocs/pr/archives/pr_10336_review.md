# PR #10336 CI 재사용 후보 조회 범위와 판정 보존

[PR #10336](https://github.com/edwardkim/rhwp/pull/10336)의 head `4b91d7c62ac6379d899f2ea3226084ff5fd4cd63`를 작업지시자 승인에 따라 [작성자가 직접 검토](https://github.com/edwardkim/rhwp/pull/10336#pullrequestreview-6334196465)했다. 검토 요청이나 보류 의견은 없었다. [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/49318106188)와 [최종 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/49324849256) 통과 후 일반 권한으로 [devel에 병합](https://github.com/edwardkim/rhwp/commit/ef992b45699ca62236994257d5f5799a645ceed6)했다. 병합 SHA는 `ef992b45699ca62236994257d5f5799a645ceed6`이고 트리 `fa3a04110812`는 시뮬레이션과 일치했다. 제품 코드와 조판은 변경하지 않았다.

SHA 단독 조회가 #9410의 범위 밖 성공을 재사용하는 문제를 확인했다. 기존 1,000건 경계와 후보 생성 시각이 겹치는 경우 원래 목록의 순서를 사용한다. 건수나 식별 정보가 불완전하면 전체 검사를 실행한다. 포크와 PR 생성 시각, 최신 시도, 필수 검사와 권한을 유지했다.

[경계 보호 실험](https://github.com/postmelee/rhwp/actions/runs/49302795100/job/151699241334)의 최근 후보 7건에서 API 호출은 80회에서 15회, 판정 합계는 117.671초에서 5.491초로 줄었다. 최종 구현에서 실제 응답을 재생한 9건의 판정이 모두 같았다. PR 자체는 실행 정의 변경으로 전체 검사를 수행했다. 재사용 시의 실제 PR 단축량은 후속 관측 대상이다.

로컬에서 Python 359개, Node 229개, 실행 시간 및 재사용 검사 420개와 actionlint를 통과했다. [정책 컨트롤러 시작 실패](https://github.com/edwardkim/rhwp/actions/runs/49318105574)는 같은 이벤트의 최근 10건에서 공통으로 관측됐다. 최종 정책 판정이 성공한 것을 별도로 확인했다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49329063978/job/151792876123)에서 병합 SHA 일치와 `published=true`를 확인했다. [자료 커밋](https://github.com/edwardkim/rhwp/commit/1e5932c1211b94c1130265c277859affe8c0fef1)은 `1e5932c1211b94c1130265c277859affe8c0fef1`이다. [부모 이슈 #9911](https://github.com/edwardkim/rhwp/issues/9911)은 운영 관측을 위해 유지한다.
