# 농촌진흥청 2025년 열대거세미나방 예찰방제 매뉴얼

농촌진흥청 재해대응과가 2025년 3월 31일 공개한 38쪽 매뉴얼이다. 게시물에 표시된 공공누리 제1유형(출처표시)에 따라 첨부 원본과 그 일부를 발췌한 테스트 문서를 수록했다. [공개 게시물](https://www.rda.go.kr/board/board.do?boardId=openinfoboard&dataNo=100000801887&menu_id=opp&mode=updateCnt&prgId=opp_openinfoboard) · [첨부 원본](https://www.rda.go.kr/fileDownLoadDw.do?boardId=openinfoboard&dataNo=100000801887&sortNo=0) · [이용 조건](https://www.kogl.or.kr/info/licenseType1.do)

[원본 HWPX](../../../../samples/hwpx/crop-protection/rda-pest-scouting-manual-2025.hwpx)를 한컴 2020 11.0.0.9172의 Hancom PDF로 한 장에 한 쪽씩 인쇄했다. 원본 및 두 발췌본의 영수증에 입력·출력 파일의 SHA-256을 기록했다. [기준 PDF](../../../../pdf/hwpx/crop-protection/rda-pest-scouting-manual-2025-hwpx-2020.pdf) · [인쇄 영수증](print-receipt.json)

실물 3쪽의 ‘매뉴얼 적용 기본원칙’에서 묶음 도형 안 본문 세 문단은 각각 2줄, 3줄, 3줄이며 쪽 번호는 숨겨진다. 한컴 2024에서도 같은 결과를 확인했다. 첫 글상자의 감추기 부호 하나를 지운 뒤 한컴 2020에서 다시 인쇄하면 줄 끝과 전체 쪽수는 유지되고 3쪽에만 쪽 번호가 나타난다.

한컴 2020 인쇄본과 96 DPI에서 대조한 원본 3쪽 일치율은 Native 99.98%, 최적화 WASM 99.50%다. 두 경로의 7쪽 번호 상자와 3쪽 본문을 회귀 검사한다. 23쪽 ‘참고자료’ 제목에는 원본 HY헤드라인M의 획과 대체 글꼴의 획 차이가 있다. 이 쪽의 수정 전후 WASM 이미지 SHA-256은 같다.

회귀 검사는 발췌본에서 감추기 부호의 쪽별 상태와 편집·해제, 두 쪽에서 반복한 세 문단의 여덟 줄 끝을 확인한다. [발췌본 설명](../../../../tests/fixtures/group-text-page-hide/README.md)

7쪽에 있는 네 개의 번호 상자는 한컴에서 회전하지 않은 한 변 10.5 mm 사각형으로 인쇄된다. 원본에 저장된 45도 회전과 배율 행렬의 역회전은 서로 상쇄된다. 테스트는 최종 배치의 방향과 두 변의 크기를 확인한다.

원본의 인쇄 설정은 모아찍기다. 쪽수는 한컴에서 한 장에 한 쪽으로 다시 인쇄한 PDF를 기준으로 실물 테스트에서 확인한다.

19쪽 중간 칸의 중첩 표는 원본 저장 줄의 앞 간격 300 HWPUNIT를 보존한다. 바깥 셀, 자식 표의 높이와 아래쪽 여백을 함께 검사한다. [원본 전쪽 대조](print-comparison.json) · [차이가 남은 쪽의 판독](print-review.md)
