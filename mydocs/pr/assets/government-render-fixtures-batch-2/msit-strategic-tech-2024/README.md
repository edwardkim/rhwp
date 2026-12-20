# 대한민국 과학기술주권 청사진, 제1차 국가전략기술 육성 기본계획 수립

과학기술정보통신부에서 2024-08-26에 공개했다. 공공누리 제1유형에 따라 원본 HWPX를 수록했다. 비교 PDF는 같은 원본의 한컴 2020 1-up 인쇄본이다. [공식 게시물](https://www.msit.go.kr/bbs/view.do?bbsSeqNo=94&mId=113&nttSeqNo=3184844) · [HWPX 내려받기](https://www.msit.go.kr/ssm/file/fileDown.do?atchFileNo=46765&fileOrd=1) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- 원본은 13쪽이다. 문서 구성은 구역 2개, 표 25개, 그림 13개다. [원본 HWPX](../../../../../samples/hwpx/korean-government/msit-strategic-tech-2024.hwpx) · [한컴 기준 PDF](../../../../../pdf/hwpx/korean-government/msit-strategic-tech-2024-hwpx-2020.pdf) · [Print 영수증](print-receipt.json)
- 코드 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 2022 호환 인쇄 프로필로 전쪽을 96 DPI에서 대조했다. 같은 커밋의 WASM에 Binaryen 133 기본 최적화(`-O`)를 적용했다. 최저 일치율은 Native 98.02% (9쪽), WASM 97.59% (11쪽)였다. [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv)
- 전략기술 사업화 본문의 단원 제목 띠와 문단 줄바꿈, 대표 사례 표의 위치, 작은 보충 설명의 글줄을 대조했다. [Native 대조](native-p009-review.png) · [Native 오버레이](native-p009-overlay.png) · [WASM 대조](wasm-p011-review.png) · [WASM 오버레이](wasm-p011-overlay.png)
- 두 회귀 원장에 등록했다. [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv) · [IR 왕복 원장](../../../../../tests/fixtures/ir_field_sweep_baseline.tsv)

## 98% 미만 쪽 직접 대조

- WASM 9쪽 (97.99%). 세 소제목과 글머리, 본문의 줄바꿈, 가운데 사례 표의 테두리와 두 줄 위치가 대응한다. 굵은 글자와 작은 괄호 설명의 획·폭에 차이가 남았다.
- WASM 11쪽 (97.59%). 번호가 붙은 소제목과 파란 제목 띠, 가운데 설명 상자, 하단 세 패널의 테두리·셀 구분·항목 위치가 대응한다. 문단 속 숫자와 세부 라벨의 글자 획에 차이가 남았다.
