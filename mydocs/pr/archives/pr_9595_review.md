# PR #9595 자체 검토 — 현행 한컴 2020 Print 영수증과 회귀 입력 2종

## 최종 판정

**승인.** 현행 한컴 2020의 Print 응답을 같은 작업의 다운로드와 실제 파일에 연결해 검증했다. 병합 전에는 이 기록을 포함한 최종 head의 필수 검사와 병합 승인을 확인한다.

## 접수 정보

| 항목 | 검토 기록 |
| --- | --- |
| PR·작성자·검토자 | [#9595](https://github.com/edwardkim/rhwp/pull/9595) · postmelee 자체 검토 |
| base·검토한 코드 | devel `fa417fbb3275912083a169f9d3facced9df16dd6` · 제출 후보 `c18696f78de154a2106811dff0efd7c8e7bf6f8d` |
| 변경 범위 | 영수증 발급·감사와 테스트, 사용 지침, 기준 PDF 2개, 생성 기록과 공통 색인 등 8개 파일 |
| 이슈·검토 시점 상태 | [#9594](https://github.com/edwardkim/rhwp/issues/9594) 종료 대상 · Open, 지정 reviewer 없이 병합 가능 |

## 변경과 검증 결과

기존 2020 응답과 현행 응답은 같은 출력 모드를 사용한다. base에 현행 2020 성공 응답과 다운로드 파일을 입력했을 때 영수증 발급이 실패했다. 후보의 발급기는 중립 요청 옵션과 상태·다운로드의 작업 ID, 엔진·빌드, 출력 모드·방법, 전처리, 쪽수, 크기 및 실제 파일 해시를 대조한다. 이전 형식의 null 전처리를 현행 결과에 덧붙인 경우와 필수 증거를 일부 잃은 경우도 시험했다.

| 공개 원본 | 독립 Print PDF | 실제 출력 |
| --- | --- | --- |
| [#5590 행별 열 너비](../../../samples/issue5590_per_row_column_widths.hwpx) | [한컴 2020 기준 PDF](../../../pdf/issue5590_per_row_column_widths-hwpx-2020.pdf) | 11.0.0.9172 · A4 세로 1쪽 · 11,872바이트 |
| [#5595 회전 그림](../../../samples/issue5595_rotated_picture_topbottom.hwpx) | [한컴 2024 기준 PDF](../../../pdf/issue5595_rotated_picture_topbottom-hwpx-2024.pdf) | 13.0.0.4225 · A4 가로 1쪽 · 8,182바이트 |

[커밋에 포함된 영수증](../assets/issue5590-5595-print/receipts.json)에는 각 원본과 PDF의 전체 SHA-256이 있다. 보존된 실제 응답으로 영수증 발급을 재생한 결과 2024 개별 영수증은 바이트까지 일치했고, 새 기록 파일의 SHA-256은 `9a92fd93634dfcc410874b472d8025e066a6086e9c82c773fa6b113b7c4f8c4b`였다. 두 쌍 모두 현재 바이트에 대한 감사 결과가 `verified`였다.

- 기존 세트 2개의 원본·PDF 65쌍을 실제 해시로 대조했다. 기존에 인정한 34쌍(2020 25건·2024 9건)과 근거가 부족한 후보 31쌍(2020 15건·2024 16건)의 판정은 모두 종전과 같았다.
- `python3 -m unittest discover -s tools/oracle_public`의 테스트 137건이 통과했다. 서로 다른 작업·해시·출력 방법·전처리와 증거 누락은 거부됐다. [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46242604599/job/141282571603), [필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46242604694/job/141291215108), CodeQL, Adapter inter-diff, Proptest 및 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46245391829)가 제출 코드에서 성공했다.

## 시각 검증의 적용 범위

두 PDF는 기존 공개 합성 HWPX를 인쇄한 독립 비교 입력이다. 이 PR에서 검증한 항목은 생성 근거와 파일 대응이다. 조판·렌더링 경로나 시각 회귀 기대값이 바뀌지 않아 Native·WASM 렌더 결과의 충실도는 여기서 판정하지 않았다.
