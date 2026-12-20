# 관세청 AEO 보도자료 차트: 서식 문자열 numLit 값과 값축 표시 단위

## 증상

관세청 보도자료(korea.kr, 2026-12-11 게시, newsId 156793437) 2쪽에는 OOXML 차트가 두 개 있다. rhwp에서는 두 차트 모두 막대가 그려지지 않았다.

- 왼쪽: 「기업 규모별 혜택(억 원)」 묶은 가로 막대
- 오른쪽: 「중소기업 부문별 혜택(억 원)」 누적 가로 막대

오른쪽 차트의 값축 라벨은 `0 100000000 200000000 …`처럼 원 단위 그대로 겹쳐 그려졌다.

## 원인

1. 한컴은 `c:numLit`의 `c:v`에 서식이 입혀진 문자열을 저장한다.
   `<c:v xml:space="preserve"> 254,267,546</c:v>`, `153,176,344 `처럼 앞뒤 공백과 천 단위 쉼표가 들어 있다.
   `parser.rs`의 `text.parse::<f64>()`가 실패하면 0으로 대체했기 때문에 모든 값이 0이 되었다.
2. 값축의 `c:dispUnits/c:builtInUnit val="hundredMillions"`를 읽지 않았다.
   한컴은 눈금 라벨과 데이터 레이블을 모두 1억으로 나눈 값으로 그린다.
   - 왼쪽 축: 0~30
   - 오른쪽 축: `c:max=500000000` → 0~5

## 수정

- `parser::parse_cached_number`: 앞뒤 공백을 걷어낸다. 천 단위 묶음(첫 묶음 1~3자리, 이후 정확히 3자리)일 때만 쉼표를 지운다. `1,5`처럼 소수 쉼표로 읽힐 수 있는 문자열은 숫자로 보지 않으며, 종전처럼 0으로 둔다.
- `OoxmlAxis::display_unit`: `builtInUnit`(ST_BuiltInUnit 9종)과 `custUnit`을 파싱한다.
- `renderer::chart_in_display_units`: 값축이 하나뿐인 차트에서 계열 값과 축 min/max를 단위로 나눈 사본을 그린다. 이중 축 차트와 분산형은 계열↔축 대응이 둘 이상이므로 종전대로 그린다.

## 축 간격 보정 전의 SVG 비교

위에서부터 배포처 PDF, 최초 분석 시점의 devel, 값·표시 단위 수정본, 레이블·범례 수정본이다.
마지막 줄도 아래의 눈금과 범주 처리를 적용하기 전이다.

![charts](156793437-p2-charts-pdf-before-after.png)

값·표시 단위 수정 후 왼쪽 차트는 0~30 축(눈금 5)에 막대 길이 비율 2.54 : 9.21 : 26.20 : 10.81(원본 값 비율과 같음)을, 오른쪽 차트는 0~5 축에 누적 막대를 그린다.

## 점별 데이터 레이블과 `c:legend` 부재

- **점별 레이블**: chart2.xml의 각 계열은 값이 있는 점에만 `c:dLbl`(idx)을 두고 `numFmt formatCode="0.0_);[빨강](0.0)" sourceLinked="0"`, `showSerName=1`, `separator " "`를 지정한다(계열 `c:dLbls`는 showSerName=0, numFmt 없음). 한컴은 "수입 1.5"/"수출 2.2"/"수출입 5.0"을 조각 가운데(dLblPos=ctr)에 그린다. 수정 전 rhwp는 점별 `showVal`을 계열 전체로 올리고 numFmt·showSerName·separator를 버려 "1.53"을 조각 가운데에서 왼쪽 정렬로 그렸다.
  - `DataLabelPoint`(idx/delete/showVal/showSerName/numFmt/separator)와 계열 수준 `data_label_format_code`·`data_label_show_series_name`·`data_label_separator`를 파싱한다.
  - `format_number_code`: 구역(양수;음수;0), `0 # ?` 자리표시자, 소수점, 천 단위 쉼표, `%`, 리터럴, 색·`_x`·`*x`를 다룬다. 날짜·지수·분수·텍스트 서식과 `General`은 `None`으로 종전 표기를 쓴다.
  - 가로 누적 막대의 ctr/inEnd 레이블을 middle/end로 맞춘다.
- **범례**: 두 차트 XML에는 `c:legend`가 없고 한컴 PDF에도 범례가 없다. 파서만 세우는 `OoxmlChart::legend_absent`로 범례를 끈다. 모델을 직접 만드는 경로는 기본값 `false`라 종전과 같다.
- 레이블·범례 수정 단계에서 확인한 저장소의 차트 XML(HWPX 176개, HWP 내장 OOXMLChartContents 117개) 중 `c:legend`가 없는 것은 이 두 차트뿐이고, dLbls numFmt·showSerName=1·separator를 쓰는 차트도 이 문서뿐이다. 고유 차트 XML 109개를 수정 전후 크레이트로 렌더하면 이 두 차트만 달라진다.

## 가로 막대의 눈금과 범주 배치

