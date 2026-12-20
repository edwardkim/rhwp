# 목차 대조에서 사용한 글꼴

입력은 `samples/issue9217/research-task-order-toc-shadow.hwp`, 기준은
`pdf/issue10359/research-task-order-toc-shadow-hancom2020.pdf`입니다.
표지 1쪽의 기준 PDF 제목은 `HYwulB`를 사용합니다. 제목 글꼴을 공급하기 전에는
브라우저에서 획이 가는 대체 글꼴로 그렸으며 93.16%였습니다. `HYWULB.TTF`를 공급한
뒤 제출값과 같은 99.99%가 나왔습니다.

2쪽의 점선은 문서의 한양중고딕으로 지정된 U+2026 말줄임표를 반복한 것입니다.
검증에 쓰던 `ENJGT-small.otf`에는 U+2026이 없어 브라우저가 맑은 고딕의 말줄임표를
그렸습니다. 22.67px 글자에서 두 글립의 윤곽 높이 차이가 약 6px였습니다. 같은
글꼴의 전체판 `ENJGT.otf`를 쓰자 88.61%에서 제출값과 같은 99.87%로 올랐습니다.

[1쪽 리뷰](wasm/toc/review_001.png) · [오버레이](wasm/toc/overlay_001.png) ·
[2쪽 리뷰](wasm/toc/review_002.png) · [오버레이](wasm/toc/overlay_002.png)

두 파일을 같은 조건으로 원 PR `c600a54b08c45e83baf23c04456d235309a427c3`와
통합 후보 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`에 공급했습니다. 이 Mac의
Chrome에서 Native CLI를 메타데이터 조회에만 사용하고 두 WASM 패키지를 독립 빌드했습니다.
14쪽의 공식 raw 표시값에서 하락한 쪽은 0쪽입니다.
[동일 조건 전쪽 대조](toc-matched-fonts.json) · [통합판 전쪽 TSV](wasm/toc/silhouette.tsv)
