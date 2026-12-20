# 농촌진흥청 2025년 주요업무 추진계획

농촌진흥청이 공개한 업무계획이다. 공공누리 제1유형(출처표시)에 따라 원본 HWPX를 그대로 수록했다. [농촌진흥청 게시물](https://www.rda.go.kr/board/board.do?dataNo=100000807603&menu_id=rdb&mode=updateCnt&prgId=pln_mainbizQueryHis), [HWPX 내려받기](https://www.rda.go.kr/fileDownLoadDw.do?boardId=bizqueryhis&dataNo=100000807603&sortNo=0)

[원본 HWPX](rda-2025-work-plan.hwpx)의 21쪽은 21행 인라인 표에 그림과 설명을 배치한다. 한컴 인쇄의 표 높이는 원본의 67,917 HWPUNIT와 같다. 단일 행 셀의 저장 높이만 합하면 67,340 HWPUNIT이며, 두 병합 행의 높이 제약을 반영하면 표의 저장 높이와 일치한다. `27201dc202f`에서는 표 내부 행 경계가 [한컴 기준 PDF](rda-2025-work-plan-hwpx-2020.pdf)보다 최대 14px 어긋났다.

기준 PDF는 같은 HWPX를 한컴 2020 `11.0.0.9172`의 Hancom PDF로 1-up 인쇄한 21쪽 파일이다. [Print 영수증](print-receipt.json)

96 DPI와 2022 호환 인쇄 프로필로 전체 페이지를 비교했다. 수정 전 21쪽의 2px 내용 실루엣 일치율은 Native 78.28%, WASM 78.55%였다. [수정 전 Native TSV](before-native.tsv), [수정 전 WASM TSV](before-wasm.tsv)

수정 소스 `b24d3fa672217233708a8ac1f60b5ab2c4bbe2c7`의 Native Skia에서 21쪽 일치율은 99.41%였다. 1~20쪽 PNG는 수정 전과 바이트 단위로 일치한다. 수정 전 그림과 겹치던 숫자 `8`이 수정 후 트랙터 이미지 위에 드러난다. [수정 후 Native TSV](after-native.tsv), [21쪽 확대 비교](rda-p021-native-review.png), [겹침 비교](rda-p021-native-overlay.png)

같은 소스로 빌드한 Chromium WASM의 21쪽 일치율은 99.38%였고 나머지 20쪽 TSV 행은 수정 전과 같다. Native와 WASM의 전체 최저값은 수정 전후 같은 15쪽에서 각각 95.51%, 95.57%다. [수정 후 WASM TSV](after-wasm.tsv), [21쪽 확대 비교](rda-p021-wasm-review.png), [겹침 비교](rda-p021-wasm-overlay.png)

한컴 1-up 인쇄의 96 DPI 좌표에서 트랙터 그림 상단은 y=652.247px, 앞 숫자 베이스라인은 y=647.360px이다. 마지막 21행 표의 0부터 센 13행 3열 그림에만 저장 세로 오프셋을 바꿔 인쇄했다. −1128·−360·−120·0 HWPUNIT에서 21쪽 전체 픽셀은 각각 일치했다. +240에서는 그림이 1.598px 내려가고 숫자가 1.600px 올라갔다. 수정된 Native는 앞의 네 입력을 같은 그림 상단 y=652.853px, 숫자 베이스라인 y=647.253px에 두고 +240에서 각각 +1.6px와 −1.6px를 재현했다. [인쇄 좌표와 입력·출력 해시](picture-offset-print.tsv)

같은 Native 빌드의 행정업무운영 편람 383쪽 대조가 통과했다. 최저 일치율은 99.97%이며 보호 기준선 대비 하락한 쪽은 0쪽이다. [편람 전쪽 TSV](handbook-native.tsv)
