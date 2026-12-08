# 2026년 지역사회서비스투자사업 신청서식

용인시에서 2025-12-19에 공개했다. 공공누리 제1유형에 따라 원본 HWPX를 수록했다. 비교 PDF는 같은 원본의 한컴 2020 1-up 인쇄본이다. [공식 게시물](https://www.yongin.go.kr/user/bbs/BD_selectBbs.do?q_bbsCode=1001&q_bbscttSn=20251219141257941) · [HWPX 내려받기](https://www.yongin.go.kr/component/file/ND_fileDownload.do?q_fileSn=486422&q_fileId=010cccc7-d9db-45cd-8803-a570f7096321) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- 원본은 8쪽이다. 문서 구성은 구역 1개, 표 9개다. [원본 HWPX](../../../../../samples/hwpx/korean-government/yongin-local-service-2026.hwpx) · [한컴 기준 PDF](../../../../../pdf/hwpx/korean-government/yongin-local-service-2026-hwpx-2020.pdf) · [Print 영수증](print-receipt.json)
- 코드 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 2022 호환 인쇄 프로필로 전쪽을 96 DPI에서 대조했다. 같은 커밋의 WASM에 Binaryen 133 기본 최적화(`-O`)를 적용했다. 최저 일치율은 Native 97.80% (4쪽), WASM 97.59% (4쪽)였다. [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv)
- 신청서의 세로 테두리와 동의 항목·서명란의 경계가 대응한다. 작은 본문과 굵은 제목의 글자 획에 차이가 남았다. [Native 대조](native-p004-review.png) · [Native 오버레이](native-p004-overlay.png) · [WASM 대조](wasm-p004-review.png) · [WASM 오버레이](wasm-p004-overlay.png)
- 두 회귀 원장에 등록했다. [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv) · [IR 왕복 원장](../../../../../tests/fixtures/ir_field_sweep_baseline.tsv)

## 98% 미만 쪽 직접 대조

- Native 4쪽 (97.80%). 개인정보 수집·제공 동의서의 외곽, 아래 동의란 두 구획과 서명란, 날짜 및 항목 소속이 대응한다. 항목 제목 글자 폭과 획에 차이가 있다.
- WASM 4쪽 (97.59%). 개인정보 동의서의 문단 줄 수와 구획 테두리, 체크박스 및 하단 서명란 위치가 대응한다. 제목의 글자 폭과 작은 글자의 획에 차이가 남았다.
