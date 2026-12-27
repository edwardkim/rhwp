# PR #10913 구현과 검토 근거

[통합 판정](pr_10913_review.md) · [보정 전 분석](../assets/integration_10879_10902_20261227/analysis.md) · [대조 자료](../assets/integration_10879_10902_20261227/README.md)

## 조판 원칙 준수 검토

| 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | Mac에서 Rust·Studio와 새 WASM을 확인했고 코드 커밋의 CI가 통과했다. | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | 원 PR별 주장과 [저장된 구조](../assets/integration_10879_10902_20261227/structure-check/README.md)를 대조했다. #10875의 첫 문단 위치 처리를 보존하며 캡션 높이를 병합했다. | 충족 |
| 구현 근거와 일반성 | 한 칸 표의 안 여백과 실제 닫는 선 위치를 구분했다. [보정 과정의 회귀](../assets/integration_10879_10902_20261227/geometry/rowspan/analysis.md)를 저장된 경계와 다음 조각의 높이로 확인했다. | 충족 |
| 측정·배치 일관성 | [분할 셀](../assets/integration_10879_10902_20261227/caret/README.md)의 글줄과 캐럿의 쪽·단, 편집 후 갱신을 확인했다. | 충족 |
| 리베이스 반영 PR의 기능 보존 | devel의 중첩 표 원점과 단독 표의 줄 전진을 보존했다. [반복 그림 PDF](../assets/integration_10879_10902_20261227/mixed/10884/README.md) 9쌍은 각각 바이트가 같았다. | 충족 |
| 최종 출력 소비 계약 | Native·WASM 인쇄, [Qt·Flutter](../assets/integration_10879_10902_20261227/native/README.md), [PWA 경로](../assets/integration_10879_10902_20261227/mixed/10899/README.md)를 구분했다. 실제 음성 출력은 검사하지 않았다. | 충족 |
| 분할·이어받기 계약 | 3203501은 21쪽에서 20쪽으로 복원됐다. 전직 면제 표 2쪽은 중간 후보 73.64%·73.89%에서 최종 양쪽 100.00%로 회복했다. | 충족 |
| 줄 소속과 점유 높이 | [각주 참조와 본문](../assets/integration_10879_10902_20261227/structure/README.md)이 107쪽과 108쪽으로 나뉜다. [규제영향분석서 27쪽](../assets/integration_10879_10902_20261227/geometry/diagnostic-results.md)은 98.00%·97.91%에서 양쪽 100.00%로 개선됐다. | 충족 |
| 사례와 증거의 독립성 | [원본과 PDF](../assets/integration_10879_10902_20261227/documents.tsv), [MCP 인쇄 결과](../assets/integration_10879_10902_20261227/print-references.tsv), [글꼴](../assets/integration_10879_10902_20261227/font-files.tsv)을 기록했다. | 충족 |
| 기준값 변경 | 새 원본과 인쇄본 12쌍을 쪽수 대조에 등록했다. 보호문서의 기존 5,264행과 허용 오차는 유지했다. | 충족 |
| 회귀 추가·변경의 선행 조건 | 기준판과 후보, [같은 조건의 원 PR](../assets/integration_10879_10902_20261227/direct.tsv)을 분리했다. 신규 쪽수 자료를 반영한 뒤 해당 검사를 다시 통과했다. | 충족 |
| 90% 통과 후 확대 판독 | [WMF](../assets/integration_10879_10902_20261227/wmf/README.md)의 글자 농도와 자르기, [보조 자료 79쪽](../assets/integration_10879_10902_20261227/orig10888/README.md)의 숫자와 괘선을 확인했다. | 충족 |
| 주장과 검증 범위 | 원 PR의 전쪽 대조와 선택한 쪽의 추가 대조를 분리했다. 반복 그림 HWPX 24쪽은 별도다. CPU 중앙값은 1.610초에서 1.475초로 줄고 경과 시간은 8.905초에서 10.000초로 늘었다. | 충족 |
