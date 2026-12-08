# 제1차 치유농업 연구개발 및 육성 종합계획(2022~2026) 2023년도 시행계획

농촌진흥청에서 2023-05-31에 공개했다. 공공누리 제1유형에 따라 원본 HWPX를 수록했다. 비교 PDF는 같은 원본의 한컴 2020 1-up 인쇄본이다. [공식 게시물](https://rda.go.kr/board/board.do?boardId=ancmtt&currPage=23&dataNo=100000787998&menu_id=pun&mode=updateCnt&prgId=nei_ancmttEntry) · [HWPX 내려받기](https://www.rda.go.kr/fileDownLoadDw.do?boardId=ancmtt&dataNo=100000787998&sortNo=1) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- 원본은 37쪽이다. 문서 구성은 구역 1개, 표 72개, 그림 4개, 도형 3개, 각주 1개다. [원본 HWPX](../../../../../samples/hwpx/korean-government/rda-care-farming-plan-2023.hwpx) · [한컴 기준 PDF](../../../../../pdf/hwpx/korean-government/rda-care-farming-plan-2023-hwpx-2020.pdf) · [Print 영수증](print-receipt.json)
- 코드 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 2022 호환 인쇄 프로필로 전쪽을 96 DPI에서 대조했다. 같은 커밋의 WASM에 Binaryen 133 기본 최적화(`-O`)를 적용했다. 최저 일치율은 Native 93.21% (33쪽), WASM 93.46% (33쪽)였다. [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv)
- 추진과제별 목표 표의 병합된 항목 셀, 행·열 경계와 목표 수치를 직접 비교했다. 조밀한 표 본문과 글머리의 글자 획에 차이가 남았다. [Native 대조](native-p033-review.png) · [Native 오버레이](native-p033-overlay.png) · [WASM 대조](wasm-p033-review.png) · [WASM 오버레이](wasm-p033-overlay.png)
- 두 회귀 원장에 등록했다. [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv) · [IR 왕복 원장](../../../../../tests/fixtures/ir_field_sweep_baseline.tsv)

## 98% 미만 쪽 직접 대조

- Native 6쪽 (97.71%). 추진성과 제목 띠와 소제목, 네모 글머리와 본문 시작 및 하단 쪽번호가 대응한다. 한글 본문과 작은 수치의 획 차이가 남았다.
- Native 26쪽 (95.68%). 전문인력 육성 제목, 요약 상자와 세 개 하위 항목의 줄 소속 및 시작 위치가 대응한다. 굵은 항목명의 기호와 글자 폭에서 차이가 보인다.
- Native 28쪽 (97.09%). 실태조사와 거버넌스 항목 각각의 번호 상자·밑줄·요약 상자가 대응한다. 항목 목록의 글자와 줄 끝의 획에 차이가 있다.
- Native 33쪽 (93.21%). 네 가지 대분류 병합 셀, 연도별 목표 열과 모든 가로 경계가 대응한다. 특히 작은 글씨의 실적·목표 수치와 한글 획에서 차이가 보인다.
- WASM 1쪽 (96.65%). 두 줄 제목과 파란 띠, 발행일, 농촌진흥청 로고 배치가 대응한다. 제목과 날짜의 글자 획과 폭에 차이가 남았다.
- WASM 28쪽 (97.33%). 구획 3-1과 3-2의 대제목 바, 요약 상자의 위치와 테두리, 글머리, 본문과 주석의 줄바꿈, 쪽 번호가 대응한다. 본문 획과 점선 테두리의 밝기에 차이가 남았다.
- WASM 33쪽 (93.46%). 붙임 제목, 병합된 과제 유형 셀, 세 목표 열과 행 경계, 수치의 표 내 셀 배치가 대응한다. 촘촘한 본문 글자 획에 차이가 남았다.
