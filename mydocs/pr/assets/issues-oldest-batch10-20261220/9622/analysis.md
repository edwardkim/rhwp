# #9622 범위 삭제 이후 문단 안 쪽 리셋과 저장 글머리표 정합성

최신 devel에 원 제보의 문단 안 쪽 리셋 전진 수정이 존재한다. 실제 지정된 `deleteText`와 `deleteRange` 모두 3쪽에서 2쪽으로 이동하며, 첫 번째 방식은 독립 한컴 2020 Print와 Native 전쪽 100.00%였다. 두 번째 방식의 저장 후 인쇄는 1쪽 97.77%, 2쪽 100.00%로 첫 번째 목록 문단의 내어쓰기 차이가 남았다.

원본 문단 5와 6은 같은 글머리표 정의이며 `indent=0`이다. 첫 줄 `0x00260000`, 나머지 줄 `0x00160000`이다. 병합은 첫 줄만 남기고 다시 조판하므로 기존 `reflow_indentation_pattern`에서 둘째 줄의 저장 증거를 잃었고 저장 후 `0x00060000`이 됐다. rhwp는 목록의 표식 폭을 계산하여 후속 줄 내어쓰기를 했지만 한컴은 꺼진 bit 20에 따라 후속 줄을 본문 왼쪽에 두었다. 원본의 첫 줄이 문단 머리를 증명하는 한 줄짜리 소유자라면 새 후속 줄에도 내어쓰기 기록을 발행한다. 기존 여러 줄의 저장 기록이 모두 꺼진 경우는 유지한다.\n
회귀는 병합된 문단의 3줄, 후속 줄 bit 20과 문단 안 쪽 리셋 뒤 4줄의 HWPUNIT 좌표를 편집 직후와 재열기에서 확인한다.

Mac 최소 글꼴 및 native-skia 기능 집중 회귀 1건 PASS. `9622-candidate-focused.log`.

실제 두 삭제 방식의 저장본을 독립 한컴 2020 Print와 비교했다. Native 및 fresh WASM 각각 2+2쪽 모두 100.00%. [인쇄 이력](mcp-receipts.json). 최초 인쇄 입력은 `deleteText-print-input.hwp`, 최종 후보는 `deleteText.hwp`이다.

MCP의 실제 서버 `input_preprocess` 표식과 인쇄/다운로드 동일 job, SHA·쪽수는 [인쇄 기록](print-evidence.json) 및 [공개 oracle 감사 결과](print-evidence-audit.json)에 보존했다. 스크립트 안전 처리된 HWP는 공개 oracle 등록 상태가 `candidate`이며, 실물 스크립트에 조판 변경 명령이 없음을 [공통 조사](../print-provenance.json)에서 확인했다.
