# 새 표 크기 변경과 저장 검증

[구현과 측정 결과](../../task_m100_10605_report.md) · [원본 파일](../../../../tests/fixtures/issue10605/) · [한컴 2024 인쇄본](../../../../pdf/issue10605/)

새 문서에서 표를 만들고 첫 칸에 ‘가’를 입력한 다음 Native의 `resizeTableObject`를 호출했다. HWP와 HWPX는 각각 새 문서에서 시작했다. [저장 전후 수치](roundtrip.tsv)는 입력 순서를 바꾼 경우와 빈 표, 너비만 변경한 경우도 포함한다. 모든 크기는 HWPUNIT 단위다.

| 파일 이름 | 확인할 조건 |
| --- | --- |
| `before` | 수정 전 새 표의 높이 3,284가 저장 후 2,564로 줄어든다. |
| `reloaded` | 먼저 저장해 다시 연 표에서 같은 높이를 지정한 대조군이다. |
| `text` | 수정 후 두 행에 1,642씩 배분한다. |
| `large` | 높이 6,164를 두 행에 3,082씩 배분한다. |
| `gap-first` | 첫 보정에서는 행 사이의 간격만 계산했다. |
| `gap` | 간격 240을 위아래와 두 행 사이에 반영한다. |
| `contract` | [Native 명령 검사](../../../../bindings/Native/tests/native_commands_contract.py)의 2행 3열 예제다. |

## 독립 인쇄 자료

- [HWPX 7건](receipts.json)은 한컴 2024 인쇄 서비스가 전처리 없이 출력했다. 원본과 내려받은 PDF의 해시, 작업 ID, 제품 빌드, 1쪽 인쇄 결과를 대조했다.
- [HWP 7건](hwp-print.json)은 같은 서비스가 문서 스크립트를 끄고 인쇄했다. 응답의 `scripts_disabled` 기록을 보존했다. 이 파일들은 HWP 저장 경로를 확인하는 보조 자료다.
- 각 PDF를 `pdftoppm -r 288 -gray -singlefile`로 변환했다. [인쇄 대조표](hancom-print.tsv)에서 같은 조건의 HWP와 HWPX는 7쌍 모두 회색조 이미지의 SHA-256이 같다. 명시한 높이가 저장된 행과 표 바깥 괘선에 모두 반영되는지 확인했다.
- [쪽별 측정표](visual.tsv)는 수정한 조건 4종에 대해 두 형식을 모두 측정하고 기존 작은 글꼴 표의 두 쪽도 확인한 결과다. 수정 전과 첫 보정의 실패 사례는 합격 수치에 포함하지 않았다.

## 제출용 비교 자료

[입력별 파일 해시](../../../pr/assets/issue_10605_table_height/inputs.tsv) · [대표 쪽 지표](../../../pr/assets/issue_10605_table_height/panels.tsv) · [보호 문서 TSV 목록](../../../pr/assets/issue_10605_table_height/protected.tsv)

| 첫 쪽 | Native 비교 · 겹침 | 브라우저 비교 · 겹침 |
| --- | --- | --- |
| 높이 3,284 | [비교](../../../pr/assets/issue_10605_table_height/native/text-hwpx-review.png) · [겹침](../../../pr/assets/issue_10605_table_height/native/text-hwpx-overlay.png) | [비교](../../../pr/assets/issue_10605_table_height/wasm/text-hwpx-review.png) · [겹침](../../../pr/assets/issue_10605_table_height/wasm/text-hwpx-overlay.png) |
| 간격 240 | [비교](../../../pr/assets/issue_10605_table_height/native/gap-hwpx-review.png) · [겹침](../../../pr/assets/issue_10605_table_height/native/gap-hwpx-overlay.png) | [비교](../../../pr/assets/issue_10605_table_height/wasm/gap-hwpx-review.png) · [겹침](../../../pr/assets/issue_10605_table_height/wasm/gap-hwpx-overlay.png) |
