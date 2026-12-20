# #9361 HWPX 메모 답글 확장 네임스페이스

원본 동일 URI에서 메모 확장 접두사를 he에서 m으로 바꾸면 기준 devel의 parentId가 1에서 null로 바뀌었다. XML 접두사는 문서가 임의 선택할 수 있으며 객체의 의미는 네임스페이스 URI와 local name으로 정해진다.

파서에서 URI로 확장 메모 요소를 식별하도록 보정했다. `tests/cases/issue_9361_memo_namespace.rs`는 같은 URI의 다른 접두사에서 답글 부모 관계를 확인하고 3회 재열기·저장으로 보존을 검사한다. 이름이 유사하지만 다른 URI인 요소는 확장 메모로 읽지 않는다. 집중 검사 통과.

최종 fresh WASM에서 접두사를 바꾼 원본을 세 번 저장·재열기하여 부모 답글 관계를 확인했다. [API 실행 기록](../wasm-api-probes.json).
