# 한국노동연구원 연구보고서의 마지막 표와 출처 문단

고용노동부가 공공누리 제1유형으로 공개한 한국노동연구원의 「2022년 전국노동조합 조직현황 분석」에서 마지막 표와 출처 문단을 발췌했다. 책임연구원은 조혁진이다. [국가정책연구포털 공식 게시물](https://www.nkis.re.kr/prism_api_info_view.do?otpSeq=0&popup=P&researchId=1490000-202300069) · [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

원본의 Scripts 저장소를 제외한 복제본에서 `rhwp extract-pages --from 34 --to 35`로 마지막 표와 출처 문단을 발췌했다. Scripts를 제거할 때 `DocInfo`, `BodyText/Section0`을 포함한 다른 28개 스트림의 길이와 SHA-256이 그대로 유지됐다. 발췌본에는 36행 8열 표와 저장 줄 다섯 개, 마지막 문단의 머리말·감추기 부호가 남아 있다. [발췌 HWP](../../../../tests/fixtures/kli-tail-pagination/extracted.hwp)

Windows 한컴오피스 2020 `11.0.0.9172`의 Hancom PDF 프린터로 발췌 HWP 전체를 원래 크기의 1-up으로 인쇄했다. 인쇄 처리에서 HWP를 전처리하지 않았다. [한컴 Print PDF](../../../../pdf/kli-tail-pagination/extracted-2020.pdf) · [입력 및 인쇄 영수증](print-receipt.json)

한컴 Print에서는 출처 다섯 줄이 마지막 표 아래에 있다. 수정 전 Native에서는 마지막 OECD 출처 줄이 두 번째 쪽으로 넘어갔다. 표의 마지막 행, 표 아래 다섯 줄과 OECD 줄을 같은 배율로 대조했다. 수정 후 Native Skia와 Chromium의 fresh WASM Canvas2D 모두 1쪽에서 다섯 줄을 같은 순서로 표시한다. 96 DPI, 2px 실루엣 허용 범위에서 전체 1쪽을 비교했다.

| 출력 | 전체 쪽 실루엣 일치율 | 비교 자료 |
| --- | ---: | --- |
| Native Skia | 99.95% | [전쪽 TSV](native.tsv) · [대조](native-review.png) · [오버레이](native-overlay.png) |
| WASM Canvas2D | 99.89% | [전쪽 TSV](wasm.tsv) · [대조](wasm-review.png) · [오버레이](wasm-overlay.png) |
