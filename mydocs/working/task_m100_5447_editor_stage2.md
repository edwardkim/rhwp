# 한컴 데이터 편집창의 표제와 데이터 대조

Issue: #5447

2026-12-24 · [검증 기준](task_m100_5447_editor_stage1.md) · [엔진 원장](../../samples/issue5652/MANIFEST.json) · [화면별 판독표](assets/issue5447/screens.json)

## 두 경로의 표본

Windows에서 한컴오피스 2020 한글 11.0.0.9172의 별도 자동화 인스턴스로 공개 표본의 복사본을 열었다. 한 쪽 문서의 차트 앵커를 선택하고 `FindCtrl`이 `cht`를 반환하는지 확인한 뒤 `EditData`로 ‘차트 데이터 편집’ 창을 열었다. 마지막 행의 아랫선까지 보이게 창을 540 × 270으로 넓혀 캡처했다. 복구 대화상자나 차트 열기 실패는 없었다. 원본에는 저장하지 않았다.

- **엔진 32건**은 [판정 지시표](../../samples/issue5652/PANJEONG.md)의 대조군 HWPX 7건, 구조 편집 12종의 HWP·HWPX 24건, HWPX에서 편집해 HWP로 변환한 1건이다.
- **Studio 25건**은 같은 12종을 각 형식의 원본에서 직접 편집한 24건과 HWPX → HWP 1건이다. Chrome에서 차트를 더블클릭하고 데이터 셀의 우클릭 메뉴로 구조를 변경했다. 표제와 값은 입력란의 `input` 이벤트로 지정한 뒤 ‘확인’을 눌렀다. [기존 브라우저 검사](../../rhwp-studio/e2e/chart-data-structure-issue6053.test.mjs)와 같은 UI 경로를 사용했다.
- Studio의 `exportHwp` 또는 `exportHwpx` 결과를 `loadDocument`로 다시 열고 한 번 더 저장·재열기했다. 두 번 모두 범주와 계열 이름·값을 편집 직후와 대조했다. 한컴에서는 첫 저장본 25건의 편집창을 직접 확인했다. 두 번째 저장본은 Studio와 저장 데이터로 확인했다.

## 관측 결과

행 수에서 표제 행을, 계열 수에서 범주 또는 X 열을 제외했다. 같은 화면에 해당하는 두 형식과 차트 종류를 묶었다. 전체 57회에서 바이트가 같은 PNG는 한 번만 저장했다. 선택 셀이나 창 활성 상태가 다른 화면은 따로 보관했다. 각 파일에 해당하는 PNG 이름은 원장의 `editor_observation`과 `studio`에 있다.

| 편집과 화면 | 엔진 | Studio | 데이터 행 × 계열 | 편집창에서 확인한 내용 |
| --- | ---: | ---: | --- | --- |
| [기본 대조군](assets/issue5447/standard.png) | 5 | — | 4 × 3 | 항목 4의 값 4.5, 2.8, 5 |
| [행 추가](assets/issue5447/row-added.png) · [비활성 창](assets/issue5447/row-added-unfocused.png) | 9 | 9 | 5 × 3 | 3D·가로·세로 막대와 꺾은선 두 형식, 변환본에서 A6~D6이 추가항목, 45, 44, 43 |
| [행 삭제](assets/issue5447/row-removed.png) | 2 | 2 | 3 × 3 | 항목 1, 3, 4 순서 |
| [계열 추가](assets/issue5447/series-added.png) | 2 | 2 | 4 × 4 | E1이 추가계열이며 E2~E5는 모두 6 |
| [계열 삭제](assets/issue5447/series-removed.png) · [선택 셀](assets/issue5447/series-removed-selected.png) | 4 | 4 | 4 × 2 | 묶은·누적 세로 막대 모두 계열 1, 3이 남고 C열은 2, 2, 3, 5 |
| [계열명 변경](assets/issue5447/series-renamed.png) | 2 | 2 | 4 × 3 | B1이 이름바뀐계열 |
| [범주 변경](assets/issue5447/category-renamed.png) | 2 | 2 | 4 × 3 | A2가 바뀐항목 |
| [단일 계열 대조군](assets/issue5447/single.png) | 1 | — | 1 × 1 | 항목 1, 4.3 |
| [단일 계열 점 추가](assets/issue5447/single-added.png) · [선택 셀](assets/issue5447/single-added-selected.png) | 2 | 2 | 2 × 1 | 추가항목, 43 |
| [분산형 대조군](assets/issue5447/scatter.png) | 1 | — | 3 × 2 | 마지막 X, Y1, Y2가 2.6, 0.8, 4 |
| [분산형 점 추가](assets/issue5447/scatter-added.png) | 2 | 2 | 4 × 2 | 추가한 X, Y1, Y2가 9, 27, 10 |

## 저장 데이터와 독립 관측의 연결

각 화면에서 읽은 전체 격자를 별도로 기록했다. [검증 모듈](../../tools/hancom_chart_editor_verify.py)은 문서의 OLE 내부 `OOXMLChartContents`에서 각 캐시의 `c:ptCount`와 순차적인 `c:pt/@idx`를 검사한다. HWPX의 별도 차트 XML과 OLE 내부 XML도 대조한다. 범주와 계열 또는 X와 Y를 행 단위로 재구성한 결과가 실제로 읽은 표제·데이터와 모두 일치했다. Studio 25건은 첫 저장과 재저장 모두 대응하는 엔진 표본의 차트 XML과 바이트가 같았다.

[재실행 방법](../../samples/issue5652/README.md)에서 `--editor`는 이미 관측한 화면과 기록을 검증한다. `--studio-dir`는 보관 중인 첫 저장본과 재저장본을 한 번 더 직접 확인한다. 원본 문서와 인쇄본, 과거 한컴 2022의 편집창 관측 두 건은 변경하지 않았다.
