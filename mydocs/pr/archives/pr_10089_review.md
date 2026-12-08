# PR #10089 검토 — CanvasKit 이미지 준비와 첫 화면 표시 순서

## 최종 판정

**승인**

[원 PR #10089](https://github.com/edwardkim/rhwp/pull/10089) · seo-rii · 검토 head `69e10d070b907e77a5255fc1454cfd0de5f3121a`.
`72639a51ac`, `f5844eb12e`, `69e10d070b`를 통합 순서대로 적용했다.
기준은 `4b1fd7c080`이고 제품 검증 커밋은 `1ac101726f`이다.

## 주장과 검증

- 같은 쪽에서 필요한 준비만 기다리고 문서 리비전이 바뀌면 최신 쪽 이미지 준비 결과를 사용한다.
  페이지 준비와 렌더 백엔드 테스트 68건이 통과했다.
- Chromium에서 원 PR의 [표지 SVG 재현 HWPX](../../../samples/issue3460/svg_picture_repro.hwpx)를 열었다.
  실제 SVG 디코딩 완료 콜백을 보류하고 문서 글꼴을 갱신해 렌더 리비전을 3에서 4로 바꿨다.
  디코딩 보류 네 건 동안 완료 0회, 해제 뒤 완료 1회였다. 완료 시 첫 쪽 CanvasKit 캔버스는
  794×1123이었고 배너의 남색 계열 픽셀은 95,622개였다.
- 브라우저 검사에서만 이미지 캐시 한도를 1픽셀로 낮춰 Canvas2D 전환을 유도했다.
  같은 HWPX 1쪽을 Canvas2D로 직접 연 픽셀과 전환 후 픽셀의 차이는 0개였다.
- 전체 Studio 2,868건이 통과했고 2건을 건너뛰었다. 호스트 `wasm-pack --target web --no-opt` 빌드를 사용했으며
  Chromium이 받은 세 WASM 응답의 SHA-256이 빌드 산출물과 일치했다. 이 변경은 Studio 화면 표시와 이미지 복구의
  경계를 바꾼다. 한컴 PDF 대비 인쇄 조판은 원 PR의 주장에 포함되지 않는다.

[브라우저 검사](../assets/integration_20261208_gtk_canvas_ci/10089/studio-image-first-paint.json) ·
[WASM 응답 확인](../assets/integration_20261208_gtk_canvas_ci/10089/browser-wasm-consumption.json) ·
[첫 CanvasKit 화면](../assets/integration_20261208_gtk_canvas_ci/10089/canvaskit-first-paint.png) ·
[복구 Canvas2D 화면](../assets/integration_20261208_gtk_canvas_ci/10089/canvaskit-fallback.png)

## 최종 렌더러 재검증

후속 표 제목의 기준선 보정이 포함된 `aff1bd7509`의 fresh WASM을 Chromium에 공급했다.
브라우저가 받은 세 응답의 SHA-256을 확인했다. SVG 디코딩 보류 중 완료 0회, 해제 뒤 완료 1회,
Canvas2D 직접 출력과 전환 출력의 픽셀 차이 0개를 다시 확인했다.
첫 CanvasKit 화면과 복구 화면의 PNG는 기존 증적과 바이트가 같았다.
[최종 렌더러 실행 기록](../assets/integration_20261208_gtk_canvas_ci/10089/final-renderer-recheck.json)

## Merge 후 contributor PR comment 계획

CanvasKit 이미지 준비와 첫 화면 표시 순서를 고쳐 주셔서 감사합니다. 실제 Chromium에서 원 PR의 표지 SVG
문서를 열어, 글꼴 갱신으로 이전 준비가 교체된 동안 완료 신호가 0회이고 최신 캔버스가 그려진 뒤 1회인지
확인했습니다. 캐시 한도를 넘긴 경우 Canvas2D로 재생성한 표지와 직접 Canvas2D로 연 표지의 픽셀도
모두 일치했습니다. 병합 SHA의 첫 화면과 복구 화면을 첨부합니다.
