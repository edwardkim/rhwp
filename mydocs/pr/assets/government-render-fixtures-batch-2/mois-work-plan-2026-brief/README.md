# 행정안전부 주요업무 추진계획 발표

행정안전부에서 2025-12-17에 공개했다. 공공누리 제1유형에 따라 원본 HWPX를 수록했다. 비교 PDF는 같은 원본의 한컴 2020 1-up 인쇄본이다. [공식 게시물](https://www.mois.go.kr/frt/bbs/type010/commonSelectBoardArticle.do?bbsId=BBSMSTR_000000000008&nttId=122497) · [HWPX 내려받기](https://www.mois.go.kr/cmm/fms/FileDown.do?atchFileId=FILE_0014136882EEs89&fileSn=0) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- 원본은 7쪽이다. 문서 구성은 구역 1개, 표 5개, 그림 6개다. [원본 HWPX](../../../../../samples/hwpx/korean-government/mois-work-plan-2026-brief.hwpx) · [한컴 기준 PDF](../../../../../pdf/hwpx/korean-government/mois-work-plan-2026-brief-hwpx-2020.pdf) · [Print 영수증](print-receipt.json)
- 코드 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`의 2022 호환 인쇄 프로필로 전쪽을 96 DPI에서 대조했다. 같은 커밋의 WASM에 Binaryen 133 기본 최적화(`-O`)를 적용했다. 최저 일치율은 Native 99.95% (6쪽), WASM 99.92% (1쪽)였다. [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv)
- 본문 각 문단의 줄 수, 인용문과 붙임 목록의 위치를 대조했다. [Native 대조](native-p006-review.png) · [Native 오버레이](native-p006-overlay.png) · [WASM 대조](wasm-p001-review.png) · [WASM 오버레이](wasm-p001-overlay.png)
- 두 회귀 원장에 등록했다. [한컴 기준 쪽수 원장](../../../../../tests/fixtures/oracle_page_count_baseline.tsv) · [IR 왕복 원장](../../../../../tests/fixtures/ir_field_sweep_baseline.tsv)
