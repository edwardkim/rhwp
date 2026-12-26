# #10871 표 위치와 편집본 저장·재열기 검증

[원 PR #10871](https://github.com/edwardkim/rhwp/pull/10871) `318e3eaaa319847ece4974965b6426cf9502c148`과 통합 후보 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`을 비교했다. 원 PR 재측정치와 같은 쪽을 대조한 44건에서 하락이 없었다. 편집 직후와 재열기 42건을 각각 같은 편집본의 인쇄 PDF와 대조했고 모두 98.00% 이상이었다.

## 원본 열기와 입력 후 삭제

- [신청서](../../../../../samples/issue9817/18287769_food_truck_form.hwp) 2쪽은 [한컴 2020 인쇄본](../../../../../pdf/issue9817/18287769_food_truck_form-2020.pdf), [보도자료](../../../../../samples/hwpx/hancom-hwp/hwpx-01.hwp) 9쪽은 [한컴 2024 인쇄본](../../../../../pdf/integration_10838_10875_20261226/hwpx-01-2024.pdf)을 기준으로 삼았다.
- 두 코드 모두 Native Skia와 WASM Canvas2D에서 인쇄 프로필, 96dpi, 2022 호환 조판으로 측정했다. 표의 값은 각 조건의 전쪽 중 가장 낮은 raw 실루엣 일치율(2px 이웃, %)이다. 원 PR은 같은 자료로 다시 측정한 값이다.

| 동작 | 쪽수 | 원 PR Native | 원 PR WASM | 후보 Native | 후보 WASM |
| --- | ---: | ---: | ---: | ---: | ---: |
| 신청서 열기 | 2 | 98.86 | 98.84 | 100.00 | 99.99 |
| 신청서 입력 후 삭제 | 2 | 98.86 | 98.84 | 100.00 | 99.99 |
| 보도자료 열기 | 9 | 99.20 | 99.23 | 99.20 | 99.23 |
| 보도자료 입력 후 삭제 | 9 | 99.20 | 99.23 | 99.20 | 99.23 |

[원본 대조 44건](original-comparison.tsv) · [원본 TSV 40개 및 파일 해시](sources.tsv) · [인쇄 대조본 기록](../print-references.tsv)

## 편집 직후와 재열기

편집 여섯 경우의 저장본 총 21쪽을 한컴 2020으로 인쇄했다. 입력 후 삭제도 위의 원본 PDF 대조와 별도로 저장한 HWP의 인쇄본에 맞춰 측정했다.

| 동작 | 저장본과 인쇄본 | 쪽수 | 직후 Native | 직후 WASM | 재열기 Native | 재열기 WASM |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 한 글자 입력 | [HWP](../../../../../samples/integration_10838_10875_20261226/form-type.hwp) · [PDF](../../../../../pdf/integration_10838_10875_20261226/form-type-2020.pdf) | 2 | 99.61 | 99.64 | 99.61 | 99.64 |
| 긴 문장 입력 | [HWP](../../../../../samples/integration_10838_10875_20261226/form-long.hwp) · [PDF](../../../../../pdf/integration_10838_10875_20261226/form-long-2020.pdf) | 3 | 99.56 | 99.62 | 99.56 | 99.62 |
| 문단 분할 | [HWP](../../../../../samples/integration_10838_10875_20261226/form-split.hwp) · [PDF](../../../../../pdf/integration_10838_10875_20261226/form-split-2020.pdf) | 2 | 100.00 | 99.99 | 100.00 | 99.99 |
| 표 앞 빈 문단 추가 | [HWP](../../../../../samples/integration_10838_10875_20261226/form-before.hwp) · [PDF](../../../../../pdf/integration_10838_10875_20261226/form-before-2020.pdf) | 3 | 100.00 | 99.99 | 100.00 | 99.99 |
| 신청서 입력 후 삭제 | [HWP](../../../../../samples/integration_10838_10875_20261226/form-undo.hwp) · [PDF](../../../../../pdf/integration_10838_10875_20261226/form-undo-2020.pdf) | 2 | 100.00 | 99.99 | 100.00 | 99.99 |
| 보도자료 입력 후 삭제 | [HWP](../../../../../samples/integration_10838_10875_20261226/press-undo.hwp) · [PDF](../../../../../pdf/integration_10838_10875_20261226/press-undo-2020.pdf) | 9 | 99.20 | 99.23 | 99.20 | 99.23 |

[쪽별 점수와 RGB 차이](edit-comparison.tsv) · [표 위치와 높이](positions.tsv) · [표 배치 회귀 검사](../../../../../tests/cases/table_frame_after_edit.rs)

편집 직후와 저장 후 재열기 사이에 RGB 값이 달라진 쪽은 다음과 같다.

- 보도자료 입력 후 삭제 Native 1쪽, 13,318픽셀. raw 100.00% → 100.00%.
- 보도자료 입력 후 삭제 WASM 1쪽, 8,255픽셀. raw 100.00% → 100.00%.

표 앞에 빈 문단을 추가하면 1쪽 두 번째 표 상단은 원 PR 239.280px, 후보 232.613px였다. 후보는 한컴 PDF의 가로선 두 개가 위치한 231.587~233.025px 범위에 들어왔고 HWP로 저장한 뒤 다시 열어도 232.613px였다.

## 대표 화면

| 동작 | 경로 | 쪽 | raw | 그림 |
| --- | --- | ---: | ---: | --- |
| 신청서 입력 후 삭제 · 원 PR 재측정 | Native | 1 | 98.86% | [review](images/form-undo-original-native-001-review.png) · [overlay](images/form-undo-original-native-001-overlay.png) |
| 신청서 입력 후 삭제 · 통합 후보 | Native | 1 | 100.00% | [review](images/form-undo-candidate-native-001-review.png) · [overlay](images/form-undo-candidate-native-001-overlay.png) |
| 표 앞 빈 문단 추가 · 편집 직후 | Native | 1 | 100.00% | [review](images/form-before-candidate-native-001-review.png) · [overlay](images/form-before-candidate-native-001-overlay.png) |
| 보도자료 입력 후 삭제 · 재열기 | WASM | 1 | 100.00% | [review](images/press-undo-reopened-wasm-001-review.png) · [overlay](images/press-undo-reopened-wasm-001-overlay.png) |

## 형식 유지와 변환 후 두 차례 재열기

별도 Native 검사에는 원본, 기준판 `87049403ba32bc0957f747955f3feed39730cb74`에서 저장한 HWP·HWPX, 후보 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`에서 저장한 HWP·HWPX를 사용했다. 위 여섯 편집과 두 탭 편집에 입력 5종, 출력 형식 2종을 조합해 [80개 경로](save-chains.tsv)를 대조했다. 각 경로는 첫 저장과 재열기 후 동일한 출력 형식으로 한 번 더 저장·재열기했다.

- 첫 저장에서 형식 유지 40건, 형식 변환 40건이다. 편집 직후의 본문·문단 및 탭 참조·표 내용·쪽수 등은 80건, 표 위치는 80건에서 유지됐다.
- 첫 재열기와 두 번째 재열기의 관찰값은 80건 모두 같았다. 저장 파일 자체는 두 차례의 SHA-256을 각각 기록했다.
- 탭 검사는 [7091 원본](../../../../../tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx)과 이를 바탕으로 만든 7170 합성 입력을 사용했다. 합성 입력은 첫 구역에 첫 문단만 남기고 첫 빈 텍스트를 A~E 사이에 탭 네 개를 넣은 문장으로 바꿨다. 탭의 (너비, 채움선, 유형)은 차례로 (0, 0, 1), (0, 0, 0), (4000, 3, 2), (3000, 3, 0)이다.
- 기준판에서 먼저 저장한 HWP를 HWPX로 변환한 탭 두 사례는 원시 탭 레코드가 정규화됐다. [경로별 표](save-chains.tsv)의 `normalized_tab_record`에 표시했다. `source_or_parent`는 최초 문서 경로이고 합성 입력은 모본 경로다. 각 검사에 실제 투입한 바이트는 `input_sha256`으로 구분한다.
