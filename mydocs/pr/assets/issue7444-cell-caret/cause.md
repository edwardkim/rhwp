# #7444 현재 원인 재현 — 셀 선택 삭제와 캐럿 축

제보자의 공개 ZIP 원본(`tac.hwpx`, `t3x3.hwpx`, `repro.mjs`)을 내려받아 스크립트의 파일 접근·실제 API 호출을 확인하고 최신 devel 고정 WASM에 실행했다. 본문 Logical API는 입력·복사·삭제가 정상이다. legacy 셀 문자 축 API는 `3[그림]0`에서 위치2에 X를 넣으면 `3[그림]0X`이고 범위 0..3 삭제는 범위 초과다. 현행 Studio는 입력에 `replaceTextAtCellCaretByPath`를 사용하므로 같은 위치의 실제 입력은 `3[그림]X0`으로 이미 정상이다. 그러나 current caret range 0..3을 공백으로 대체하면 `「[그림]」`만 남고, Studio `DeleteSelectionCommand`는 `getCellParagraphLengthByPath`가 반환한 문자 길이2로 범위를 검사하고 문자 축의 `deleteRangeInCellByPath`로 삭제한다. 따라서 현재 일반 편집 경로의 선택 삭제에는 실제 잔여 결함이 있다.

원래 문자 축 CLI/WASM API를 바꾸지 않고 새 logical/caret 축에서 개체 포함 선택을 실제 본문 logical 삭제 계약과 일관되게 처리한다. 최내곽 cellPath·문단별 캐럿 길이를 사용하고 시작·끝 문단의 logical range를 확인한다. 삭제 포함 개체 및 인접 개체 경계를 처리하고 실제 Studio SnapshotCommand 선택 삭제·undo/redo·복사를 검증한다. 기존 문자 축 API/시리얼라이저 호환성을 유지한다. `repro-current-studio.log`가 기존 및 새 입력의 실측 비교다.

추가 확인(2026-12-18): #7219의 3×3 합성 표에서 그림 삽입·재저장본은 정상적인 데스크톱 인쇄에 성공했다. 두 차례 재저장 SHA가 동일하다. 그러나 그림 옆 기존 숫자 30이 현재 화면에서 빠지고 후속 본문 높이가 달라진다. 진단 인쇄는 정본 영수증 조건을 충족하지 못하므로 이를 독립 정본으로 등록하지 않는다. 그림 노출과 선택 축은 별도 원인으로 확인한다.

기존 `replaceTextAtCellCaretByPath`는 문자 변경과 문자 기반 Undo 기록에 직접 사용된다. 개체를 제거하는 범위 삭제는 셀 SnapshotCommand의 별도 logical API에서 처리해 개체 Undo/Redo를 보존한다. 기존 scalar API는 외부 호출자의 호환성을 유지하고 캐럿 길이는 별도 조회로 제공한다.

본문의 원래 `tac.hwpx`도 저장소 `tests/fixtures/issue_9146/edge_tac.hwpx`와 SHA가 같다. 현재 실제 Studio `InsertTextCommand`와 `ApplyCharFormatCommand`를 직접 확인했을 때 논리 위치 3에 X가 뒤 글자 사이로 삽입되고, 뒤 두 글자의 서식 적용은 3..5가 글자 길이4를 넘겨 실패했다. 기준 축을 변환해 입력과 서식을 보정한다. 개체 선택 음영도 실제 렌더 트리에서 표·그림의 원본 소유와 논리 위치를 대조한다. 본문 표 범위 2..3의 기존 사각형은 표보다 위에 있었고 뒤 두 글자 범위 3..5는 표 행에 걸친 폭이었다. 같은 물리 TextRun과 선택된 개체의 실제 영역을 사용해 고친다.
