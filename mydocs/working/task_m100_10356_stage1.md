# #10356 1단계 · 화면에서 원본 그림을 키로 조회

기준판 bb7d231c186에서 만든 WASM에 Node 24로 `samples/tac-img-02.hwpx`를
전달했다. `getPageLayerTreeWithProfile(0, 'screen', false, true)`는
167,052자다. 세 번째 인자가 true이면 89,500자다. 기존 그림 연산에 77,564자의
base64가 있었다. 생략본에서는 이 문자열이 사라졌고 리소스 표에 동일한 바이트가
남아 있지 않았다. 이 입력에서는 리소스 표 직렬화 변경 근거가 없다.

Studio의 내부 화면 재생, 글꼴 요청과 캐럿 경계 조회에만 생략을 요청한다.
Canvas 측정이 활성화되면 새 `getCanvasScreenLayerTreeByKey`로 같은 측정
세션을 사용한다. 키를 해석할 수 없는 WASM에는 인라인 데이터를 요청한다.
공개 객체 조회 기본값과 인쇄·고품질·strict 프로필, 키가 없는 합성 그림은 유지한다.

```sh
cd rhwp-studio
node --test tests/issue-10356-layer-transport.test.ts tests/canvaskit-layer-transport.test.ts tests/canvaskit-page-preparation.test.ts
```

기존 공개 JS 바인딩을 포함해 11건이 통과했다. 기본 JSON 계약과 두 가지 구버전
대체 경로를 검사했다. 실제 후보 WASM의 픽셀 대조는 제출 검증에 포함한다.
