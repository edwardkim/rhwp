# Studio 단위 검사에서 AI 배치 검토의 문서 타입 불일치

PR #10091에서 반영한 AI 편집 후 배치 검토는 문서 쪽수, 캐럿 위치, 쪽 크기, 개체 배치를 읽는다.
`upstream/devel`의 `4b1fd7c080`과 이번 통합 후보에서 해당 호출과 CI 전용 WASM 선언의 파일이 동일하다.

`tsc -p tsconfig.ci-unit.json --noEmit`은 단위 검사 전용 `HwpDocument` 선언을 사용한다.
이 선언의 문자열 인덱스 시그니처는 `LayoutDocument`가 요구하는 이름 있는 메서드를 보장하지 않는다.
`chat-controller.ts`에서 `TS2739`가 발생하며 메서드 네 개가 누락됐다고 진단한다.

생성 WASM 선언에 있는 `pageCount`, `getCursorRect`, `getPageInfo`, `getPageControlLayout`의 시그니처를
단위 검사 전용 선언에 명시한다. 실제 브라우저에서 실행하는 코드와 WASM API에 변경은 없다.

[AI 배치 검토 통합 PR #10091](https://github.com/edwardkim/rhwp/pull/10091)
