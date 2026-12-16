# #10360 1단계 · CanvasKit 그림 조회

원문 문자열이 같은 그림은 그 문자열에 해당하는 BLAKE3 키를 최대 128개,
추정 24 MiB까지 보관한다. 원문이 같아도 요청한 자원 키와 대조한다.
디코딩 결과나 네이티브 참조를 이 조회표에 보관하지 않는다. 배열은 호출
사이에 바뀔 수 있어 매번 내용을 검사하고, 공유 메모리는 먼저 복사한다.

Node 24.22.1, CanvasKit software에서 부모 커밋 64e82b51c64와 같은
회귀 입력을 비교했다. 이 테스트는 JS 모듈 로딩에 기존 WASM 바인딩을
사용하며 엔진 WASM을 실행하지 않는다. 한 그림을 준비와 재생에서 네 번
조회했다. PNG에 tEXt 청크를 넣어 짧은 메시지용 단축 경로를 피했다.

| 측정한 호출 | 변경 전 | 변경 후 |
| --- | ---: | ---: |
| atob | 4 | 1 |
| BLAKE3 digest | 8 | 1 |
| 그림 디코드 | 1 | 1 |
| 가변 배열 조회 3회의 BLAKE3 digest | 6 | 3 |

`rhwp-studio`에서 `node --test tests/issue-10360-canvaskit-images.test.ts`
3건을 통과했다. 바이트가 바뀐 하위 배열, 다른 자원 키, 실패한 뒤 교체한
이미지, 문서 전환과 dispose를 함께 확인했다.

## 쪽 준비와 재생 사이의 원본 조회

#10356의 dev WASM을 양쪽에서 사용해 Studio 변경만 비교했다.
`rhwp_bg.wasm` SHA-256은 `638219f60fdf46f5c2358628d0cfc5ae7a29ce9adaee04d9dd28200d4edda643`이다.
Chromium에서 `node e2e/run-with-vite.mjs -- node e2e/screen-tree-issue10356.test.mjs --mode=headless`를
실행하고 `--large-image`를 추가해 반복했다. 키 조회 방식의 결과다.

| 문서와 쪽 | 키 수 | 원본 조회 전 → 후 | 조회한 바이트 전 → 후 | RGBA SHA-256 전후 동일 |
| --- | ---: | ---: | ---: | --- |
| tac-img-02.hwpx 1 | 1 | 1 → 1 | 58,172 → 58,172 | `c296b04d22d6d2b8634af599e826ada1bf4297ccf2c5aba8a29f0d301eb73f72` |
| issue9279/forest-press-release-tac-table-shape-tail.hwpx 3 | 5 | 7 → 5 | 27,954,233 → 18,461,881 | `9701cef83642d19bbfe795c9cf433914a1a9f5ce7b6eb772ae9d9b7db25c36e7` |

큰 문서에서는 디코드 캐시에서 양쪽 모두 5건이 밀려났다. 같은 쪽을 동기로 준비하면서
디코드에 성공한 원본을 기존 24 MiB 한도 안에 보관해 재생 때 다시 조회하는 비용을 줄였다.
한도를 넘으면 다시 조회할 수 있다. 외부 배열이나 부분 배열은 잡아 두지 않는다.
비동기 준비, 쪽 취소·해제, 문서 교체, 재생 종료 때 원본 참조를 버린다.
두 입력 모두 인라인과 키 조회의 픽셀이 같았고 실패는 0건이었다.

`node node_modules/typescript/bin/tsc --noEmit`과
`node --test --test-concurrency=1 tests/{issue-10360-replay,canvaskit-device-stroke-contract,canvaskit-cache-ownership,issue-10360-canvaskit-images}.test.ts`로
소유권과 해제 검사를 포함한 24건이 통과했다.