- 왼쪽은 `c:majorUnit=500000000`을 저장했다. `chart_in_display_units`가 계열과 축 범위에 적용하는 1억 단위 변환을 주 눈금에도 적용하면 간격은 5다.
- 오른쪽은 `c:max=500000000`만 저장했고 주 눈금은 자동이다. 기존 코드는 지정된 범위를 다섯 칸으로 나눴다. `ChartScales::new`에서 범위를 유지한 채 [기존 가로 값축의 글자 폭 기준](https://github.com/edwardkim/rhwp/commit/7a259a44aad)에 맞는 1·2·5 단위를 고른다. 숫자 폭 측정과 `render_value_grid`의 마지막 눈금 인덱스도 통일했다. 이 문서에서는 0에서 5까지 간격이 0.5다. 백분율·3D·복합·이중 축은 이번 단위 선택 대상에서 제외한다.
- 왼쪽에는 10pt 가로 글줄, 오른쪽의 `c:catAx/c:txPr`에는 8pt 동아시아 세로쓰기(`vert="eaVert"`)가 지정되어 있다. `CategoryLabelLayout`이 글자 크기와 방향으로 왼쪽 여백을 예약하고, 최종 플롯 높이에서 범주 한 칸에 들어갈 글줄 수를 확인한다. 한 칸보다 긴 라벨은 글줄이 겹치지 않는 간격으로 표시한다. `render_category_labels_at`은 그 간격·방향·크기를 사용하되 모든 막대와 경계 눈금을 유지한다.
- 한컴 2020 Print 2쪽에는 왼쪽 「대기업(86)」·「중소(136)」, 오른쪽 세로쓰기 「동시취득」이 남는다. 같은 차트의 높이를 늘린 합성 대조군에서는 모든 범주를 표시한다.

## 기준 출력과 참고 자료

- 원본 HWPX의 독립 기준은 `pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2020.pdf`다. 한컴 2020 MCP 작업 `af839854-24c4-4603-9bb4-b444c4eea66c`에서 Hancom PDF로 한 면에 한 쪽씩 인쇄했다. `pdf_print_method=0`, `pdf_output_mode=hancom2020_pdf_driver_one_up`, Creator `Hwp 2020 11.0.0.9172`, Producer `Hancom PDF 1.3.0.550`, 9쪽, SHA-256 `ab2583a84c1b63afb19d0026c2e1b0c1c364fa5278543531ec55c1cceeaf65ed`.
- 배포처의 `pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2022.pdf`는 최초 분석용 참고 출력이다. Creator는 `Hwp 2022 12.0.0.4637`이며 위 2쪽의 축 눈금과 범주 구성이 독립 기준과 같다.

## 테스트

- `tests/cases/customs_aeo_chart_numlit_display_units.rs`에서 원본 2쪽의 막대 길이 비율, 값축 눈금 순서, 표시 범주·세로쓰기, 누적 레이블과 범례 부재를 검사한다. 숫자 서식, 단위, 레이블 우선순위, 축 크기와 잘못된 단위의 대조군 등 13개 검사를 같은 파일로 옮겨 공개 API를 검증한다.

## 7쪽 표의 마지막 행

쪽 전체를 비교하면서 마지막 행의 아래 괘선이 본문 밖으로 나가는 현상도 찾았다. 표 높이는 68,729 HU이고 행의 선언 높이를 더하면 69,100 HU다. 인쇄본에서 첫 아홉 행은 저장 높이와 일치한다. 마지막 행은 약 94.6px로, 371 HU를 뺀 7,105 HU와 일치한다.

문단 위끝 기준으로 본문을 따르는 단순한 어울림 표에 기존 행 높이 검사를 적용한다. 마지막 행의 글줄과 안 여백이 들어가는 경우에만 남는 높이를 회수한다. 캡션·병합·겹침이 있는 표와 편집이나 되감기로 무효화된 좌표를 제외한다. 본문 넘침 원장은 변경하지 않는다.

`tests/cases/customs_aeo_stored_square_tail.rs`에서 각 행의 원점, 30개 칸의 글자와 줄 보존, 본문 포함을 검사한다. 마지막 행이 1 HU 부족한 경우와 편집·되감기·열 너비 부족 대조군도 둔다.

## 독립 인쇄본 전 쪽 대조

정책브리핑 원본을 Windows 한컴 2020 11.0.0.9172와 Hancom PDF 1.3.0.550으로 한 면에 한 쪽씩 인쇄했다. 발행처 PDF로 확인한 초기 SVG 결과와 별도로, 이 인쇄본과 Native Skia 및 새 WASM Canvas2D 출력을 96 DPI에서 대조했다. 아래 수치는 색상 경계 보정 전 2px 실루엣 일치율이다.

### 156793437

[HWPX](../../../../samples/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart.hwpx) · [한컴 Print PDF](../../../../pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2020.pdf) · [인쇄 영수증](print-receipts/6908bc3e1966f86f44e25f2fca39a19be11bfcf3f1d5a600ac9d61230de1a4e0.json)

| 버전 | 출력 | 쪽수 | 최저 일치율 | 98% 미만 | 전 쪽 측정 |
| --- | --- | --- | --- | --- | --- |
| devel | native | 9쪽 | 93.64% (p2) | 2, 7 | [TSV](base/native/437_silhouette.tsv) |
| devel | wasm | 9쪽 | 93.34% (p2) | 2, 7 | [TSV](base/wasm/437_silhouette.tsv) |
| 수정 후 | native | 9쪽 | 98.61% (p2) | 없음 | [TSV](head/native/437_silhouette.tsv) |
| 수정 후 | wasm | 9쪽 | 98.55% (p2) | 없음 | [TSV](head/wasm/437_silhouette.tsv) |

2쪽 [native review](437-p002-native-review.png) · [native overlay](437-p002-native-overlay.png) · [wasm review](437-p002-wasm-review.png) · [wasm overlay](437-p002-wasm-overlay.png)

7쪽 [native review](437-p007-native-review.png) · [native overlay](437-p007-native-overlay.png) · [wasm review](437-p007-wasm-review.png) · [wasm overlay](437-p007-wasm-overlay.png)
