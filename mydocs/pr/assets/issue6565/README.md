# #6565 같은 저장 줄의 인라인 표 네 개

제보된 표 크기와 줄 소속을 갖는 합성 문서를 만들고 한컴 2020에서 재저장했다. [HWPX 원본](../../../../samples/issue6565/four-inline-tables.hwpx) 및 [독립 한컴 2020 Hancom PDF Print](../../../../pdf/issue6565/four-inline-tables-2020.pdf) 1쪽, [인쇄 영수증](print-receipt.json). 제보 당시의 실제 업무 문서는 확보하지 못했으므로 공개 합성 재현의 결과로 확인 범위를 한정한다.

## 원인과 결과

첫 세 표는 저장 줄 0에서 4,982HU의 높이를 공유하고 여백을 포함한 가로 합계 54,038HU가 저장 줄 폭 56,692HU에 들어간다. 마지막 표는 줄 1의 원점 6,302HU에 놓인다. 기존 저장 TAC 계획은 동일 owner를 거부하여 앞 세 표를 각각 수직으로 전진시키고 마지막 표를 다음 쪽에 놓았다. 보정 코드는 유효한 동일 저장 줄의 표들을 묶어 점유 끝과 줄 원점을 공유시키며 가로 정렬과 외곽 폭을 함께 사용한다.

최종 제품 변경 `0f99837de0`, 기준 `aeab5b859e14029ab97ca4831d0ea242f253c485`. 대상 전쪽 96 DPI, 보정 전 2px raw.

| 입력·출력 | 기준 / 후보 쪽수 | 후보 1쪽 |
|---|---:|---:|
| 한컴 2020 재저장 HWPX Native | 2 / 1 | 100.00% |
| 한컴 2020 재저장 HWPX fresh WASM | 2 / 1 | 100.00% |
| 한컴 2020 재저장 HWP Native(보조 검증) | 2 / 1 | 100.00% |
| 한컴 2020 재저장 HWP fresh WASM(보조 검증) | 2 / 1 | 100.00% |

기준 Native 및 fresh WASM 1쪽 10.98%는 쪽수 불일치가 있는 동일 입력의 비교 가능 쪽에 대한 측정값이다. 기준의 전체 2쪽을 한 쪽짜리 PDF의 전쪽 일치율로 보고하지 않는다. HWP 재저장 원본의 보조 인쇄는 MCP에서 빈 스크립트 전처리 표식(`scripts_disabled`)이 있어 공식 Print 쌍 등록 요건을 충족하는 HWPX(`input_preprocess=none`)를 신규 정식 원본으로 등록했다. 두 독립 인쇄의 네 표 채움 경계와 괘선은 동일했다.

- 기준 Native [1쪽 review](base-native/review-001.png) · [overlay](base-native/overlay-001.png) · [비교 TSV](base-native/silhouette.tsv).
- 기준 fresh WASM [1쪽 review](base-wasm/review-001.png) · [overlay](base-wasm/overlay-001.png) · [비교 TSV](base-wasm/silhouette.tsv).
- 후보 Native [raw](native/raw-001.png) · [Print PNG](native/pdf-001.png) · [review](native/review-001.png) · [overlay](native/overlay-001.png) · [전쪽 TSV](native/silhouette.tsv).
- 후보 fresh WASM [raw](wasm/raw-001.png) · [Print PNG](wasm/pdf-001.png) · [review](wasm/review-001.png) · [overlay](wasm/overlay-001.png) · [전쪽 TSV](wasm/silhouette.tsv).

두 backend에서 100.00%가 확인된 1쪽의 독립 PDF 좌표를 ±2px로 검증한다. 새 원본의 layout-anomaly는 기준/후보 모두 본문·용지 하단 넘침과 글자 겹침 0건이다. 쪽수 원장에는 독립 인쇄와 일치하는 1쪽을 등록했다. 저장 줄만 제거한 대조 입력에서 기준/후보 모두 1쪽 및 Native 원본 PNG SHA-256 동일성을 확인해 일반 재조판 경로도 보존했다. 리베이스로 신규 반영한 #6805 원본 전6쪽의 Native/fresh WASM 공식 표시값도 유지했다.

## 보호 및 전체 회귀

- [최신 보호문서 전쪽 비교](protected/comparison.json) — 모든 24종의 Native/fresh WASM 5,264쪽 공식 표시값 동일.
- [공개 글꼴 기여자 공통 보호](contributor-gate/comparison.json) — 8/8 통과.
- [최종 보고서](../../../report/task_m100_6565_report.md).
- [최종 검증 기록](validation.json) — 최소 글꼴 전체 15,446 PASS, Native Skia 4,257 PASS, 각각 실패 0건.
