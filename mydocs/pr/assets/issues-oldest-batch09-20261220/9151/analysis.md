# #9151 희소 차트 캐시의 논리 행과 편집 주소

## 재현과 원인

원 이슈의 재현 데이터는 네 범주와 첫 계열 `[-42.5, 0, 빈칸, 4.5]`이며 `ptCount=4`, 점 번호 0·1·3으로 저장된다. 기준 devel에서는 스캔이 nonSequentialPointIndex로 거부된다. 그림에서는 4번째 범주의 4.5가 3번째 범주에 표시된다. 기존 #4603의 역순·중복 보호는 유지해야 한다.

공개 묶은세로막대형 샘플에서 같은 배열을 만들었다. 실제 HWPX에는 ZIP 차트 사본과 OLE 차트 사본이 있으므로 두 사본에 동일한 희소 값을 공급한 재현본을 보관한다. 한쪽만 수정한 초기 시험에서는 보정 후에도 representationMismatch로 거부되었으며 이 보호는 유지한다.

## 보정

정상적인 희소 인덱스는 선언된 논리 축의 빈 점으로 보존하고 잘못된 인덱스는 거부한다. CSV, 구조 편집, 일반 값 편집이 동일한 논리 주소를 공유하도록 변경했다. 값의 실제 요소가 없는 위치에 값을 추가할 때는 다음 점 앞 또는 캐시 삽입 앵커를 사용한다. 렌더링에서 해당 위치의 막대나 표식을 그리지 않고 꺾은선은 연결을 끊는다. 제목의 XML 참조와 공백도 복원한다. 정상 순차 차트는 종전 경로를 유지한다.

## 증적

- [원본 HWPX](../../../../../tests/fixtures/issue9151/sparse-column.hwpx), [한컴 2020 11.0.0.9172 Hancom PDF Print](../../../../../pdf/issue9151/sparse-column-2020.pdf).
- Native raw는 93.44%에서 95.79%로 개선됐다. [기준 review](base-native/review_001.png) · [기준 overlay](base-native/overlay_001.png) · [후보 review](native/review_001.png) · [후보 overlay](native/overlay_001.png).
- 같은 파일의 96 DPI 독립 Print raster에서 -30 격자선 한 줄이 소실된다. 360 DPI로 같은 PDF를 출력하면 동일한 선이 존재한다. 이 raster 차이와 차트 글자·테두리의 raster 차이는 98% 미달의 잔여 원인이다. 판정값이나 비교 PDF는 조정하지 않았다.
- 실제 `chart-to-csv`의 네 행이 보존되고 3번째 행의 빈칸 뒤에 4.5가 남는다. [CSV](sparse-column.csv). 한컴 2020 HWP로 저장한 사본에서도 같은 CSV가 산출됐다.
- `tests/cases/issue_9151_sparse_chart_points.rs`의 읽기·CSV·주소 수정·재저장, 구조 편집·논리 빈칸, 제목 참조 및 표식 검사 3건 통과. 중복 인덱스 거부는 기존 테스트에서 유지한다.

## 원 이슈의 MASC 내보내기 4종 재현

다운스트림 당시 공개 소스 [jeong-sik/masc](https://github.com/jeong-sik/masc/tree/95b27116b73b99e0784a213ddb9dd706150c3c96)의 `artifactHwpxFile`과 `officeChartFigure`로 작성한 합성 데이터이다. 기존 devel은 세로막대·가로막대·꺾은선·원형 네 종 모두 `nonSequentialPointIndex`로 거부했으며 후보는 빈칸과 네 번째 값을 CSV로 보존한다. 네 HWPX 및 각 한컴 2024 독립 Hancom PDF Print를 `tests/fixtures/issue9151/masc/`, `pdf/issue9151/masc/`에 보존한다. [테마·글꼴·격자선 독립 분석](masc/font-and-print-diagnosis.md).

| 실제 MASC 원본 | 기준 devel Native raw | 최종 후보 Native raw | 직접 증적 |
| --- | ---: | ---: | --- |
| 세로막대 | 61.99% | 99.25% | [전](masc/column/base-native/review-001.png) · [후](masc/column/native/review-001.png) · [overlay](masc/column/native/overlay-001.png) |
| 가로막대 | 50.18% | 99.66% | [전](masc/bar/base-native/review-001.png) · [후](masc/bar/native/review-001.png) · [overlay](masc/bar/native/overlay-001.png) |
| 꺾은선 | 34.20% | 99.91% | [전](masc/line/base-native/review-001.png) · [후](masc/line/native/review-001.png) · [overlay](masc/line/native/overlay-001.png) |
| 원형 | 72.65% | 100.00% | [전](masc/pie/base-native/review-001.png) · [후](masc/pie/native/review-001.png) · [overlay](masc/pie/native/overlay-001.png) |

[전체 Native 비교](masc/native-comparison.json). 공식 지표는 동일 Print의 96dpi raw 실루엣이며, 색상 경계 진단값으로 대체하지 않았다. 독립 MASC 내보내기 네 파일에서 데이터의 논리 주소, 실제 제목, 테마의 면·선·점 소유, 원형 분할을 확인했다. 기존 HWP/HWPX 이종 표현 일치 보호는 유지한다. 추가한 Native 프레임 회귀를 포함한 집중 검사 5건을 실제 실행했다.
