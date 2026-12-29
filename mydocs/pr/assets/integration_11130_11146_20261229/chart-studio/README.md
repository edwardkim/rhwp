# #10890 정수 차트의 Studio 화면과 인쇄 기준

원본 `samples/issue10890/hwp07_chart.hwp`의 첫 쪽을 한컴 한글 2020 11.0.0.9172의 Hancom PDF 인쇄본
`pdf/issue10890/hwp07_chart-2020.pdf`와 비교했다. Studio의 screen 캡처는 794×1,123px,
PDFium 96 DPI 기준 PNG는 794×1,122px이다. Visual Sweep의 `silhouette_pair_metrics`에서
기본 2px 이웃 raw 판정을 썼다. 왼쪽 위를 맞추고 더 짧은 쪽 아래에 흰색 1px을 덧댄다.
자르기, 확대·축소, 영역 제외를 적용하지 않았다. 이 값은 실제 화면 비교이며 print 프로필 점수와 구분한다.

| 구분 | 요청 | 실제 | raw | 직접 재생 검사에서 남은 내역 |
|---|---|---|---:|---|
| 기준판 | canvas2d | canvas2d | 42.97% | 없음 |
| 기준판 | canvaskit-compat | canvaskit-compat | 43.37% | 없음 |
| 기준판 | canvaskit-default | canvaskit-default | 43.37% | 없음 |
| C4 | canvas2d | canvas2d | 99.24% | 없음 |
| C4 | canvaskit-compat | canvaskit-compat | 0.03% | rawSvg:unsupportedDirectReplay |
| C4 | canvaskit-default | canvas2d | 99.24% | runtimeBackendMismatch, runtimeDiagnosticsUnavailable |
| C5 + Studio 보정 | canvas2d | canvas2d | 99.24% | 없음 |
| C5 + Studio 보정 | canvaskit-compat | canvas2d | 99.24% | runtimeBackendMismatch, runtimeDiagnosticsUnavailable |
| C5 + Studio 보정 | canvaskit-default | canvas2d | 99.24% | runtimeBackendMismatch, runtimeDiagnosticsUnavailable |

기준판은 숫자를 읽지 못하고 OLE 진단 상자를 표시했다. C4에서 정수 셀을 읽은 뒤 Canvas2D에는
5개 항목과 4개 계열의 막대 20개 및 오른쪽 범례가 표시된다. CanvasKit 기본 모드는
미지원 차트를 발견하고 Canvas2D로 돌아가 같은 PNG를 만든다. 호환 모드는 CanvasKit을 그대로
사용해 쪽 모서리만 남고 차트가 사라졌다. 호환 화면의 내용 픽셀은 217개였다.
`rawSvg:unsupportedDirectReplay`는 `rhwp-studio/src/view/canvaskit/diagnostics.ts`의 기존 예상 미지원
목록에 있어 이 화면은 직접 재생 검사에서 실패로 보고되지 않았다.

## 직접 재생 경계

C4 및 C5 WASM의 `getCanvasPageLayerTree(0, 'screen', true)`에서 같은 9,033자짜리
`<g class="hwp-ole-chart hwp-ole-chart-rust-svg" …>`가 나왔다. `getCanvasKitDocumentPreflight`의
두 모드 모두 첫 쪽에 `hiddenCanvas2dOverlayRequired / rawSvg / unsupportedDirectReplay`를 남겼다.
Rust `src/renderer/canvaskit_policy.rs`의 `replayable_ole_chart`와 Studio
`src/view/canvaskit/ole-chart.ts`의 `oleChartImage`는 제한된 단일 SVG 이미지 조각만 직접 재생한다.
이번 벡터 그룹은 그 대상 밖이다. `src/core/canvaskit-document-preflight.ts`에서 보정 전에는
기본 모드만 이 사유를 검사했다. 글꼴이 누락되어 발생한 전환은 없다.

C5의 Studio 보정 전에는 Chrome 연결 준비가 30초 안에 끝나지 않아 화면을 얻지 못했다.
보정 전 화면은 C4 실측만 사용했고, C5에서는 같은 SVG와 사전 검사 결과를 확인했다.

## 보정 후 사용자 화면

보정 후 두 CanvasKit 요청은 미지원 조각을 발견하면 Canvas2D로 전환됐다. 세 요청 모두
완전히 같은 PNG를 얻었다. 이 재현본에서 기본 모드와 호환 모드는 CanvasKit 직접 재생을 사용하지 않는다.
`rhwp-studio/e2e/renderer-baseline.mjs`는 글꼴 이외 전환의 요청·사용 백엔드 불일치를
`runtimeBackendMismatch`로, CanvasKit 실행 정보 부재를 `runtimeDiagnosticsUnavailable`로 기록한다.
화면에서 차트 누락을 해소했으며, CanvasKit 자체로 직접 그리는 요구는 충족하지 못한다.

[요청별 측정 결과](results.tsv) · [입력 해시, 사전 검사와 실행 기록](results.json) ·
[기준판](baseclean-canvas2d.png) · [C4 호환](c4-canvaskit-compat.png) ·
[보정 후 호환](c5fix-canvaskit-compat.png) · [보정 후 기본](c5fix-canvaskit-default.png)
