# #8179 칸 안 글 앞으로 표의 저장 앵커 줄

## 재현 근거

LH 공식 [2026년 10월 22일 인천지역본부 공고](https://apply.lh.or.kr/lhapply/apply/wt/wrtanc/selectWrtancInfo.do?aisTpCd=26&ccrCnntSysDsCd=03&mi=1026&panId=2015122300020931&uppAisTpCd=13)의 첨부 HWPX를 확보했다. 원본 SHA-256은 `b24a9d8549dc85ed799837197a0c1ae99f706151f221215e369f40ec88f0aa07`이다. 이슈에 적힌 paraPrIDRef 59, 표 너비 15269 HU, 가로 오프셋 36670 HU, 세로 오프셋 -135 HU, 저장 줄 시작 0/78/154 및 세로 좌표 21055/22335/23615가 모두 일치한다.

원본 저장 버전은 한글 2022 12.0.0.4426이며, MCP engine 2020의 Hancom PDF 한 쪽씩 인쇄로 15쪽 비교본을 얻었다. Creator Hwp 2020 11.0.0.9172, Producer Hancom PDF 1.3.0.550, PDF SHA-256 `7f10919c2dde6aaa6623a3b0115010a649c64a1aa36d2959b821bfc5fc1e95f5`이다.

## 원인

최신 devel과 제품 소스가 동일한 기준 바이너리에서 14쪽의 표 상단은 645.6px이며 한컴의 PDF 벡터 경계는 680.38px이다. 호스트 문단의 실제 줄 상단은 644.5, 661.6, 678.6px이고 표는 마지막 줄 뒤 공백에 놓여야 한다. 현재 중첩 겹침 표의 공통 상자는 문단 첫 줄을 기준으로 잡는다. 저장된 세 번째 앵커 줄과 첫 줄의 차이는 2560 HU(34.13px)로 나타난 위치 차이를 설명한다. 14쪽 다른 한 줄짜리 동의 표는 대조군이다.

저장 줄과 컨트롤 위치가 일치하고 문단의 끝 공백 뒤에 놓이는 글 앞으로 표의 경우 해당 줄의 상대 위치를 공통 측정·그리기 상자에 반영하는 방안을 검증한다.

첫 보정 실측에서 표 상단은 678.4px로 개선됐지만 셀 그룹의 저장 줄 오프셋을 중복 반영해 바깥 표 높이가 347.0px에서 378.5px로 증가했다. 후속 문단이 밀려 원시 실루엣이 82.62%로 하락했으므로 첫 보정은 승인하지 않는다. 저장 줄 그룹을 이미 측정하는 호출 쪽에서는 같은 상대 오프셋을 다시 점유 높이로 더하지 않게 수정한다.

두 번째 보정에서 저장 줄 그룹의 중복 오프셋을 제거했다. 문제의 14쪽 Native 실루엣은 98.96% → 100.00%이며 기존 바깥 표 뒤의 문단 위치도 복원됐다. 실제 15쪽 전체의 Native·fresh WASM 및 보호 문서 검증을 이어간다.

Native 전 15쪽 최저 98.96% → 99.88%, 98% 미만 0쪽. 14쪽만 98.96% → 100.00%로 상승했고 나머지 14쪽의 반올림된 raw 표시값은 유지됐다. [기준 TSV](native/base-silhouette.tsv) · [후보 TSV](native/silhouette.tsv).

fresh WASM 전 15쪽은 최저 98.97% → 99.87%, 98% 미만 0쪽이다. 14쪽은 98.97% → 100.00%이고 그 외 14쪽의 표시값이 유지됐다. [기준 TSV](wasm/base-silhouette.tsv) · [후보 TSV](wasm/silhouette.tsv). Native와 fresh WASM 모두 전체 쪽수 15를 유지한다.

최종 제품 코드 SHA `d62de3650feb17665c3a0b93ce4d9656017f2ee5`. 실제 Native render tree에서 표 상단 679.7px, 마지막 글줄 678.6px, 독립 Print 표 상단 680.38px이다. 바깥 표 높이 347.0px 유지, 같은 쪽의 한 줄짜리 대조군 표 상단 1019.0px 유지. [이전 Native overlay](base-overlay-p014.png) · [후보 Native](candidate-overlay-p014.png) · [후보 fresh WASM](wasm/overlay_014.png).

파일과 비교 기준: [HWPX 원본](../../../../../samples/issue8179/incheon-rental-recruitment-20261022.hwpx), [한컴 PDF](../../../../../pdf/issue8179/incheon-rental-recruitment-20261022-2020.pdf). 저장 원본의 줄 관계 및 공개 렌더 트리와 해당 한컴 Print의 좌표를 검사하는 회귀를 추가했다.
