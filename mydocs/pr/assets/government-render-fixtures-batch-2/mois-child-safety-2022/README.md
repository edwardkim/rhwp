# 정부, 어린이안전을 위한 교통·식품 등 6대 역점 분야 발표

행정안전부에서 2022-08-12에 공개했다. 공공누리 제1유형에 따라 원본 HWPX를 수록했다. 비교 PDF는 같은 원본의 한컴 2020 1-up 인쇄본이다. [공식 게시물](https://mois.go.kr/frt/bbs/type010/commonSelectBoardArticle.do?bbsId=BBSMSTR_000000000008&nttId=94034) · [HWPX 내려받기](https://mois.go.kr/cmm/fms/FileDown.do?atchFileId=FILE_00111633QWyOkwn&fileSn=0) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- 원본은 8쪽이다. 문서 구성은 구역 1개, 표 8개, 그림 6개, 도형 1개다. [원본 HWPX](../../../../../samples/hwpx/korean-government/mois-child-safety-2022.hwpx) · [한컴 기준 PDF](../../../../../pdf/hwpx/korean-government/mois-child-safety-2022-hwpx-2020.pdf) · [Print 영수증](print-receipt.json)
- 코드 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 2022 호환 인쇄 프로필로 전쪽을 96 DPI에서 대조했다. 같은 커밋의 WASM에 Binaryen 133 기본 최적화(`-O`)를 적용했다. 최저 일치율은 Native 96.61% (6쪽), WASM 97.50% (6쪽)였다. [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv)
- 어린이안전 추진전략 도표의 색 채움, 연결 화살표, 칸과 라벨을 대조했다. 색상 경계 보정 후 Native 6쪽은 99.56%였다. [Native 대조](native-p006-review.png) · [Native 오버레이](native-p006-overlay.png) · [WASM 대조](wasm-p006-review.png) · [WASM 오버레이](wasm-p006-overlay.png)
- 두 회귀 원장에 등록했다. [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv) · [IR 왕복 원장](../../../../../tests/fixtures/ir_field_sweep_baseline.tsv)

## 98% 미만 쪽 직접 대조

- Native 6쪽 (96.61%). 어린이안전 종합계획 도표의 상단 비전·목표, 중점 추진목표 여섯 칸, 정책과제와 하단 추진체계의 테두리 및 화살표 위치가 대응한다. 작은 도표 글자의 획 차이가 남았다.
- WASM 6쪽 (97.50%). 비전과 목표, 6개 분야의 카드를 잇는 화살표, 세로로 정렬된 정책 과제와 추진체계의 테두리 및 글자 줄 수가 대응한다. 화살표 안의 가는 색 경계와 도표 글자의 획에 차이가 남았다.
