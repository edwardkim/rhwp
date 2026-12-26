# #7688 수식이 편집 화면과 인쇄에서 다르게 보이던 문제

[이슈 #7688](https://github.com/edwardkim/rhwp/issues/7688) · [이번 보완 계획](../plans/task_m100_7688_impl.md) · [첫 조사](archives/task_m100_7688_report.md)

수식 글꼴을 공급한 상태에서 [eq-01.hwp](../../samples/eq-01.hwp)의 등호와 숫자, 백분율, 덧셈·뺄셈 기호가 인쇄할 때 네모로 바뀌었다. 수정 후 인쇄 창의 SVG에서 전용 문자 18개가 사라지고 해당 기호가 정상적으로 표시됐다. PDF의 텍스트 추출 결과도 정상 대조본과 같다. 문서에 들어 있는 수식과 이미 계산한 글자의 위치는 그대로 쓴다.

![한컴 인쇄, 수정 전후 인쇄, Canvas2D와 CanvasKit의 같은 수식](assets/issue7688-equation-print/comparison.png)

## 원인과 수정

[seo-rii 님의 수식 보완](../pr/archives/pr_9812_review.md)과 [글상자 보완](../pr/archives/pr_9814_review.md)은 [#9847](https://github.com/edwardkim/rhwp/pull/9847)에 반영됐다. 새로 재현한 문제는 Studio가 준비한 글꼴을 실제로 그리는 창에서도 쓸 수 있는지에 달려 있었다.

- **독립 SVG**에서는 한컴 수식 레이아웃이 정한 기호와 위치를 사용한다. 기존 WASM은 화면에 등록한 글꼴에 글리프가 있으면 독립 SVG에서도 전용 문자를 사용했다. 파일 메뉴의 인쇄 창과 PDF 프레임은 편집기 창의 글꼴을 상속하지 않는다. 수정 전 같은 인쇄 창에 글꼴만 등록한 대조에서 기호가 복원됐다. 이제 [내장 글꼴 수집](../../src/document_core/queries/rendering.rs)과 [SVG 그리기](../../src/renderer/svg.rs)가 문서 순서상 첫 수식 글꼴과 그 글리프 범위를 함께 확인한다. 글꼴을 포함할 수 없으면 일반 문자나 기존 윤곽으로 그린다. 로컬 글꼴 파일을 출력물에 추가하지 않는다.
- **Canvas2D**는 인쇄용 메트릭으로 전환할 때 이미 준비한 글꼴과의 연결도 끊겼다. [브리지](../../rhwp-studio/src/core/wasm-bridge.ts)가 일반 인쇄와 부분 인쇄에서 실제 그리는 동안 [준비된 수식 글꼴](../../rhwp-studio/src/core/host-canvas-fonts.ts)을 연결한다. 본문과 뒤쪽 대체 글꼴에 화면용 별칭을 추가하지 않는다. [글꼴 요청](../../rhwp-studio/src/core/host-font-requests.ts)은 색을 지정한 수식과 단독 백분율도 포함한다. 그리기가 실패해도 화면용 상태를 복원한다.
- **작은따옴표**를 복원하기 위해 [공통 문자 대응표](../../src/renderer/equation/hancom_glyphs.rs)에 인용 문자 역할을 추가했다. 한컴 글꼴의 `U+E050`을 쓸 수 없을 때 인용한 작은따옴표는 `U+0027`로 표시한다. 미분 기호 `U+2032`는 변환하지 않는다. [원본 수식](../../tests/fixtures/equation-font-metrics/equation-prime-width-diagnostic.hwpx)에서 여섯 크기마다 작은따옴표 1개와 미분 기호 9개를 확인했다. [한컴 저장본](../../tests/fixtures/equation-font-metrics/equation-prime-width-diagnostic-2020.hwp) 3쪽과 [독립 인쇄본](../../pdf/equation-font-metrics/equation-prime-width-diagnostic-print-2020.pdf)을 대조했다.

## 수정 전후 대조

한컴 [2020](../../samples/issue7688/reference/equation-inline-2020.pdf)·[2024](../../pdf/issue7688/hancom-print/eq-01-2024.pdf) PDF를 96 DPI로 래스터화했다. 두 기준의 1쪽 PNG가 같다. 아래 값은 쪽 전체의 색상 경계 보정 전 2px 실루엣 일치율이다. 기호의 실제 표시는 별도로 확대해 확인했다. 큰 분수를 감싼 선은 기존 SVG 인쇄부터 한컴보다 옅게 보이고 일부 한글 획의 굵기도 다르다.

| 경로 | 수정 전 | 수정 후 | 확인한 내용 |
| --- | ---: | ---: | --- |
| 글꼴 공급 후 인쇄 미리보기와 PDF | 98.90% | 99.86% | SVG의 전용 문자 18개 → 0개. 두 경로의 출력 PNG가 같다. |
| 글꼴 미공급 시 인쇄 미리보기와 PDF | 99.86% | 99.86% | 수정 전후와 최종 공급본 모두 픽셀이 같다. |
| 글꼴 공급 후 Canvas2D 인쇄 | 99.10% | 99.93% | 화면에서 쓰던 별칭으로 기호를 그리고 화면 상태를 복원한다. |
| 같은 조건의 CanvasKit 인쇄 | 98.67% | 98.67% | 호환·기본 모드 모두 수정 전과 같다. |

[창과 PDF 측정](assets/issue7688-equation-print/print-windows.tsv) · [대표 문서의 한컴 대비 인쇄 결과](assets/issue7688-equation-print/print.tsv) · [수정 전후 브라우저 비교](assets/issue7688-equation-print/comparisons.tsv)

PDFium에서 [같은 쪽의 텍스트](assets/issue7688-equation-print/pdf-text.tsv)를 추출했다. 글꼴을 공급한 수정 전 PDF는 737자 중 12자가 사설 영역 문자였다. 등호와 더하기·빼기 기호는 추출되지 않았다. 수정 후에는 등호 2개, 더하기 1개, 빼기 2개, 백분율 6개가 나왔다. 공급·미공급 두 경로 모두 전체 747자의 SHA-256이 정상 대조본과 같다. SVG의 전용 문자 수와 PDF에 실제 기록된 문자 수는 따로 셌다.

### 내장 글꼴과 인용 문자

[수식 글꼴을 내장한 대조본](assets/issue7688-equation-print/embedded.tsv)은 글꼴을 함께 제공할 수 있는 경우도 검사한다.
[한컴 저장본](../../samples/hml/exambank_math_equations_min.hwpx)의 HANGUL 글꼴 목록에 `HyhwpEQ`를 추가하고 HWPX manifest와 BinData로 공개 시험용 TTF를 연결했다. 수식 글리프의 범위를 검사하기 위해 LastResortHE와 RHWPExactKerningSmoke를 사용했다. 전자는 해당 문자의 위치를 모두 포함하고 후자는 포함하지 않는다. 이 시험으로 실제 기호의 모양을 판정하지 않는다.

- 단독 선언과 대소문자만 바꾼 선언 모두 글리프 10자와 CSS가 함께 출력됐다. 범위가 부족하면 전용 문자는 0개였고 사용하지 않은 글꼴을 넣지 않았다.
- 두 글꼴을 `HyhwpEQ`와 `HYhwpEQ`로 선언하고 파일 순서를 바꾸면 첫 프로그램에 따라 위 결과가 바뀐다. 같은 쪽의 수식과 본문이 같은 CSS 이름을 공유하기 때문에 문서 순서로 정한 한 프로그램의 문자표를 확인한다.
- [본문 대조군](assets/issue7688-equation-print/embedded-body.tsv)은 수식을 빼고 글자 모양의 한글 글꼴을 두 번째 이름으로 지정했다. 첫 보완에서는 CSS 요청을 수식에서만 통일해 본문의 글꼴이 누락됐다. 최종 보완은 본문과 수식의 문자 수집 단계에서 이름을 통일한다. 이 실험은 동일한 CSS 이름에 서로 다른 파일을 선언한 경우만 다룬다.

[세 쪽의 수식 문자 수](assets/issue7688-equation-print/equation-controls.tsv)에서 작은따옴표가 3개·2개·1개로 복원됐고 미분 기호 27개·27개·0개는 유지됐다. [수정 전](assets/issue7688-equation-print/before-visual.tsv)과 [수정 후](assets/issue7688-equation-print/visual.tsv)를 비교하면, 3쪽의 작은따옴표는 한컴 인쇄의 기울어진 획보다 곧고 낮게 보인다. 이 쪽은 Native SVG와 WASM SVG 모두 99.21%에서 98.91%로 낮아졌다. 사용자에게 보이지 않던 문자를 복원했으며 글꼴에 따른 모양 차이는 남는다. 기준선과 크기를 바꾸지 않았고 Native Skia 직접 출력은 3쪽 모두 수정 전과 같다.

![한컴 인쇄와 SVG의 작은따옴표 비교](assets/issue7688-equation-print/quotes.png)

## 완료 조건별 근거

1. **입력과 실행 조건**. [입력·독립 PDF·글꼴 SHA-256](assets/issue7688-equation-print/sources.tsv)과 [실행 기록](assets/issue7688-equation-print/comparisons.tsv)에 문서와 캡처 조건을 보존했다. 화면과 인쇄는 각각 같은 프로필끼리 비교했다. Studio에서 파일을 새로 열고 편집하기 전에 측정했다. 문서 리비전과 리소스 세대는 각 세션의 값이다.
2. **내용과 배치**. [초기 트리와 글줄·표·셀 대조](../working/archives/task_m100_7688_stage1.md)와 [편집 뒤 부분 갱신](../pr/archives/pr_10195_review.md)을 확인했다. 이번에 문단·탭·표·그림·수식·그룹 도형 6종의 8쪽을 Native 직접 PNG, Native SVG, WASM SVG로 각각 대조했다. 세 경로 모두 각 쪽의 수정 전후 PNG가 동일하다. 표는 내보내기에서 3쪽을 확인했고, Studio 화면은 이슈에서 지정한 1쪽을 비교했다.
3. **실제 그리기**. [그림 자르기·도형·폼의 선행 화면](../pr/assets/issue_7688_renderer_backends/README.md)과 [글상자 대조](../pr/archives/pr_9814_review.md)에 이번 수식 확대 비교를 추가했다. 여섯 문서의 첫 쪽과 수식 글꼴 공급 대조를 합친 Studio 42건 중 41건은 수정 전후 픽셀이 같다. 달라진 한 건은 글꼴을 공급한 Canvas2D 인쇄의 2,676픽셀이다.
4. **확인 수준**. 실제 결함은 수식 기호와 인용 문자 누락, 본문 글꼴 누락이었다. 탭은 아래 실측에서 위치가 같았다. 원본 크기 정보가 부족한 그림의 자르기와 모든 변형 글꼴 조합은 코드 검토 단계의 우려로 남는다. 화면용 글꼴 등록과 독립 출력의 글꼴 포함 방식, 인쇄 시 편집 표시를 제외하는 동작은 의도된 차이다. 실물 프린터, Windows·macOS 및 실제 GPU 전수 검증은 수행하지 않았다.
5. **독립 인쇄와 렌더러 간 차이**. 아래에 각각의 판정을 분리했다. 기존 허용치와 정본은 변경하지 않았다.
6. **원인 보완과 재검증**. 인쇄 메트릭을 바꾸지 않고 실제 출력이 쓸 수 있는 글꼴에 따라 표시를 결정했다. 원본에서는 공급한 글꼴의 전용 문자만 남는 문제가 발생했고, 독립 창에 같은 글꼴을 넣은 대조본은 정상으로 보였다. 수정 후 미공급·공급·문서 내장·부분 인쇄·오류 뒤 화면 복원을 검사했다.

## 렌더러 간 차이의 판정

[엄격한 잉크 비교](assets/issue7688-equation-print/pair.tsv)는 [수정 전](assets/issue7688-equation-print/before-pair.tsv)과 같은 24쌍 중 16쌍이 통과했다. 아래 8쌍은 이전과 같이 허용치 0.20%를 넘는다. 이 비교는 차이를 보고하는 진단용이다.

- 탭 4쌍은 화면 0.23058%, 인쇄 0.23146%다. 인쇄 [19줄의 잉크 경계](assets/issue7688-equation-print/tab-lines.tsv)가 같고 [1·6·11·16번째 줄의 탭 뒤 시작점](assets/issue7688-equation-print/tab-stops.tsv)은 274·328·381·274px로 일치한다. [화면·인쇄 모두](assets/issue7688-equation-print/tab-summary.tsv) 상대 출력의 잉크에서 1px보다 멀리 떨어진 잉크가 없었다. 두 렌더러가 칠한 총 잉크 픽셀 수의 차이만으로도 허용치를 넘는다. 이 관측으로 탭 간격을 조정할 근거는 없다.
- 수식 4쌍은 화면 0.46329%가 유지됐다. 인쇄 차이는 5,228픽셀에서 4,131픽셀로 줄어 0.58684%에서 0.46371%가 됐다. 양쪽의 등호와 백분율은 보인다. [글꼴 추가 대조](assets/issue7688-equation-print/font-controls.tsv)에서 한컴바탕을 더 제공해도 결과는 같았다. CanvasKit이 로드한 로컬 글꼴은 1종으로 기록돼 한컴바탕까지 실제 사용했다고 판단하지 않았다.

표 1쪽은 [기본 공급](assets/issue7688-equation-print/print.tsv)에서 한컴 대비 CanvasKit 96.76%였다. 문서가 요청한 한컴 윤고딕 230을 추가 공급한 별도 대조에서 98.37%가 됐다. Canvas2D는 두 조건에서 모두 98.04%였다. 글꼴을 공급하기 전의 값도 보존했다.

## 재현 방법

2026-12-27 KST, Linux Chrome 159.0.8154.59, 화면 배율 100%, DPR 1, 96 DPI에서 실행했다. 비교 기준은 `389e022cf7713cb69ebc330321b79e7ed01a0bfd`, 최종 제품 소스는 `9e3be999b94b61ce26e210bb7e2c24a817d52661`이다. 별도 최적화 빌드에서 브라우저가 받은 WASM SHA-256은 기준 `a325e453b527b958db19240d137e7b1bc3042b2e1e6fa72df0687cd4572f98f7`, 수정 후 `cd95b1d1c521bc7bc8995d3b6f8c54f2cab87bf57fea9c35492cd39e0b3b965c`이다.

- [Studio 42건](assets/issue7688-equation-print/comparisons.tsv)은 기준과 최종 버전에서 각각 측정했다. `six`는 별도 호스트 글꼴이 없는 6종, `eq`는 HYHWPEQ.TTF 1.13을 호스트 공급자로 연결한 수식 1종이다. 요청한 CanvasKit이 준비되지 않고 Canvas2D로 전환되면 실제 그린 경로로 분류했다.
- [수정 전 브라우저 인쇄](assets/issue7688-equation-print/before-print.tsv)와 별도로, [인쇄 창과 PDF의 비교 실험](assets/issue7688-equation-print/print-windows.tsv)에서는 Canvas2D 보완을 포함한 Studio에서 기준 WASM을 읽힌 뒤 최종 빌드와 비교했다. 그 기준 인쇄 미리보기는 원래 devel의 미리보기와도 픽셀이 같다. 인쇄 창과 PDF 프레임에서 생성한 HTML을 Chrome의 PDF 인쇄로 확인했다.
- [수정 전 내보내기](assets/issue7688-equation-print/before-visual.tsv)의 WASM은 기준 버전이고, Native는 WASM 전용 변경을 반영한 `09353df9db`로 측정했다. Native 직접 PNG는 Skia를 사용하고 SVG 두 경로는 같은 브라우저로 래스터화했다. `backend` 열의 `native`, `native-svg`, `wasm` 값은 이 순서에 대응한다. 글꼴 목록은 실행에 제공한 파일을 기록하며 개별 글꼴의 사용 여부는 별도로 판정한다.

다음은 저장소 루트에서 최적화 WASM과 같은 패키지를 사용하는 Studio 개발 서버를 준비한 뒤 실행하는 회귀 검사다. `RHWP_EQUATION_TEST_FONT`는 로컬에서 보유한 1.13 파일로 지정한다. 지정하지 않아도 공개 글꼴과 미공급 검사가 실행된다.

```bash
export RHWP_SWEEP_TEST_WASM_PKG="$PWD/pkg"
node --test scripts/tests/equation-canvas-source-fallback.browser.mjs
(
  cd rhwp-studio
  node e2e/equation-host-glyph-replay.mjs --mode=headless
  node e2e/equation-source-font-issue9455.test.mjs --mode=headless
  node e2e/canvaskit-font-preparation-issue7688.test.mjs --mode=headless
  node e2e/print-pdf-issue3126.test.mjs --mode=headless
  node e2e/renderer-contract.test.mjs
)
```

수동 확인은 수식 글꼴을 호스트에서만 공급한 상태로 `eq-01.hwp`를 열어 1쪽의 수식 3개를 확인한다. 파일 메뉴에서 인쇄와 PDF 저장을 각각 실행한다. 미리보기, 인쇄 결과와 편집 화면에서 등호·백분율·덧셈·뺄셈을 읽을 수 있어야 한다. 글꼴 공급을 해제하고 다시 열어 같은 절차를 반복한다. 수식 글꼴을 브라우저 전체에 설치하면 인쇄 창에서도 직접 찾을 수 있어 원인을 구분하기 어렵다.
