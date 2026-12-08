# 농촌진흥청 문서의 인라인 도형 줄 맞춤

농촌진흥청 고객지원담당관실이 2026년 6월 11일 공개한 「2026년 민원행정 및 제도개선 추진계획」에 공공누리 제1유형이 적용된다. 원본 HWPX에는 변경을 가하지 않았다. 두 쪽 경계 재현본은 같은 문서의 9번 구역에서 발췌했고 폭 실험을 위한 변경 사항은 재현본 설명에 기록했다. [농촌진흥청 원문](https://rda.go.kr/board/board.do?boardId=openinfoboard&dataNo=100000812838&mode=updateCnt&prgId=opp_openinfoboard)

| 입력 | SHA-256 | 독립 Print 쪽수 |
| --- | --- | ---: |
| [전체 원본 HWPX](../../../../samples/hwpx/rural-administration/rda-administration-2026.hwpx) | `3605c0146f6bf0e35a771c960d7ab6e7f392ffde52b5135a2ca971f2b60e40e5` | 63 |
| [원본 한컴 2020 Print](../../../../pdf/hwpx/rural-administration/rda-administration-2026-hwpx-2020.pdf) | `13361027e5e761bd4e7330f989d8118b1dd1dc0090f7ea0a278455422cb8c5d3` | 63 |
| [폭 경계 재현본 HWPX](../../../../tests/fixtures/rda-inline-heading-width-boundary.hwpx) | `55847c9509dc1597caed40373591c73e249a077475dec4586ffc236d542e9031` | 2 |
| [재현본 한컴 2020 Print](rda-inline-heading-width-boundary-hwpx-2020.pdf) | `40ef0259fa60801af953d56bbc805fec2b2f8a27f6bdc158c11bcc8905eae42f` | 2 |

인쇄 제품·작업·옵션·다운로드 해시는 원본, 폭 경계 재현본, 두 대조군의 공용 영수증에 기록했다. [독립 인쇄 영수증](print-receipts.json) · [원본 출처와 사용 조건](source-attribution.json)

## 실제 렌더 출력 비교

2026-12-09에 고정한 기준판은 `9b7f5f74015f1fbf2e0b17caeda7aa5747f7eeb4`이고 수정판은 `047fb313632ebd9c641c9b85dc998433bcffa17a`다. 각각 Rust 1.93.1의 Native Skia와 최적화된 WASM Canvas로 렌더링했다. 96 DPI의 2px raw 실루엣은 한컴 Print와 공식 문서 비교 스크립트에서 색상 경계 보정 전에 측정했다. 두 수정판 모두 원본 63쪽, 재현본 2쪽과 일치하며 빠진 쪽이나 raw 90% 미만 쪽은 없다. 두 기준판 원본은 62쪽이다.

| 출력 | 원본 전쪽 최저 | 재현 1쪽 | 재현 2쪽 | 기준판 재현 2쪽 |
| --- | ---: | ---: | ---: | ---: |
| Native Skia | 96.13490% | 99.83941% | 99.78975% | 87.52261% |
| Fresh WASM Canvas | 96.12252% | 99.73667% | 99.73910% | 87.41746% |

[Native 원본 TSV](native-original-silhouette.tsv) · [WASM 원본 TSV](wasm-original-silhouette.tsv) · [Native 재현본 TSV](native-compact-silhouette.tsv) · [WASM 재현본 TSV](wasm-compact-silhouette.tsv)

| 원본 물리 쪽 | 기준 Native | 수정 Native | 기준 WASM | 수정 WASM |
| --- | ---: | ---: | ---: | ---: |
| 7 | 96.13490% | 96.13490% | 96.12252% | 96.12252% |
| 14 | 13.11533% | 98.61126% | 14.42164% | 99.69691% |
| 17 | 72.24522% | 98.84860% | 72.41627% | 99.73283% |
| 21 | 92.23200% | 99.50573% | 92.15164% | 99.47496% |
| 39 | 21.23480% | 99.10913% | 23.28983% | 99.51703% |
| 42 | 20.59655% | 99.07333% | 21.10369% | 99.78359% |
| 52 | 98.07250% | 98.12045% | 98.76892% | 98.76892% |
| 53 | 57.52283% | 99.42670% | 57.87985% | 99.74313% |
| 54 | 51.87294% | 99.71552% | 52.80664% | 99.81455% |
| 55 | 1.75870% | 99.03884% | 1.76299% | 99.87234% |
| 56 | 34.02696% | 99.60943% | 34.24790% | 99.88515% |
| 63 | — | 99.95088% | — | 99.96780% |

52쪽 뒤에는 본문이 차지하는 쪽이 바뀐다. 표는 독립 인쇄본과 같은 물리 쪽 번호의 원래 점수다. 53쪽 제목과 인라인 도형이 뒤따르는 줄로 나뉘고 이어지는 본문 단락이 54쪽으로 넘어간다. 14·17·39·42쪽의 저장 제목과 본문 간격은 인쇄와 일치한다. 21쪽 사진의 가운데 정렬은 원본 칸에 보존되며 그림의 실제 세로 오프셋도 유지된다. [전쪽 전후 TSV](original-base-candidate.tsv) · [53쪽 Native 비교](native-original-p053-review.png) · [53쪽 WASM 비교](wasm-original-p053-review.png) · [54쪽 Native 비교](native-original-p054-review.png) · [54쪽 WASM 비교](wasm-original-p054-review.png)

한컴 측정에서 원본 제목의 5,020 HU 재현 폭은 같은 줄에 들어가고 5,022 HU부터 다음 줄로 넘어간다. 원본의 한양신명조 HFT 문단에서 가운뎃점은 글자 프로그램의 폭으로 그려진다. 원본 갤러리의 양쪽 여백은 문단 앞 간격을 제거한 인쇄 대조군에서도 보존된다. [제목 폭 실험](hancom-2020-width-threshold.tsv) · [한양신명조 실측](measurement-inputs/middle-dot-advances.json) · [사진 위치 실측](measurement-inputs/centered-gallery-image-transforms.json)

원본의 기준판과 수정판 모두 본문 넘침·화면 밖 요소·표 셀 누락이 각각 0건이다. 글자 겹침은 13건에서 0건으로 감소했다. 원본의 보안 검사 세 범주와 Native 편람 383쪽, 기여자 공통 네 문서의 Native와 WASM 보호 검사를 확인했다. [공통 보호 판정](contributor-gate/gate.json) · [문서별 TSV](contributor-gate/summary.tsv)

## 원본 7쪽의 차트 인쇄 차이

원본의 차트는 895×347 BMP다. HWPX에 저장된 자르기 경계는 위쪽부터 원본의 317.9101행을 포함한다. 실제 한컴 2020 PDF는 폭 895·높이 321의 JPEG를 담고, PDF clip에서 실질적으로 317.8816행을 보여 준다. 같은 원본의 한컴 2024 보조 인쇄는 높이 317의 JPEG 전부를 같은 clip 높이로 그린다. [원본 crop](original-page07-source-clip.tsv), [두 PDF의 clip과 인코딩](original-page07-print-encoding.tsv)

두 독립 인쇄의 위 317행을 디코딩하면 RGB가 바이트 단위로 같다. 원본 BMP에서 같은 위치의 317행을 크기 변경 없이 대조하면 평균 채널 절대 오차는 1.652877이고 명도 조건 232를 넘나드는 픽셀은 2,638개다. 최신 Native의 공식 2px raw 불일치 3,610개 중 문서의 글자 상자 근처는 1,156개이며 차트 내부는 2,454개다. Native 표시 raw는 96.13%다. 원본과 비교 영역은 유지했다. [디코딩 비교](original-page07-image-compression.json), [픽셀 위치별 분포](native-residual-text-regions.tsv), [차트 미대응 위치](native-original-page07-chart-differences.png)

한컴 변환 서버의 실제 `tools/list`를 조회했다. 공개 변환 도구 두 가지에는 `timeout_seconds`와 입력 전처리 옵션 두 가지가 있고, 스키마는 그 밖의 옵션을 허용하지 않는다. 한 작업에 이미지 압축·해상도·무손실 저장을 지정하는 인쇄 옵션은 제공하지 않는다. 독립 한컴 2020 PDF를 정본으로 유지했고 같은 원본의 2024 PDF는 보조 대조에 사용했다. [변환 옵션 스키마](original-page07-print-tool-options.json), [보조 인쇄 비교](native-original-page07-supplemental-print.tsv)

| 출력 | 기준 7쪽 raw | 수정 7쪽 raw | 글자 근처 미대응 | 글자 영역 밖 미대응 | 기준·수정 PNG 동일 여부 |
| --- | ---: | ---: | ---: | ---: | --- |
| Native Skia | 96.13490% | 96.13490% | 1156 | 2454 | 동일 |
| Fresh WASM Canvas | 96.12252% | 96.12252% | 983 | 2454 | 동일 |

WASM 1쪽은 96.81905%이며 미대응 1,272개 중 1,255개가 글자 상자 근처다. 나머지 17개는 상단 그림의 y95 한 행이다. 원본 BMP와 한컴 2020의 같은 JPEG는 429×46이다. 원본 위 네 줄은 모두 흰색인데 JPEG에서는 각 줄에서 37·9·10·13개의 픽셀이 임계 232보다 어둡다. 기준판과 수정판의 WASM 그림 영역은 같은 바이트이며, 96 DPI에서 PDF와 Canvas 그림의 시작 y는 각각 95.89465·96.0px이다. [1쪽 그림 측정](original-page01-wasm-image-edge.json) · [1쪽 WASM 비교](wasm-original-p001-review.png)

1·7쪽을 제외한 98% 미만 원본의 글자 영역 및 공급한 글꼴 정보는 아래 증적에 보존했다. [Native 글자 영역](native-residual-text-regions.tsv) · [WASM 글자 영역](wasm-residual-text-regions.tsv) · [원본 글꼴 프로그램](hancom-original-residual-font-programs.tsv)

7쪽과 1쪽의 인쇄 이미지 차이가 남아 현행 98% 조건에 따른 제출을 보류한다. 지난 #10019 이슈의 보정은 독립 Print의 JPEG 잔차를 개별 심사한 이력이 있다. 이 원본과 정본의 압축 대조, 픽셀 비교, 수정 전후 같은 출력 파일의 해시를 근거로 개별 판정이 필요하다. [기여 기준](../../../../CONTRIBUTING.md#페이지별-tsv와-pr-재검토-필수-조건) · [관련 과거 심사](https://github.com/edwardkim/rhwp/blob/2f85af7e184d9003dc6027d7989ddff9b79e96f9/mydocs/pr/archives/pr_10065_review.md#L15-L26)

원본에서 기존 저장 특성으로 발생하는 IR 발산 7개 경로의 건수는 기준판·수정판에서 모두 같다. 7행을 포함한 IR 원장으로 기존 전체 스윕 2,040건 및 4개 계약에 신규 증가가 없음을 확인했다. [IR 원장 확인](ir-corpus-qualification.json)

원본에는 모아찍기 옵션 4가 저장돼 있다. 독립 1-up 자동 원장의 전체 98% 요건은 별도로 적용되므로 이 문서는 그 원장에 넣지 않았다. 원본 관계 회귀에서 독립 인쇄의 63쪽과 53→54쪽 본문 소속을 검사한다.
