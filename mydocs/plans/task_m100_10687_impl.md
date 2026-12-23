# 기존 차트의 종류 변환 구현 계획

Issue: #10687

2026-12-23 · [수행 계획](task_m100_10687.md) · [#10687](https://github.com/edwardkim/rhwp/issues/10687) · [상위 결정](https://github.com/edwardkim/rhwp/issues/3683#issuecomment-5150341813)

작업 브랜치는 `task/10687-chart-type-conversion`, 조사 기준은 `upstream/devel`의 `44ca27a941c2c864b3744ca65fbc48c113aa1ced`이다. 이 문서에서 실측한 범위는 저장소 표본의 구조와 기존 검증 자료다. 한컴에서 종류를 직접 바꾼 결과는 첫 단계에서 확보한다.

## 1. 같은 데이터를 다른 종류로 표시한 표본

[samples/chart](../../samples/chart/README.md)의 HWPX 28개에서 `plotArea`를 확인했다. `barChart` 7개, `lineChart` 5개, `scatterChart` 5개, `bar3DChart` 4개, `stockChart`·`ofPieChart`·`pieChart` 각 2개, `pie3DChart` 1개다. 이 중 다음 세 종류의 HWP와 HWPX를 함께 읽었다.

| 표본 파일명에서 확장자를 뺀 이름 | 도표 요소 | 막대 방향 | 묶음 방식 | 범주축·값축 위치 |
| --- | --- | --- | --- | --- |
| `묶은세로막대형` | `barChart` | `col` | `clustered` | 아래·왼쪽 |
| `묶은가로막대형` | `barChart` | `bar` | `clustered` | 왼쪽·아래 |
| `꺽은선형` | `lineChart` | 해당 없음 | `standard` | 아래·왼쪽 |

HWP의 `BinData/BIN0001.OLE`와 HWPX의 `BinData/ole1.ole`에서 `OOXMLChartContents`를 읽고 HWPX의 `Chart/chart1.xml`도 확인했다. 이 경로는 조사한 표본에 해당한다. 9개 XML의 계열별 `pt` 인덱스와 값이 일치했다. 계열 3개에 항목이 4개씩이고 첫 계열의 값은 4.3, 2.5, 3.5, 4.5다. 중첩 OLE 6개의 루트 CLSID는 모두 `4C3DA137-DC90-47B9-9BED-59DAE352A280`이다.

각 표본은 독립 생성본이다. 한컴이 변환 시 새 축 ID를 만드는지, 기존 서식을 어떻게 옮기는지는 이 표에서 추론하지 않는다. 특정 파일명·축 ID·CLSID를 구현 상수로 쓰지 않는다.

## 2. 첫 단계에서 독립 기준 확보

- 세로 막대 ↔ 가로 막대, 세로 막대 ↔ 꺾은선, 가로 막대 ↔ 꺾은선의 6방향을 HWP와 HWPX에서 각각 시험한다. 한컴이 직접 같은 원본을 바꾼 12개 결과와 종류를 그대로 두고 저장한 대조군을 구분한다.
- 원본의 저장 제품과 한컴의 실제 빌드를 기록한다. 한컴 편집기의 차트 종류·행·열·값·계열명·범주를 확인하고 저장 후 다시 연다. [인쇄 절차](../manual/mcp_hwp2024Convert_usage.md)에 따라 인쇄 PDF와 편집기 관측을 따로 기록한다. 변환 서비스가 제공한 인쇄본만으로 편집기 동작을 판정하지 않는다.
- 구현 전에 해당 OOXML 사양의 판과 절, HWP OLE·HWPX 참조 규칙을 원본 XML 및 한컴 변환본과 대조한다. 도표와 계열의 자식 순서, `barDir`·`grouping`·`gapWidth`·`overlap`·`marker`·`smooth`, `axId`·`crossAx`·`axPos`를 비교한다. 참조 ID가 달라도 대상 축의 역할을 기준으로 대응시킨다.
- [차트 OLE 계약](../tech/chart_ole_v1_boundary.md)에 따라 한컴 재열기·재저장·인쇄가 어느 표현을 사용하는지 확인한다. `Contents`와 `OlePres000`의 변경 여부, 미리보기 전용 뷰어에서 이전 종류가 보일 위험을 남긴다. 호환성에 필요한 표현을 안전하게 동기화할 근거가 없는 조합은 쓰기를 보류한다.
- 종류별 지원표에 변환 방향, 필수 속성, 보존·변환되는 속성, 거부 사유와 근거를 남긴다. 누적·백분율·3차원·원형·주식형·분산형·복합 차트는 각각 축과 값의 의미를 확인한다. 원형 변환으로 여러 계열을 버리거나 분산형의 X값을 순번으로 바꾸는 요청은 자동 축약하지 않는다.

## 3. 저장 경로와 편집 동작

1. [차트 주소 해석](../../src/document_core/queries/chart_extract.rs)의 `ChartRef`로 선택 대상을 찾는다. [데이터 스캐너](../../crates/rhwp-ooxml-chart/src/data.rs)의 `PlotKind::Bar`는 두 막대 방향을 함께 나타낸다. B3에서는 실제 도표 요소, 방향, 묶음 방식, 계열 소속, 참조 축을 추가로 읽어 변환 가능 여부를 한 곳에서 판정한다. [렌더링 파서](../../crates/rhwp-ooxml-chart/src/parser.rs)의 최종 방향 해석과 대조한다.
2. [코어 편집 명령](../../src/document_core/commands/object_ops/chart.rs)에서 종류 변경 의도를 명시적으로 받는다. B1·B2의 기존 호출과 CSV는 현재 의미를 유지한다. 데이터가 그대로여도 종류가 바뀌면 변경으로 세고, 같은 종류를 다시 선택하면 원본을 그대로 둔다. `dryRun`과 실제 기록은 동일한 검증을 거친다.
3. [XML 수정](../../crates/rhwp-ooxml-chart/src/patch.rs)은 표현마다 자체 원본의 위치를 사용한다. 필요 속성과 요소만 사양의 순서에 맞게 바꾸고 서식·수식 참조·결측점·계열 정체성을 지킨다. 원본의 두 표현이 의미상 다르거나 보존할 수 없는 확장이 있으면 이유를 돌려준다.
4. [OLE 재포장](../../src/serializer/ole_container.rs)과 양쪽 XML 재파싱을 임시 버퍼에서 마친다. `same_chart_data` 검사에 더해 목표 종류, 축의 연결, 계열 순서, 범주와 값을 확인한다. HWP는 중첩 표현, HWPX는 보유한 차트 파트와 중첩 표현을 일관되게 반영한다. 필요한 표현이 없거나 기록이 하나라도 실패하면 아무것도 바꾸지 않는다.
5. 공유 BinData의 [#9895 회귀](../../tests/cases/issue_9895_hwp_chart_shared_slot.rs)를 기준으로 복사한 차트만 분리한다. HWPX에서도 공유된 파트와 OLE 참조를 확인한다. 성공할 때만 저장 슬롯, 캐시 세대와 페이지 트리를 갱신한다. [화면 배치](../../src/renderer/layout/shape_layout.rs)의 HWPX XML 우선 경로와 OLE 경로가 모두 새 도표를 그리는지 확인한다.
6. [WASM API](../../src/wasm_api.rs)와 [Studio 브리지](../../rhwp-studio/src/core/wasm-bridge.ts), 편집 입력 타입과 [차트 편집창](../../rhwp-studio/src/ui/chart-data-dialog.ts)을 연결한다. `hasAnyEdit`가 종류만 바꾼 요청을 버리지 않게 한다. 적용 직전에 선택 주소와 원본 상태를 재확인한다. 값과 종류를 함께 바꿔도 한 번에 실행 취소할 수 있어야 한다. 취소·거부·무변경에는 이력과 문서 변경 알림이 남지 않아야 한다.

## 4. 검증과 제출 판단

| 검사 | 통과 조건 |
| --- | --- |
| 방향 변경만 적용 | 값 12개와 범주를 보존하고 실제 도표 방향과 축이 한컴 결과와 일치한다. 편집 직후, 실행 취소·다시 실행 및 재열기 후에 확인한다. |
| 종류 변경과 값 편집 | 표식, 서식, 계열 소속과 변경한 값이 두 표현에서 일치한다. 저장본을 한컴에서 다시 편집할 수 있다. |
| 오류·공유 참조 | 표현 불일치, 잘못된 축, 복사본, 취소, 무변경을 각각 확인한다. 실패 시 원본과 이력이 보존되고 성공해도 다른 차트는 바뀌지 않는다. |
| 반복 저장 | HWP와 HWPX 각각 두 차례 저장·재열기 및 양방향 교차 저장을 확인한다. 이전 v0.9.3 저장본, 숫자·행열 편집, 빈 값과 복사한 차트도 대조한다. |
| 독립 출력 | 원본과 한컴에서 직접 바꾼 문서, rhwp 변환본의 한컴 재인쇄를 구분한다. Native·최적화한 새 브라우저 WASM 전쪽 TSV와 확대 그림으로 축·범례·점·레이블의 누락과 겹침을 확인한다. |

[시각 근거 등록 절차](../manual/pr_review/visual_fixture_evidence.md)에 따라 실제 측정 후 공개 API·저장·렌더링 회귀를 등록한다. `tests/issue_4100_chart_data_edit.rs`, `tests/cases/set_chart_data_contract.rs`, 희소 값·계열 정체성·공유 슬롯 검사와 Studio의 실제 편집창을 함께 검증한다. 신규 렌더링 회귀는 두 출력 전쪽이 90% 이상일 때 등록한다. 제출 시 조판·렌더링은 쪽별 98% 이상과 확대 판독을 적용한다. 누락과 기존 정본 하락은 보류한다.

최종 소스에서 [변경 범위별 검사](../manual/pr_review/local_validation.md)에 따라 Rust 전체 회귀·Native Skia·workspace·lint, Studio 타입·테스트·빌드·브라우저 편집, 편람과 정본 보호 전쪽 대조를 수행한다. 입력·저장본 해시와 실제 한컴 제품, 근거 PDF, 쪽별 수치, 미지원 조합을 보고한다. 검증 전에는 지원 범위나 #3683·#5447의 종료를 확정하지 않는다.
