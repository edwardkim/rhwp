# #10259 2단계 · 캐럿과 선택 영역 조회에서 캐시된 쪽 트리 빌리기

## 변경

쪽 캐시와 머리말·꼬리말 미리보기는 각각 불변 트리를 공유한다. 한 쪽 조회는 콜백에
참조를 넘기고, 여러 쪽의 탐색과 미리보기는 필요한 범위에서 공유 핸들을 유지한다.
콜백 전에 캐시의 동적 빌림을 해제한다. 셀 편집에서 부분 트리를 갱신할 때는
`Arc::make_mut`으로 이미 읽고 있던 쪽을 보호한다.

## 확인

단계별 소스에서 `cargo build --locked -p rhwp --lib`를 실행하고 해당 rlib로
`issue_10259_borrowed_queries`, `issue_6452_header_footer_selection_cache`,
`issue_8880_bypath_table_path`, `issue_536_native_interaction`을 검사했다.
반복 본문·셀·꼬리말 조회에서 생성·복사 횟수 변화가 없고 편집 전후의 조회 결과를 구별한다.

[구현 계획](../plans/task_m100_10259_impl.md)의 일괄 승인 범위로 진행했다.
