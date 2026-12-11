# 농촌진흥청 민원행정 추진계획 인쇄 비교

농촌진흥청 고객지원담당관실이 2026년 6월 11일 공개한 「2026년 민원행정 및 제도개선 추진계획」에 공공누리 제1유형이 적용된다. 두 쪽 경계 재현본은 원본 HWPX의 9번 구역에서 발췌했다. [농촌진흥청 원문](https://rda.go.kr/board/board.do?boardId=openinfoboard&dataNo=100000812838&mode=updateCnt&prgId=opp_openinfoboard) · [발췌 변경 사항](../../../../tests/fixtures/rda-inline-heading-width-boundary.md)

| 입력 | SHA-256 | 독립 Print 쪽수 |
| --- | --- | ---: |
| [전체 원본 HWPX](../../../../samples/hwpx/rural-administration/rda-administration-2026.hwpx) | `3605c0146f6bf0e35a771c960d7ab6e7f392ffde52b5135a2ca971f2b60e40e5` | 63 |
| [원본 한컴 2020 Print](../../../../pdf/hwpx/rural-administration/rda-administration-2026-hwpx-2020.pdf) | `13361027e5e761bd4e7330f989d8118b1dd1dc0090f7ea0a278455422cb8c5d3` | 63 |
| [폭 경계 재현본 HWPX](../../../../tests/fixtures/rda-inline-heading-width-boundary.hwpx) | `55847c9509dc1597caed40373591c73e249a077475dec4586ffc236d542e9031` | 2 |
| [재현본 한컴 2020 Print](rda-inline-heading-width-boundary-hwpx-2020.pdf) | `40ef0259fa60801af953d56bbc805fec2b2f8a27f6bdc158c11bcc8905eae42f` | 2 |

인쇄 제품, 작업 번호, 옵션, 다운로드 해시는 독립 인쇄 영수증에 남겼다. [독립 인쇄 영수증](print-receipts.json) · [원본 사용 조건](source-attribution.json)

## Native와 fresh WASM 실측

96 DPI, 조판 호환 2022에서 색상 경계 보정 전 2px 실루엣을 측정했다. 대상 원본은 Native와 fresh WASM이 모두 독립 인쇄의 63쪽과 일치한다. 기준 `devel`과 수정 renderer의 Git SHA, 엔진별 바이너리 SHA와 전쪽 TSV를 함께 기록했다. [측정 매니페스트](validation-20261211/render-and-layout.json) · [기준 Native 원본 TSV](validation-20261211/native-current-devel-rda.tsv) · [수정 Native 원본 TSV](validation-20261211/native-rda.tsv) · [기준 WASM 원본 TSV](validation-20261211/wasm-current-devel-rda.tsv) · [수정 WASM 원본 TSV](validation-20261211/wasm-rda.tsv)

실측 기준으로 고정한 `devel` `3e53eba9f0a6927fda711d01a16ddcdc4bd1b1ed`의 원본 Native는 62쪽이고 수정판은 63쪽이다. Native 97% 미만은 18쪽에서 0쪽으로 줄었고 물리 7쪽은 96.13%에서 98.72%로 올랐다. 같은 기준 fresh WASM의 97% 미만은 20쪽에서 3쪽으로 줄었다. 문단의 쪽 소속이 달라지는 구간도 독립 인쇄의 물리 쪽 번호로 대조했다.

| 문서 | 쪽수 | Native 최저 | Fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| 농촌진흥청 전체 원본 | 63 | 97.03% | 96.42% |
| 폭 경계 재현본 | 2 | 99.79% | 99.74% |
| HWP 2022 보호 문서 `sample16` | 64 | 99.65% | 99.53% |

원본 53쪽에서 제목과 끝 인라인 도형이 저장 폭을 넘으면 두 줄로 조판하고 이어지는 본문을 인쇄본과 같은 54쪽에 배치한다. 별도 인쇄한 5,020 HU 폭에서는 제목과 도형이 한 줄에 들어가고 5,022 HU 폭에서는 줄을 넘긴다. 도형 배치에 필요한 높이가 저장 줄 높이보다 큰 문단의 저장 조판을 유지해 `sample16` 41쪽 제목을 한 줄에 배치한다. [53쪽 Native 비교](validation-20261211/native-rda-p053-review.png) · [53쪽 WASM 비교](validation-20261211/wasm-rda-p053-review.png) · [54쪽 본문 비교](validation-20261211/native-rda-p054-review.png) · [원본 제목·본문 소속 변화](validation-20261211/rda-layout-transition.json) · [독립 제목 폭 측정](hancom-2020-width-threshold.tsv) · [`sample16` 제목과 쪽수 비교](validation-20261211/sample16-layout-comparison.json)

1쪽 표지 그림의 (396, 90)–(717, 133), 7쪽 차트의 (77, 774)–(716, 998) 픽셀 영역을 96 DPI에서 채널별로 비교했다. 두 영역 전체가 Native와 WASM 각각에서 독립 인쇄와 RGB 일치한다. 7쪽 차트는 895×347 BMP이며 원본의 자르기 경계와 출력 PDF의 clip, 독립 인쇄가 사용하는 JPEG 전송을 대조해 구현했다. [1쪽 그림 비교](validation-20261211/native-rda-p001-review.png) · [7쪽 차트 비교](validation-20261211/native-rda-p007-review.png) · [두 인쇄본의 clip과 인코딩](original-page07-print-encoding.tsv) · [잘린 BMP 실측 대조군](measurement-inputs/cropped-bmp-print-window.md)

## 98% 미만 글꼴 차이

원본 Native에는 97% 미만인 쪽이 없다. Fresh WASM의 97% 미만은 1·9·13쪽이다. 각 백엔드에서 98% 미만인 모든 쪽의 미대응 픽셀이 독립 인쇄 어절 및 엔진 TextRun 상자에서 2px 이내에 있다. [Native 전체 미대응 집계](validation-20261211/native-residual-text.tsv) · [WASM 전체 미대응 집계](validation-20261211/wasm-residual-text.tsv)

1쪽 ‘행’은 인쇄 PDF의 `H2hdrM`과 Chromium의 실제 대체 face `HCRDotum`으로 그려진다. 9쪽 ‘민’과 13쪽 ‘영’의 인쇄 PDF에는 `H2hdrM`과 Type 3 프로그램이 쓰였고 같은 글리프에 대한 Canvas 요청에서는 `HCRDotum`과 `NotoSerifCJKkr-Regular`가 관측됐다. Native의 대체 face와 공급 프로그램 목록을 별도 기록했다. 이 관측에 사용한 PNG는 전쪽 실측 PNG와 SHA-256이 같고, 같은 소속 줄·문단에 있는 글자를 같은 배율로 확대했다. [실제 선택 영수증](validation-20261211/residual-fonts/observed-fonts.json) · [1쪽 확대](validation-20261211/residual-fonts/p001.png) · [9쪽 확대](validation-20261211/residual-fonts/p009.png) · [13쪽 확대](validation-20261211/residual-fonts/p013.png) · [Native 공급 파일](validation-20261211/native-supplied-fonts.json) · [WASM 공급 파일](validation-20261211/wasm-supplied-fonts.json)

## 보호 문서와 회귀

Native 행정업무운영 편람 383쪽의 기준 대비 하락은 0쪽이며, 기여자 공통 네 문서가 Native와 fresh WASM에서 각각 통과했다. `sample16` 보호 문서는 독립 PDF와 64쪽이 일치한다. 41쪽 본문의 첫 제목 줄과 마지막 쪽 소속을 실제 원본으로 검사한다. [편람 전쪽 TSV](validation-20261211/native-handbook.tsv) · [공통 보호 결과](validation-20261211/contributor/summary.json) · [`sample16` Native 전쪽 TSV](validation-20261211/native-sample16.tsv) · [`sample16` WASM 전쪽 TSV](validation-20261211/wasm-sample16.tsv)

원본의 저장 특성으로 발생하는 IR 발산 7개 경로 건수를 기준판과 대조했다. 이전 전체 스윕 2,040건과 네 계약의 근거를 기록했다. [IR 원장 확인](ir-corpus-qualification.json)

## 저장 후 다시 열기

53쪽 인라인 제목은 화면에서 두 줄을 사용하며 HWPX에는 원본에서 읽은 제목 줄을 저장한다. 같은 문서를 두 차례 다시 저장한 뒤 원본과 대조한 최대 배치 변위는 0 px이다. 3e53eba9f0a6에서 저장한 HWPX를 편집한 뒤 HWPX와 HWP로 다시 저장해 제목 줄의 쪽 좌표, 도형 치수와 편집한 텍스트가 유지되는지 확인했다. [저장·재열기 검증 기록](validation-20261211/save-reopen.json)
