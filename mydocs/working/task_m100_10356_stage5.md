# #10356 5단계 · 실제 전송량과 화면 대조

## 화면 입력과 비교 기준

Node 24.22.1, Rust 1.93.1, Linux x86_64에서 dev WASM을 새로 만들었다. 기본
기능의 `rhwp_bg.wasm` SHA-256은
`b8648f571b7613ebaef2a28657bad28f36401f3503f780a0d6d89eb6fac22a87`였다.
Chromium에서 같은 문서의 첫 쪽을 그렸다. CanvasKit software 렌더러를 매번
새로 만들어 앞선 디코드와 그림 캐시를 재사용하지 않았다.

```sh
scripts/wasm-pack-locked.sh --target web --out-dir pkg --dev
cd rhwp-studio
node node_modules/typescript/bin/tsc --noEmit
node --test tests/canvas-metric-session.test.ts tests/issue-10356-*.test.ts
RHWP_DISABLE_EXTERNAL_WEBFONTS=1 node e2e/run-with-vite.mjs -- node e2e/screen-tree-issue10356.test.mjs --mode=headless
```

`samples/tac-img-02.hwpx` 첫 쪽의 공개 JSON은 167,052자였다. 내부 화면 조회가
키를 사용하면 89,500자였고 그림 키 하나를 사용했다. 같은 화면을 다시 요청해도
추가 JSON 전송이 없었다. 두 RGBA 결과의 SHA-256은
`c296b04d22d6d2b8634af599e826ada1bf4297ccf2c5aba8a29f0d301eb73f72`로 같았다.
같은 쪽에서 (300, 950)의 hit-test와 컨트롤 배치를 두 번씩 요청했을 때
WASM의 실제 조회는 각각 한 번이었다. 화면·측정·글꼴·반복 질의 집중 검사
213건과 TypeScript 검사를 통과했다. 별도의 리소스 표 검사 11건도 통과했다.

## 측정 세션과 빌드

빈 문서의 요청 0건에서 첫 등록은 true, 선택 결과는 false, 전후 활성화 상태는
모두 false였다. 이때 첫 등록만으로 전체 표시를 무효화하는 현상을 회귀 테스트로
재현하고 수정했다. 측정 세션이 실제로 바뀌면 여전히 갱신한다. 활성 문서에서
portable 출력으로 전환할 때는 글꼴 폭과 줄 위치가 다를 수 있다. 중첩 호출을
한 번으로 묶고 예외에도 복구하는 기존 동작을 유지한다.

#7473에서 제공하는 cdylib 전용 빌드는 선택 사항이다. 이번 측정은 기본 빌드에서
전송량과 화면을 비교했다. 새 SIMD·최적화 수준·LTO 조합의 효과는 미측정이며
배포 설정과 워크플로는 변경하지 않았다.

## 큰 그림이 있는 공개 문서

기준판 `6562ddba4ab7`의 새 WASM에서 공개 HWPX 5개의 모든 쪽에 대해
원본 그림 포함·생략 JSON의 길이를 비교했다. `samples/issue9279/forest-press-release-tac-table-shape-tail.hwpx`
3쪽은 24,685,007자와 69,223자였다. 이 문서를 가공하지 않고 같은 화면 대조에
추가했다. 같은 쪽을 두 번 요청해도 한 번만 전송되는지, 이미지 키로 원본을
조회한 새 렌더러에서 인라인 경로와 같은 RGBA를 얻는지 검사한다. 좌표 조회는
두 번씩 호출하고 실제 WASM 호출 횟수를 센다. 고유 키 수와 별도로 준비와 재생 중
그림 조회 호출 수, 반환 바이트 합계, 캐시 축출 수와 실패 수를 기록한다.
제출 커밋의 수치는 PR에 기록한다.

```sh
cd rhwp-studio
RHWP_DISABLE_EXTERNAL_WEBFONTS=1 node e2e/run-with-vite.mjs -- node e2e/screen-tree-issue10356.test.mjs --mode=headless --large-image
```
