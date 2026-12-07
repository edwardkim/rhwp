# 행정안전부 2025년 주요업무 추진계획

행정안전부가 2025년 1월에 공개한 업무계획이다. 공공누리 제1유형(출처표시)에 따라 원본 HWPX를 그대로 수록했다. [행정안전부 게시물](https://www.mois.go.kr/frt/bbs/type010/commonSelectBoardArticle.do?bbsId=BBSMSTR_000000000008&nttId=115118), [HWPX 내려받기](https://www.mois.go.kr/cmm/fms/FileDown.do?atchFileId=FILE_00133287gAVvUS3&fileSn=0)

[원본 HWPX](mois-2025-work-plan.hwpx)의 2쪽 추진과제 그림은 표의 마지막 행에서 세 열을 차지한다. 셀이 가운데 정렬이므로 그림 높이와 위아래 안 여백을 제외한 공간이 그림의 양쪽에 같은 크기로 남는다. `27201dc202f`의 그림 시작 위치는 약 102.5px였고, [한컴 기준 PDF](mois-2025-work-plan-hwpx-2020.pdf)는 약 121.0px에 그림을 배치했다. 차이는 셀 안쪽의 남은 높이 절반인 18.55px다.

기준 PDF는 같은 HWPX를 한컴 2020 `11.0.0.9172`의 Hancom PDF로 1-up 인쇄한 16쪽 파일이다. [Print 영수증](print-receipt.json)

96 DPI와 2022 호환 인쇄 프로필로 전체 페이지를 비교했다. 수정 전 2쪽의 2px 내용 실루엣 일치율은 Native와 WASM 모두 42.47%였다. [수정 전 Native TSV](before-native.tsv), [수정 전 WASM TSV](before-wasm.tsv)

수정 소스 `0102d3b16c332062a28099eccc986b3256c336c7`의 release-test Native Skia 출력에서 그림 시작 위치가 121.1px로 이동했다. 2쪽 일치율은 99.97%, 16쪽 최저값은 99.06%이며 나머지 15쪽의 Native PNG가 바이트 단위로 일치했다. [수정 후 Native TSV](after-native.tsv), [2쪽 확대 비교](mois-p002-native-review.png), [겹침 비교](mois-p002-native-overlay.png)

같은 소스에서 새로 빌드한 WASM의 2쪽 일치율은 99.98%이고 16쪽 최저값은 98.92%였다. 2쪽에서만 픽셀이 바뀌었다. [수정 후 WASM TSV](after-wasm.tsv), [2쪽 확대 비교](mois-p002-wasm-review.png), [겹침 비교](mois-p002-wasm-overlay.png)

같은 소스의 release-test Native Skia로 행정업무운영 편람 383쪽을 정본과 대조했다. 최저 일치율은 99.97%이고 보호 기준보다 하락한 쪽은 0쪽이다. [편람 전쪽 Native TSV](handbook-native.tsv)
