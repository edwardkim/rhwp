# 농림축산식품부 지역주도 문제해결 후보 과제제안요구서

농림축산식품부 과학기술정책과(게시자 임재영)가 2026년 11월 2일 공개한 2027년 농업농촌 현장애로 단기해결 기술개발사업 공모의 첨부 자료다. 공공누리 제1유형(출처표시)에 따라 원본 HWPX를 수록했다. [농림축산식품부 공고](https://www.mafra.go.kr/bbs/home/791/582118/artclView.do), [원본 HWPX 내려받기](https://www.mafra.go.kr/bbs/home/791/611174/download.do), [공공누리 제1유형](https://www.kogl.or.kr/info/licenseType1.do)

- [원본 HWPX](../../../../../samples/hwpx/agri-research/mafra-local-agri-rd-rfp-2027.hwpx)는 한컴 2020 `11.0.0.8778`에서 저장한 문서로, 표 15개 중 13개에 병합 셀이 있다.
- [한컴 기준 PDF](../../../../../pdf/hwpx/agri-research/mafra-local-agri-rd-rfp-2027-hwpx-2020.pdf)는 원본 HWPX를 한컴 2020 `11.0.0.9172`에서 Hancom PDF 1-up으로 인쇄한 29쪽 문서다. [Print 영수증](print-receipt.json)
- 기준 PDF의 6쪽과 27쪽 끝에는 각 표의 안내문 네 줄이 있다. HWPX는 안내문 뒤의 줄을 세로 원점 0에서 시작하도록 저장한다. 7쪽에는 빈 줄 뒤에 글이 이어지고, 28쪽은 새 문단으로 바로 시작한다.
- 수정 전 Native는 6쪽이 빈 줄까지 가져가 다음 과제 표가 7쪽에 먼저 나타났다. 27쪽에서는 반대로 안내문 넷째 줄이 28쪽으로 넘어갔다. Native 전체 29쪽에서 가장 낮은 raw 실루엣 일치율은 29쪽의 45.28%였다.
- 수정 후에는 6쪽과 27쪽의 오른쪽 셀이 안내문 네 줄을 포함한다. 7쪽의 빈 줄 높이와 28쪽 첫 문단이 원래 쪽에 있으며 다음 과제 표는 8쪽에서 시작한다. 회귀 검사는 이 내용의 소속과 분할 행의 연속성을 확인한다.
- 최소 글꼴 격리에서 수정 전후 7쪽의 같은 셀 글줄 상자 세 쌍이 교차했다. 원장에는 이 기존 3건을 기록했다. 본문 하단 넘침, 용지 이탈, 셀 줄 넘침은 수정 전후 모두 0건이다.
- HWPX 왕복에서 본문 문단 23개와 표 셀 문단 883개의 `hp:p id`가 다시 부여된다. 원본과 저장본 XML을 문단 순서로 비교한 결과, 파서가 `raw_header_extra`에 저장하는 리틀엔디언 ID에서 각각 46바이트와 2,431바이트가 달랐다. 두 IR 원장 행은 이 기존 재부여만 기록한다.

## 원본 대조

한컴 Print PDF와 Native Skia 및 새 최적화 WASM을 각각 96 DPI에서 대조했다. 두 경로 모두 29쪽이고 raw 2px 실루엣 최저치는 Native 97.77%, WASM 97.37%다. [Native 전쪽 TSV](native.tsv), [WASM 전쪽 TSV](wasm.tsv), [사용한 코드와 산출물 SHA-256](visual-source-evidence.json)

일반 PNG 검사가 두 경로에서 통과했다. TSV는 같은 PNG의 2px raw 재채점이다. [Native 실행 manifest](native-capture-manifest.json) · [Native TSV manifest](native-silhouette-manifest.json) · [WASM 실행 manifest](wasm-capture-manifest.json) · [WASM TSV manifest](wasm-silhouette-manifest.json)

| 쪽 | Native | WASM |
| --- | --- | --- |
| 6 | 99.98% | 99.72% |
| 7 | 99.96% | 99.32% |
| 8 | 99.73% | 99.46% |
| 9 | 97.77% | 97.37% |
| 10 | 99.99% | 99.67% |
| 11 | 99.98% | 99.40% |
| 12 | 99.96% | 99.65% |
| 27 | 99.30% | 98.95% |
| 28 | 99.99% | 99.33% |
| 29 | 99.99% | 99.70% |

- 7쪽 [Native 판독](native-review-007.png), [Native overlay](native-overlay-007.png), [WASM 판독](wasm-review-007.png), [WASM overlay](wasm-overlay-007.png)
- 11쪽 [Native 판독](native-review-011.png), [Native overlay](native-overlay-011.png), [WASM 판독](wasm-review-011.png), [WASM overlay](wasm-overlay-011.png)
- 28쪽 [Native 판독](native-review-028.png), [Native overlay](native-overlay-028.png), [WASM 판독](wasm-review-028.png), [WASM overlay](wasm-overlay-028.png)

[편람과 기여자 공통 보호 문서, 9쪽 글꼴 대조](protection/README.md)
