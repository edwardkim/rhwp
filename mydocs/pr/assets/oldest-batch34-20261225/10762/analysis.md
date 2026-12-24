# [#10762](https://github.com/edwardkim/rhwp/issues/10762) 앞 표 뒤의 음수 줄간격과 인쇄 창

## 원인과 수정

표의 저장 줄과 다음 문단 원점이 이어지면 음수 간격과 제어 전용 줄을 반영한다. 투명 여백 바깥의 불투명 인쇄 창은 JPEG 띠로 전달한다.

[선행 분석](../../../../../mydocs/working/task_m100_10762_stage1.md) · 분석 커밋 `2eccba8103` · 수정 커밋 `a86f2aa780`, `b51ee385f8`

## 검증

실제 보도자료 세 건의 총 11쪽을 한컴 2024와 비교했다. 보도자료의 사진 재배포 권한이 확인되지 않아 원본과 PDF는 로컬에 보관한다. 두 합성 문서의 한컴 2020 인쇄본도 확인했다.

[재현 경로](../../../../../tests/cases/issue_8969_owned_tac_lines.rs) · [입력과 SHA-256](../inputs.json)

| 입력 | Native 최저 | WASM 최저 |
| --- | --- | --- |
| 10762-156786465 | [99.23%](native/10762-156786465/silhouette.tsv) | [99.58%](wasm/10762-156786465/silhouette.tsv) |
| 10762-156788442 | [100.00%](native/10762-156788442/silhouette.tsv) | [100.00%](wasm/10762-156788442/silhouette.tsv) |
| 10762-156788739 | [99.87%](native/10762-156788739/silhouette.tsv) | [99.87%](wasm/10762-156788739/silhouette.tsv) |

[신고 문서 전쪽의 기준판·후보 비교](comparison.tsv)에서 앞 표 뒤의 배치와 3쪽 인쇄 창을 확인했다. 세 문서 11쪽씩 두 경로의 하락은 없다.

### 합성 문서 재검증

기존 합성본은 문단의 줄간격과 저장 줄이 일치하지 않았다. 쪽 번호 제어와 문단 속성을 복원했고, 표 높이와 후속 원점은 한컴의 재저장 결과를 따랐다. 같은 두 문서를 한컴 2020에서 다시 인쇄했다.

| 문서 | Native 기준 | Native 후보 | WASM 기준 | WASM 후보 |
| --- | --- | --- | --- | --- |
| negative-table-spacing | [100.00%](native/negative-table-spacing/base.tsv) | [100.00%](native/negative-table-spacing/candidate.tsv) | [100.00%](wasm/negative-table-spacing/base.tsv) | [100.00%](wasm/negative-table-spacing/candidate.tsv) |
| negative-table-spacing 확대 | — | [Native](native/negative-table-spacing/overlay_001.png) | — | [WASM](wasm/negative-table-spacing/overlay_001.png) |
| negative-table-tail | [73.24%](native/negative-table-tail/base.tsv) | [100.00%](native/negative-table-tail/candidate.tsv) | [73.37%](wasm/negative-table-tail/base.tsv) | [100.00%](wasm/negative-table-tail/candidate.tsv) |
| negative-table-tail 확대 | — | [Native](native/negative-table-tail/overlay_001.png) | — | [WASM](wasm/negative-table-tail/overlay_001.png) |
