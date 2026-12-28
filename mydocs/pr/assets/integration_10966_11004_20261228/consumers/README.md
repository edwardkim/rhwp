# Studio의 쪽 배치와 실제 화면

기준판 `6bd5ec7e8595`과 통합 후보 `f6c071c43d16`에서 같은 파일을 일반 편집기의 파일 선택 경로로 열었다. 세 출력 모두 그림과 큰 표는 첫 쪽, 겹침 도형 뒤 마지막 로고는 3쪽에 남겼다. KLI 발췌 HWPX의 36행 8열 표와 OECD 주소를 포함한 출처 다섯 줄도 한 쪽에 들어갔다. 정상 대조군인 HWP는 각 출력에서 전후 PNG가 바이트 단위로 같았다.

| 입력별 한컴 인쇄본 | 쪽수 변화 | 기준판 CanvasKit | 후보 화면 | 후보와 인쇄본 일치율(%) |
|---|---|---|---|---|
| [안내 줄 뒤의 그림](../../../../../pdf/issue10970/picture-line-over-control-line-2020.pdf) | 2 → 1 | [1쪽](base/picture-canvaskit-1.png) · [2쪽](base/picture-canvaskit-2.png) | 1쪽 [Canvas2D](candidate/picture-canvas2d-1.png) · [CanvasKit](candidate/picture-canvaskit-1.png) · [SVG](candidate/picture-svg-1.png) | 99.97 / 99.97 / 100.00 |
| [본문보다 큰 표](../../../../../pdf/issue10970/oversized-table-after-zero-height-line-2020.pdf) | 2 → 1 | [1쪽](base/table-canvaskit-1.png) · [2쪽](base/table-canvaskit-2.png) | 1쪽 [Canvas2D](candidate/table-canvas2d-1.png) · [CanvasKit](candidate/table-canvaskit-1.png) · [SVG](candidate/table-svg-1.png) | 99.78 / 99.78 / 100.00 |
| [표와 겹치는 도형](../../../../../pdf/issue10970/overlap-allowed-shape-behind-table-2020.pdf) | 4 → 3 | [3쪽](base/shape-canvaskit-3.png) · [4쪽](base/shape-canvaskit-4.png) | 3쪽 [Canvas2D](candidate/shape-canvas2d-3.png) · [CanvasKit](candidate/shape-canvaskit-3.png) · [SVG](candidate/shape-svg-3.png) | 99.91 / 99.91 / 100.00 |
| [KLI 발췌 HWPX](../../../../../pdf/kli-tail-pagination/extracted-hwp5-origin-2020.pdf) | 2 → 1 | [1쪽](base/hwpx-canvaskit-1.png) · [2쪽](base/hwpx-canvaskit-2.png) | 1쪽 [Canvas2D](candidate/hwpx-canvas2d-1.png) · [CanvasKit](candidate/hwpx-canvaskit-1.png) · [SVG](candidate/hwpx-svg-1.png) | 99.89 / 99.87 / 99.98 |
| [KLI 발췌 HWP](../../../../../pdf/kli-tail-pagination/extracted-2020.pdf) | 1 → 1 | 정상 대조군 | 1쪽 [Canvas2D](candidate/hwp-canvas2d-1.png) · [CanvasKit](candidate/hwp-canvaskit-1.png) · [SVG](candidate/hwp-svg-1.png) | 99.89 / 99.87 / 99.98 |

일치율은 표에 연결한 쪽의 Canvas2D, CanvasKit, SVG 순이다. 한컴 2020 인쇄본과 화면 전체를 [2px 이웃 실루엣](../../../../../scripts/visual_sweep.py) 기준으로 대조했다. 편집 가이드를 포함한 원본 화면에서 보정 전 일치율을 구했다. 후보 7쪽의 세 출력 21장 중 최솟값은 99.62%다. [쪽별 분모와 불일치 픽셀](pages.tsv)에서 인쇄본에 없는 기준판의 추가 쪽은 점수를 비워 두었다. 이는 화면 배치의 보조 지표다. 큰 표의 첫 소제목은 한컴 인쇄본보다 획이 가늘다. 같은 차이를 [기준판 Canvas2D](base/table-canvas2d-2.png)와 [기준판 SVG](base/table-svg-2.png)에서도 확인했다. KLI 출처의 글자와 가로선은 두 빌드 모두 CanvasKit에서 인쇄본보다 옅다.

## 실제 배치와 변형본

