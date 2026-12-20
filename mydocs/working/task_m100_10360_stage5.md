# #10360 5단계 · 같은 쪽 재생과 1,000쪽 탐색

Linux x86_64, Rust 1.93.1, Node 24.22.1, Puppeteer와 Chromium 149.0.7827.55
빌드에서 실행했다. 외부 웹폰트를 끄고 CanvasKit은 software를 지정했다.
개발용 WASM의 SHA-256은 `849125f5b775b9b1604b45ab94607c7c30ffc6f289c2872c73f31741fac51602`이다.

```sh
scripts/wasm-pack-locked.sh --target web --out-dir pkg --dev
cd rhwp-studio
node node_modules/typescript/bin/tsc --noEmit
node --test --test-concurrency=1 tests/{issue-10360-*,canvaskit-device-stroke-contract,canvaskit-cache-ownership,table-mouse-resize-1491,table-hover-pagehint,clipboard-object-cut-safety}.test.ts
export RHWP_DISABLE_EXTERNAL_WEBFONTS=1
node e2e/run-with-vite.mjs -- node e2e/replay-issue10360.test.mjs --mode=headless
for backend in canvas2d canvaskit; do
  node e2e/run-with-vite.mjs -- node e2e/scroll-zoom-issue10360.test.mjs --mode=headless --backend="$backend"
done
```

TypeScript와 Node 검사 128건이 통과했다. 첫 E2E는 [3단계](task_m100_10360_stage3.md)의
두 문서에서 Canvas2D의 배율 왕복과 CanvasKit의 두 캔버스 왕복을 검사한다.
선행 커밋 64e82b51c64에서는 A로 돌아왔을 때 세 번째 surface를 생성했다.
전후 로그의 Canvas2D 및 CanvasKit RGBA 해시 12개가 모두 일치했다.

| 첫 쪽 100% | Canvas2D SHA-256 | CanvasKit SHA-256 |
| --- | --- | --- |
| tac-img-02 | `d255a0ccdf530ae174d895d4a5202e17c34a746c459a884e27bcb809a4624905` | `c296b04d22d6d2b8634af599e826ada1bf4297ccf2c5aba8a29f0d301eb73f72` |
| 3191107 | `5457381ec1a20d96437a70ddc0b531f6bc4741e4d45c0f76f0e0cf6eeb648fbe` | `588430cf5248dec3ea69f75c9ce92c842915d15373b241eecd4b8e57e8ad3a42` |

둘째 E2E는 저장소 템플릿으로 번호가 다른 1,000쪽 HWPX를 만들어 일반
편집기로 연다. 처음에는 로컬 함초롬바탕이 없어 CanvasKit이 Canvas2D로
복구됐다. 두 경로에서 같은 번들 Noto 글꼴을 명시한 문서로 다시 검사했다.
실제로 선택된 백엔드와 쪽 수, 쪽별 잉크와 표식, 확대·복귀 시 픽셀 해시를
검사한다. 11회 이동·확대 경로에서 가시 쪽과 양옆 한 쪽, 준비 후 한 번의
재생을 허용하는 상한을 적용했다. 경과 시간은 진단용이다.

| 경로 | 관측한 renderPage 호출 | 작업량 상한 |
| --- | ---: | ---: |
| canvas2d | 13 | 66 |
| canvaskit | 13 | 66 |
