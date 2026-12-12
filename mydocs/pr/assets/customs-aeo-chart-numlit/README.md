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

## 비교 (위부터 Hancom PDF | 수정 전 | 수정 후)

![charts](156793437-p2-charts-pdf-before-after.png)

수정 후 왼쪽 차트는 0~30 축(눈금 5)을 그리며, 막대 길이 비율 2.54 : 9.21 : 26.20 : 10.81이 원본 값 비율과 같다. 오른쪽 차트는 0~5 축 위에 누적 막대를 그리고, 데이터 레이블 1.53 / 2.24 / 5.02를 표시한다.

## 남은 차이 (이번 변경 범위 밖, 수정 전부터 있던 동작)

- 데이터 레이블 서식: 한컴은 `c:dLbls/c:numFmt formatCode="0.0_)…"`과 `showSerName=1`로 `수입 1.5`를 그린다. rhwp는 계열 서식(General)으로 `1.53`을 그린다.
- 오른쪽 축 눈금: 한컴은 0.5 간격, rhwp는 1 간격이다.
- 범례와 플롯 높이: 두 차트 XML에는 `c:legend` 요소가 없고, 한컴은 범례 없이 플롯을 넓게 그린다. rhwp는 계열 이름이 있으면 하단 범례를 그리고 그만큼 공간을 예약한다(`legend_visible`). 그래서 막대가 얇고 범주 라벨이 겹친다. 이 차이는 후속 과제로 남긴다.

## 정답지

`pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2022.pdf`는 배포처가 보도자료와 함께 올린 9쪽짜리 한컴 출력이다(Creator `Hwp 2022 12.0.0.4637`, Producer `Hancom PDF 1.3.0.550`). 작업자가 직접 인쇄한 독립 정답지가 아니다.

## 테스트

- `crates/rhwp-ooxml-chart`
  - `parser::tests::test_parse_formatted_numlit_values`
  - `test_parse_display_unit`
  - `test_parse_cached_number_grouping_only`
  - `renderer::tests::test_display_unit_scales_axis_and_labels`
- `tests/cases/customs_aeo_chart_numlit_display_units.rs`: 실제 문서 2쪽의 막대 길이 비율, 축 라벨, 누적 레이블을 확인한다.

네이티브 Skia/WASM 실루엣 비교는 수행하지 않았고, SVG 경로만 확인했다.
