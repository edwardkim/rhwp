# #9570 최초 로드와 글자 서식 재해소 계약 일치

기준 devel `4c2b23ac86`의 `mel-001.hwp`에서 기존 글자 모양 ID를 다시 지정하면 렌더 트리의 run 소속과 가로 위치가 변경됐다. 원 해결 #9177 (`dc5f347ae87`)은 독립 한컴 2020·2024 Print를 통해 HWP5/HWPX 첨자 공통 계약을 검증했지만 최초 `try_resolve_styles_for_document`는 기본 Legacy 값을 유지했다. 스타일 재해소 경로에서만 현재 계약을 적용하는 것이 원인이다. 같은 경로 차이가 자모 공급에도 존재했다.

공통 profile 적용을 최초 스타일 해소와 명시적 환경/호환 모드 재해소에서 공유한다. HWP3의 기존 Legacy 계약과 PDF 예외는 그대로 적용한다. Mac 사용자 글꼴 격리에서 `mel-001.hwp` 미편집 쪽의 render geometry와 문단 63의 동일 편집 시작 위치를 확인했고 #7737의 독립 인쇄 관계 회귀도 통과했다. #9566과 함께 23건 통과. `output/pr-review/issues-oldest-batch10-20261220/logs/9570-9566-focused.log`.

최종 코드의 원본 `mel-001.hwp`는 새 한컴 2020 MCP Hancom PDF Print를 기준으로 Native 20쪽 최저 98.68%를 확인했다. [전쪽 TSV](native-original.tsv) · [MCP 영수증](mcp-receipt.json).

기본 WASM 검사 목록의 중복 프로그램 때문에 outline font byte limit에 닿았다. 한컴 인쇄에 쓰인 원본 프로그램만 명시적으로 공급하여 20쪽 fresh WASM 최저 98.69%로 완료했다. [전쪽 TSV](wasm-original.tsv). 별도 글꼴 공급 조건과 두 실제 Hancom Gothic 원본 해시는 아래 검증용 글꼴 목록에 기록했다.

MCP의 실제 서버 `input_preprocess` 표식과 인쇄/다운로드 동일 job, SHA·쪽수는 [인쇄 기록](print-evidence.json) 및 [공개 oracle 감사 결과](print-evidence-audit.json)에 보존했다. 스크립트 안전 처리된 HWP는 공개 oracle 등록 상태가 `candidate`이며, 실물 스크립트에 조판 변경 명령이 없음을 [공통 조사](../print-provenance.json)에서 확인했다.

원 제보가 명시한 14쪽은 실제 프로그램을 지정한 Native와 fresh WASM에서 각각 100.00%를 확인했다. [Native review](native/review_014.png) · [overlay](native/overlay_014.png) · [WASM review](wasm/review_014.png) · [overlay](wasm/overlay_014.png).
