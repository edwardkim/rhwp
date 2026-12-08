# 2026년 위기청소년 특별지원사업 계획(배포용)

구미시에서 2026-08-12에 공개했다. 공공누리 제1유형에 따라 원본 HWPX를 수록했다. 비교 PDF는 같은 원본의 한컴 2020 1-up 인쇄본이다. [공식 게시물](https://www.gumi.go.kr/wonpyeong1/board/post/view.do?bcIdx=1&idx=841074&mid=0201000000) · [HWPX 내려받기](https://www.gumi.go.kr/common/file/download.do?atchFileId=7DF545A978626C2332FC969B826EEBA561F43185F9DB05FEFB75CCE498DF3DC5&fileSn=125EB0AE64ED2AE7001CFD6CFA9E31E8) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- 원본은 13쪽이다. 문서 구성은 구역 1개, 표 26개, 도형 12개다. [원본 HWPX](../../../../../samples/hwpx/korean-government/gumi-youth-support-2026.hwpx) · [한컴 기준 PDF](../../../../../pdf/hwpx/korean-government/gumi-youth-support-2026-hwpx-2020.pdf) · [Print 영수증](print-receipt.json)
- 코드 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 2022 호환 인쇄 프로필로 전쪽을 96 DPI에서 대조했다. 같은 커밋의 WASM에 Binaryen 133 기본 최적화(`-O`)를 적용했다. 최저 일치율은 Native 94.18% (6쪽), WASM 98.69% (1쪽)였다. [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv)
- 지원 유형별 표의 행 높이와 셀 경계, 문장 줄 수, 지원 금액의 위치가 대응한다. 표 본문과 글머리의 글자 획에서 차이가 남았다. [Native 대조](native-p006-review.png) · [Native 오버레이](native-p006-overlay.png) · [WASM 대조](wasm-p001-review.png) · [WASM 오버레이](wasm-p001-overlay.png)
- 두 회귀 원장에 등록했다. [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv) · [IR 왕복 원장](../../../../../tests/fixtures/ir_field_sweep_baseline.tsv)

## 98% 미만 쪽 직접 대조

- Native 1쪽 (97.99%). 표제의 위·아래 가로줄과 신청접수에서 결정통보까지 네 칸의 테두리·화살표가 겹친다. 제목의 획 모양과 본문의 글자 폭에 차이가 있다.
- Native 4쪽 (97.66%). 지원금액·지급기준 두 회색 영역의 끝과 구분 제목, 유의사항의 시작이 대응한다. 금액 옆 설명과 굵은 글머리에서 획과 폭이 다르다.
- Native 5쪽 (96.48%). 학업지원·자립지원·사후관리와 하단 행정사항의 시작 줄, 일정 열의 항목 순서와 마지막 줄이 대응한다. 작은 본문의 한글·숫자 획 차이가 주로 보인다.
- Native 6쪽 (94.18%). 8개 지원 유형의 행과 구체적인 지원내용·지원금액·지원한도 열 경계가 대응한다. 각 셀의 여러 줄 설명과 글머리에 글자 폭과 획 차이가 있다.
