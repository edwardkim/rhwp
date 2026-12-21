# #9566 재저장 시 원본 표 칸의 줄 메트릭 보존

기준 devel `4c2b23ac86`에서 `multi-table-001.hwp`의 문단 15에 `가`를 삽입한 다음 저장·재열기했을 때 쪽 수는 2쪽으로 유지됐으나 표 글줄의 최대 기하 변위는 4.413333px였다. #8939 (`45fe234d0e5`)의 `/RhwpLineSegTags`는 bit 31의 해석을 인증한다. #9042의 `fb47a467b4` 및 `8be52c344b`는 인증된 rhwp 합성 입력의 오래된 셀 캐시를 현재 메트릭으로 복원하고 저장한다. 후자의 구역 전체 소유권 판정이 편집하지 않은 한컴 저장 셀까지 포함했다.

기존 태그 인증의 wire 계약은 유지한다. 원본 셀 메트릭을 보존하는 구역의 재작성 바이트는 별도 `/RhwpPreservedLineCache` SHA-256 표지로 인증한다. 원본과 관리 캐시의 수명을 구분하고 구역 분리·합병에서도 원본 소유권을 이어받는다. 기존 표지만 있는 저장본의 관리 캐시는 계속 갱신한다.

2026-12-20 Mac 사용자 글꼴 격리 집중 검사에서 본문 편집 후 두 번 저장·재열기한 기하 및 원본 6종의 구역 wire 재작성·두 번 재저장 기하가 일치했다. #8939와 #9042의 기존 관리 캐시 양성·음성 대조군도 통과했다. #9570과 함께 23건 실행, 23건 통과. `output/pr-review/issues-oldest-batch10-20261220/logs/9570-9566-focused.log`. 최종 전체 회귀 및 시각 검증은 통합 head에서 이어서 수행한다.

최종 fresh WASM API의 원 제보 편집과 저장·재열기 2회에서 전체 쪽수 `[2,2,2]`, 전체 render tree 및 SVG가 편집 직후부터 두 저장본까지 동일했다. [실제 재생 결과](preserved-output/wasm-replay.json). 별도 독립 한컴 2020 Print는 `pdf/issue9566/multi-table-001-2020.pdf`를 재산출했다. 미편집 원본 2쪽의 조직도 등 기존 Print 차이는 base와 후보 Native 모두 97.73%이고 실제 PNG SHA-256 `f29e0dec29f53204b577af544f6a639ee1e71e3587827fad6e2a55ee1013458d`로 완전히 동일하다. 새 한컴 고딕 원본 공급으로도 이 기존 차이는 해소되지 않았다. [원본 독립 인쇄 비교](review_002.png) · [overlay](overlay_002.png). 이 절의 저장·재열기 결함과 직접 원본 조판 차이를 구분한다. 후자의 미달은 별도 조판 검증 대상으로 남긴다.

MCP의 실제 서버 `input_preprocess` 표식과 인쇄/다운로드 동일 job, SHA·쪽수는 [인쇄 기록](print-evidence.json) 및 [공개 oracle 감사 결과](print-evidence-audit.json)에 보존했다. 스크립트 안전 처리된 HWP는 공개 oracle 등록 상태가 `candidate`이며, 실물 스크립트에 조판 변경 명령이 없음을 [공통 조사](../print-provenance.json)에서 확인했다.
