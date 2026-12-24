# #10737~#10741 통합 검토와 누름틀 표시 보정

기준은 `upstream/devel`의 `9d2e46f571a807911d75e774b0126846f0c8a79e`다. `review/integration-10737-table-layout-hwpx`에 원 PR 10개의 고유 커밋 26개를 적용했다. #10769에 포함된 #10766의 두 커밋은 한 번만 반영했다. 누적 병합 시뮬레이션과 실제 트리가 모두 일치했다. 보정 전 후보는 `64b8a95918bbbee3605a1a29e3478db07351bd17`이다.

## #10764의 빈 누름틀과 뒤 문장

[원 PR #10764](https://github.com/edwardkim/rhwp/pull/10764)의 충돌 검사는 서로 다른 두 값의 저장을 거부한다. 이 PR에 포함된 `samples/docs1285/3066565.hwpx`는 별도로 편집 화면의 용지 이탈을 재현한다. `rhwp layout-anomaly samples/docs1285/3066565.hwpx --json`에서 표 오른쪽 끝이 용지보다 81.09px 멀다. `export-render-tree`로 확인한 칸의 첫 줄은 88.1~698.8px이고, 안내문 두 개가 들어간 뒤 마지막 본문 조각은 332.5~874.8px까지 이어진다.

[#6111](https://github.com/edwardkim/rhwp/issues/6111)의 `2f52a1fad7`은 줄 경계 중복을 막고, [#6862](https://github.com/edwardkim/rhwp/issues/6862)의 `2654f506ab`은 칸 안 안내문을 줄 폭에 맞게 나눴다. [#10543의 #7793 보정](../pr/assets/issues-oldest-batch06-20261219/issues/issue_7793_review.md)은 안내문 뒤 글자를 밀고 접힌 안내문 높이를 행에 반영한다. 기존 검사에는 안내문이 한 줄에 들어가지만 뒤 문장이 들어가지 않는 경우가 없다.

`layout_click_here_and_bookmark_markers`는 안내문만으로 줄이 넘칠 때 다음 줄을 예약한다. 뒤에 붙는 문장까지 포함한 가용 폭은 검사하지 않는다. 편집 화면에서 뒤 문장에 필요한 폭도 계산하고, 같은 줄에 들어가지 않으면 다음 줄로 넘길 수 있는지 확인한다. 본래 글자 순서, 칸 안 포함 관계, 행 높이, 인쇄 위치와 안내문을 삭제한 뒤의 위치를 확인한다. 화면 이탈이 해소된 뒤에만 신규 표본의 이탈 원장 등록을 제거한다.

## #10778 대조 자료

[원 PR #10778](https://github.com/edwardkim/rhwp/pull/10778)의 한컴 2022 인쇄본은 참고용이다. 같은 HWPX를 한컴 2024로 인쇄해 [기준 PDF](../../pdf/issue10774/nested_tac_picture_followed_by_text-hwpx-2024.pdf)를 확보했다. 원본 SHA-256은 `bdb1457090fb15f2c50dec3f93a8047b5a20a6c531cdb74939bf793f0949c89d`이고 PDF는 `2fcdb71cb8e0eb7493eb8370f782a6579ded20a04bf7fa82bfcb86a8e7222992`다. MCP 결과는 한컴 13.0.0.4225, `pdf_print_method=0`, `hancom2024_pdf_driver_one_up`이다. 한컴 2024 조판으로 Native의 1쪽을 측정한 결과 100.00%였다.

## 오래된 이슈의 확인 범위

[#8127](https://github.com/edwardkim/rhwp/issues/8127)은 10월 21일 착수 이후 연결 PR과 진행 기록이 없어 [대신 진행한다는 댓글](https://github.com/edwardkim/rhwp/issues/8127#issuecomment-8037864961)을 남겼다. 현재 Studio는 `index.html`에서 `main.ts`를 바로 불러온다. 기존 law 서버의 세션 응답·로그인 경로·CORS 계약까지 확인해야 한다.

[#10384](https://github.com/edwardkim/rhwp/issues/10384)는 원본을 공개할 수 없어 #10774의 합성 문서에서 저장 줄 없는 그림을 문단 기준 자리차지로 바꾸고 오프셋을 0과 18969 HU로 비교했다. 두 경우 모두 세 그림의 가로 원점이 127.0px였다. 원래 신고의 합성 줄 조건을 재현할 때까지 개선 건수에 넣지 않는다.


## #9005 영수증의 가운데 정렬과 #10764 후속 문장

후보 `370c7e75a6`의 전체 회귀에서 [#9005](https://github.com/edwardkim/rhwp/issues/9005) 영수증의 세 번째 행이 9.33px에서 18.67px로 늘었다. `samples/issue-986-receipt.hwp`는 가운데 정렬된 짧은 항목 두 개 사이에 안내문이 있다. `samples/docs1285/3066565.hwpx`는 양쪽 정렬로 본문이 칸 오른쪽 끝까지 이어진다. 두 문서 모두 저장 줄이 두 개이고 안내문 잔재가 있어 이 조건으로 구분할 수 없다.

`9fb69b2ccb`의 뒤 문장 이동은 안내문 너비를 더한 뒤 정렬 보정 전에 새 행을 예약했다. 가운데 정렬과 오른쪽 정렬의 기존 안내문 이동을 유지하고, 보정 여백이 없는 문단에 뒤 문장 이동을 적용한다. 기존 #9005 행 높이·아래 표 위치 검사와 #7793의 새 문장·인쇄 위치 검사를 그대로 사용한다.