- 저장 줄의 소속과 표·도형이 차지하는 높이를 공통 조판에서 계산한 뒤, CanvasView의 실제 페이지 영역과 SVG를 각각 확인했다. 그림의 회색 영역은 인쇄본과 같은 1,050픽셀 높이였고 표의 마지막 가로선은 인쇄본 y=1,052px, 세 출력 y=1,053px에 남았다. 도형 견본은 3쪽 표의 왼쪽 통합 칸과 오른쪽 분할 칸, 하단의 두 로고를 확인했다.
- [그림 두 장을 넣은 변형](candidate/twopics-canvaskit-1.png)은 [둘째 쪽](candidate/twopics-canvaskit-2.png)까지 한 장씩 그렸다. 같은 크기의 글상자로 그림을 바꾼 견본은 [기준판 2쪽](base/box-canvaskit-2.png)에서 [후보 1쪽](candidate/box-canvaskit-1.png)으로 옮겨 그림과 같은 y=45.6px에서 시작한다.
- 겹치는 도형을 앞 표 높이로 늘리면 [캡션이 없는 경우](candidate/noCaption-canvaskit-3.png) 3쪽, [아래 캡션을 붙이면](candidate/caption-canvaskit-4.png) 4쪽이다. 조판 좌표에서 4쪽의 캡션은 y=529.2px에서 끝나며 두 로고는 각각 y=533.0px와 540.1px에서 시작한다. 두 로고의 회색 띠가 나란히 보이는 첫 행은 세 출력 모두 y=540px다. [변형 근거](../layout.md)와 [쪽별 수직 위치](positions.tsv)를 함께 확인했다. 변형본은 소속과 겹침을 판정했으며 독립 인쇄본 점수에 포함하지 않았다.

## 실행과 글꼴

macOS 27.3.1에서 Chrome/159.0.8154.113, 100%, DPR 1, 96 CSS DPI, `screen`으로 열었다. 두 빌드는 로컬 `release/no-opt`다. 초기화에 쓴 WASM 응답 바이트와 JS를 확인했다. Vite가 바꾼 JS의 WASM 경로를 원래대로 환산해 패키지와 대조했다. 각 문서는 새 탭에서 열었다. 글꼴·그림 준비가 끝나면 쪽별 Canvas 영역을 브라우저에서 캡처해 DOM 그림과 앞뒤 레이어를 포함했다. SVG는 Studio의 portable 메트릭으로 내보내 Chrome에서 래스터화하고 전후 쪽수와 메트릭 상태 복원을 확인했다. 수직 위치는 페이지 위에서부터 0으로 세어 첫 행과 끝 행을 포함한다. 그림과 로고는 회색이 연속된 띠, 표는 긴 가로선, OECD 주소는 해당 줄의 잉크 범위를 쟀다.

- 별도 세션에서 로컬 글꼴 접근을 차단하면 두 빌드 모두 KLI HWP와 HWPX에서 글꼴을 준비하지 못해 Canvas2D로 전환됐다. [실제 선택과 누락된 패밀리](sessions.tsv)를 기록했다. 이 화면은 CanvasKit 비교에서 제외했다.
- 로컬 글꼴 감지로 1,635개 face를 확인한 세션에서는 모든 문서에서 요청한 Canvas2D 또는 CanvasKit software가 실제로 사용됐다. CanvasKit의 미지원 명령·그림 실패·숨은 Canvas2D 합성은 없었다. 큰 표의 일부 글리프는 돋움에서 Haansoft Dotum으로 대체됐다.
- [글꼴별 기록](fonts.tsv)은 SVG에 Chrome이 보고한 PostScript 이름과 글리프 수, CanvasKit이 준비한 해당 패밀리의 프로그램별 BLAKE3를 표시한다. Canvas2D의 글리프별 최종 face, SVG 글꼴 바이트, CanvasKit의 같은 패밀리 내 개별 프로그램 선택은 미검증이다. 기준판 KLI HWPX와 일부 캡션에서 CanvasKit 진단과 원문을 연결할 수 없는 글자는 `backendJoinMissing`으로 남겼다.
- [입력·인쇄본·실행물 해시와 화면 진단](verification.json) · [그림·표·도형](../../../../../samples/issue10970/) · [KLI 발췌본](../../../../../tests/fixtures/kli-tail-pagination/) · [한국노동연구원 발췌 출처와 이용 조건](../../kli-tail-pagination/README.md)

KLI 자료는 고용노동부가 공공누리 제1유형으로 공개한 한국노동연구원의 「2022년 전국노동조합 조직현황 분석」(책임연구원 조혁진)에서 마지막 표와 출처를 발췌했다.
