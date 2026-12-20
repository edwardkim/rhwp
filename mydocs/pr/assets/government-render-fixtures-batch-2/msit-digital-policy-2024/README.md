# 윤석열 정부 과학기술·디지털 분야 성과 및 향후 계획

과학기술정보통신부에서 2024-11-15에 공개했다. 공공누리 제1유형에 따라 원본 HWPX를 수록했다. 비교 PDF는 같은 원본의 한컴 2020 1-up 인쇄본이다. [공식 게시물](https://www.msit.go.kr/bbs/view.do?bbsSeqNo=94&mId=113&mPid=238&nttSeqNo=3185123&sCode=user) · [HWPX 내려받기](https://www.msit.go.kr/ssm/file/fileDown.do?atchFileNo=47649&fileOrd=3) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- 원본은 17쪽이다. 문서 구성은 구역 1개, 표 39개, 그림 30개, 도형 2개다. [원본 HWPX](../../../../../samples/hwpx/korean-government/msit-digital-policy-2024.hwpx) · [한컴 기준 PDF](../../../../../pdf/hwpx/korean-government/msit-digital-policy-2024-hwpx-2020.pdf) · [Print 영수증](print-receipt.json)
- 코드 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 2022 호환 인쇄 프로필로 전쪽을 96 DPI에서 대조했다. 같은 커밋의 WASM에 Binaryen 133 기본 최적화(`-O`)를 적용했다. 최저 일치율은 Native 97.02% (1쪽), WASM 93.19% (1쪽)였다. [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv)
- 표지의 두 줄 제목, 구분선, 그라데이션, 기관 로고 배치를 대조했다. 남은 차이는 주로 표지 글자 획이다. [Native 대조](native-p001-review.png) · [Native 오버레이](native-p001-overlay.png) · [WASM 대조](wasm-p001-review.png) · [WASM 오버레이](wasm-p001-overlay.png)
- 두 회귀 원장에 등록했다. [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv) · [IR 왕복 원장](../../../../../tests/fixtures/ir_field_sweep_baseline.tsv)

## 98% 미만 쪽 직접 대조

- Native 1쪽 (97.02%). 두 줄 제목의 중앙 정렬, 위·아래 구분선과 그라데이션, 발행월과 기관 로고가 대응한다. 차이는 대부분 굵은 제목의 글자 너비·획에 있다.
- WASM 1쪽 (93.19%). 표지의 엠바고 문구, 별첨 표지, 제목 두 줄과 붉은 구분선, 로고, 발행 월의 위치가 대응한다. 제목과 날짜 글자의 획 두께에 차이가 남았다.
