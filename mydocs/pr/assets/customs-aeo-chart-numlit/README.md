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

## 비교 (위부터 Hancom PDF | devel | 값·표시 단위 수정 | 레이블·범례 후속 수정)

![charts](156793437-p2-charts-pdf-before-after.png)

값·표시 단위 수정 후 왼쪽 차트는 0~30 축(눈금 5)에 막대 길이 비율 2.54 : 9.21 : 26.20 : 10.81(원본 값 비율과 같음)을, 오른쪽 차트는 0~5 축에 누적 막대를 그린다.

## 후속 수정: 점별 데이터 레이블과 `c:legend` 부재

- **점별 레이블**: chart2.xml의 각 계열은 값이 있는 점에만 `c:dLbl`(idx)을 두고 `numFmt formatCode="0.0_);[빨강](0.0)" sourceLinked="0"`, `showSerName=1`, `separator " "`를 지정한다(계열 `c:dLbls`는 showSerName=0, numFmt 없음). 한컴은 "수입 1.5"/"수출 2.2"/"수출입 5.0"을 조각 가운데(dLblPos=ctr)에 그린다. 수정 전 rhwp는 점별 `showVal`을 계열 전체로 올리고 numFmt·showSerName·separator를 버려 "1.53"을 조각 가운데에서 왼쪽 정렬로 그렸다.
  - `DataLabelPoint`(idx/delete/showVal/showSerName/numFmt/separator)와 계열 수준 `data_label_format_code`·`data_label_show_series_name`·`data_label_separator`를 파싱한다.
  - `format_number_code`: 구역(양수;음수;0), `0 # ?` 자리표시자, 소수점, 천 단위 쉼표, `%`, 리터럴, 색·`_x`·`*x`를 다룬다. 날짜·지수·분수·텍스트 서식과 `General`은 `None`으로 종전 표기를 쓴다.
  - 가로 누적 막대의 ctr/inEnd 레이블을 middle/end로 맞춘다.
- **범례**: 두 차트 XML에는 `c:legend`가 없고 한컴 PDF에도 범례가 없다. 파서만 세우는 `OoxmlChart::legend_absent`로 범례를 끈다. 모델을 직접 만드는 경로는 기본값 `false`라 종전과 같다.
- 영향 범위: 저장소의 차트 XML(HWPX 176개, HWP 내장 OOXMLChartContents 117개) 중 `c:legend`가 없는 것은 이 두 차트뿐이고, dLbls numFmt·showSerName=1·separator를 쓰는 차트도 이 문서뿐이다. 고유 차트 XML 109개를 수정 전후 크레이트로 렌더하면 이 두 차트만 달라진다.

## 남은 차이 (이번 변경 범위 밖)

- 오른쪽 축 눈금: 한컴은 0.5 간격, rhwp는 1 간격이다. 비백분율 명시 범위 축의 한컴 표본이 이 한 건뿐이라 규칙을 정하지 않았다.
- 범주 라벨 솎기: 한컴은 일부 범주 라벨만 그린다(왼쪽 「대기업(86)」·「중소(136)」, 오른쪽 세로쓰기 「동시취득」). rhwp는 모든 범주 라벨을 그린다.

## 정답지

`pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2022.pdf`는 배포처가 보도자료와 함께 올린 9쪽짜리 한컴 출력이다(Creator `Hwp 2022 12.0.0.4637`, Producer `Hancom PDF 1.3.0.550`). 작업자가 직접 인쇄한 독립 정답지가 아니다.

## 테스트

- `crates/rhwp-ooxml-chart`
  - `parser::tests::test_parse_formatted_numlit_values`
  - `test_parse_display_unit`
  - `test_parse_cached_number_grouping_only`
  - `renderer::tests::test_display_unit_scales_axis_and_labels`
  - `test_parse_legend_element_presence`, `test_parse_point_data_label_overrides_series`
  - `renderer::tests::test_point_data_label_format_series_name_and_absent_legend`, `test_format_number_code_sections`
- `tests/cases/customs_aeo_chart_numlit_display_units.rs`: 실제 문서 2쪽의 막대 길이 비율, 축 라벨, 누적 레이블("수입 1.5" 등), 범례 없음을 확인한다.

네이티브 Skia/WASM 실루엣 비교는 수행하지 않았고, SVG 경로만 확인했다.
