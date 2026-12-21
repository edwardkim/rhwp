# #9247 편집 HWP 미리보기 갱신

`samples/tac-case-001.hwp`를 최신 devel에서 수정하고 내보내면 CFB `/PrvText`에는 편집 전 문자열이 남는다. 미리보기 초기화에서 기존 원본의 존재 여부만 보고 편집된 본문을 검사하지 않았기 때문이다.

편집 후에는 현재 본문으로 PrvText를 생성하고 더 이상 현재 내용을 나타내지 않는 PrvImage를 제거한다. 편집 없이 저장할 때는 두 원본 스트림을 보존한다. 실제 원본에서 "가", 재열기 후 "나"를 삽입한 두 저장의 CFB 스트림을 확인하는 `tests/cases/issue_9247_preview_after_edit.rs`를 추가했다. 집중 검사 통과 및 실제 CLI 수정 저장 완료. 변경 범위는 미리보기 스트림이며 조판 메트릭과 그림을 바꾸지 않는다.

## 전체 회귀에서 확인한 무본문 저장 경계

제9차 전체 회귀에서 `new_table_keep_with_anchor_saved::tables_that_never_turn_it_on_keep_their_saved_bytes` 1건이 실패했다. 같은 표의 no-op 속성 변경 전후 CFB 스트림을 직접 대조한 결과 기존에 없던 `/PrvText`가 길이 0으로 새로 생성됐다. 본문 미리보기 문자열이 비어 있으면 이 스트림을 만들지 않도록 보정했다. 실제 동일 입력의 두 내보내기 HWP는 수정 후 바이트 단위로 일치했다. 기존 회귀 기대값은 유지한다.

최종 fresh WASM 실제 HWP 편집 후 PrvText 갱신과 재열기·재편집 저장을 검사했다. 무편집 원본 미리보기도 보존됐다. [CFB 스트림 검사](../wasm-storage-check.json).
