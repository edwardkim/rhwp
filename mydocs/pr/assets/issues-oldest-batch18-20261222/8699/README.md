# #8699 기존 해결 재확인

기준 `c89c19eca75fbce342af8e1dc09292ddfe863c9c`. 제보의 원래 합성 파일은 공개 첨부되어 있지 않아 기존 #8573의 공개 `whitespace-host-topbottom-stacked-zones.hwp`를 HWPX로 변환하고, TOP·TITLE·빈 줄·자리차지 1행 표·AFTER가 뒤에 2단 → 1단 정의를 넣은 합성 입력과 단 정의를 없앤 대조군을 작성했다. 기존 제보의 원본 좌표를 재현하는 조건으로 검증했다.

각 입력에 대해 MCP 데스크톱 한컴 2020(11.0.0.9172) Hancom PDF(1.3.0.550) 인쇄로 1쪽씩 독립 기준을 만들었다. 현재 devel에서 TOP의 y=143.60px 및 TITLE의 y=164.93px는 두 문서 사이에 동일하며 표 앞 글이 아래로 밀리지 않는다.

| 입력 | Native raw | WASM raw | 오버레이 |
|---|---:|---:|---|
| [단 정의 포함](../../../../../samples/issue8699/zone_table_shift.hwpx) | 99.48% | 99.48% | [Native](native-zone_table_shift-overlay.png) · [WASM](wasm-zone_table_shift-overlay.png) |
| [대조군](../../../../../samples/issue8699/zone_table_shift_nozone.hwpx) | 100.00% | 100.00% | [Native](native-zone_table_shift_nozone-overlay.png) · [WASM](wasm-zone_table_shift_nozone-overlay.png) |

[입력과 PDF의 해시 및 실측](results.json). 제보 당시의 비공개 실문서에 대한 단정 없이 공개 재현 조건에서 문제가 사라진 것을 확인했다. 새 제품 수정 건수에서 제외한다.
