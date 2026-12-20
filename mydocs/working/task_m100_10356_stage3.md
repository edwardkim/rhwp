# #10356 3단계 · 화면과 반복 조회 재사용

화면용 v1 JSON을 읽은 뒤 Rust 캐시의 해당 변형이 유지되는 동안 파싱한 객체를
내부 소비자가 재사용한다. 원문이 2 MiB 이하인 최근 네 쪽만 보관한다. JS 메모리의
정확한 바이트 예산은 아니다. 쪽·문서·글꼴 생략·Canvas 측정 선택과 코어가 발급한
항목 식별자가 일치해야 한다. 재삽입과 축출을 구별하며 공개 조회 기본값은 매번 새
객체를 반환한다. 그림 원본을 요청할 수 없는 WASM에는 이 최적화를 쓰지 않는다.

Canvas2D 화면은 유효한 본문 편집이나 한 쪽 텍스트 수정에서 변경 목록을 가져온다.
기하가 유지되면 변경 쪽만 메타데이터를 조회하고 이전 표면을 폐기한다. 화면에 다시
붙일 수 있는 표면의 키와 비동기 작업의 최신성 판정을 분리했다. 직전 편집이 예약한
프레임까지 회수하고, 글꼴·화면·쪽 수·조판 상태를 확인할 수 없는 경우 전체 경로로
돌린다. CanvasKit의 준비된 리소스와 진단은 기존 수명을 유지한다.

캐럿과 개체 조회의 트리 복제 추정은 #10259 이후 재현되지 않았다. 다만
`samples/tac-img-02.hwpx`의 첫 쪽에서 `getPageControlLayout(0)`은 1,608자,
`hitTest(0, 300, 950)`는 114자를 80회씩 동일하게 생성했다. 각각 마지막 한 응답을
보관하며, 같은 문서의 유효한 쪽 세대와 정확한 좌표가 맞을 때만 재사용한다. 중첩
경로와 개체 배열의 소유권은 기존 호출자에게 있다. 동일 입력에서 Node 24의 문자열
파싱 중앙값은 30·5 µs, structuredClone은 55·12 µs였다. 기존 응답을 그대로
파싱하므로 새 타입 변환이나 중첩 구조의 복제 비용이 들지 않는다.

Studio에서 아래 검사를 수행했다. 변경 쪽의 이전 표면, 연속 편집과 스크롤,
문서 전환, 객체 소유권, 구버전 WASM을 포함한다.

```sh
node --test --test-concurrency=2 tests/{canvas-view-surface-cache,selection-layout-refresh,canvas-backend-lifetime,canvas-view-zoom-scheduler,canvas-view-zoom-preview,canvaskit-page-preparation,issue-10356-screen-cache,issue-10356-screen-changes,issue-10356-layer-transport,render-backend,host-font-page-requests}.test.ts
node --test tests/issue-10356-screen-query.test.ts
node node_modules/typescript/bin/tsc --noEmit
```
