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

1. **입력과 실행 조건**. [입력·독립 PDF·글꼴 SHA-256](assets/issue7688-equation-print/sources.tsv)과 [실행 기록](assets/issue7688-equation-print/comparisons.tsv)에 문서와 캡처 조건을 보존했다. 화면과 인쇄는 각각 같은 프로필끼리 비교했다. Canvas2D 화면은 편집기의 메트릭 세션을 따랐다. Canvas2D 인쇄와 SVG 내보내기는 `withPortableMetrics`에서 실행했고, 인쇄 후에는 기존 세션을 복원했다. Studio에서 파일을 새로 열고 편집하기 전에 측정했다. 문서 리비전과 리소스 세대는 각 세션의 값이다.
2. **내용과 배치**. [초기 트리와 글줄·표·셀 대조](../working/archives/task_m100_7688_stage1.md)와 [편집 뒤 부분 갱신](../pr/archives/pr_10195_review.md)을 확인했다. 이 두 자료는 선행 검증이다. 이번에 문단·탭·표·그림·수식·그룹 도형 6종의 8쪽을 Native 직접 PNG, Native SVG, WASM SVG로 각각 대조했다. 세 경로 모두 각 쪽의 수정 전후 PNG가 동일하다. 표는 내보내기에서 3쪽을 확인했고, Studio 화면은 이슈에서 지정한 1쪽을 비교했다.
3. **실제 그리기**. [그림 자르기·도형·폼의 선행 화면](../pr/assets/issue_7688_renderer_backends/README.md)과 [글상자 대조](../pr/archives/pr_9814_review.md)에 이번 수식 확대 비교를 추가했다. 여섯 문서의 첫 쪽과 수식 글꼴 공급 대조를 합친 Studio 42건 중 41건은 수정 전후 픽셀이 같다. 달라진 한 건은 글꼴을 공급한 Canvas2D 인쇄의 2,676픽셀이다.
4. **확인 수준**. 기준 버전에서 수식 기호와 인용 문자 누락을 확인했다. 첫 보완에서 생긴 본문 글꼴 누락은 최종 보완에서 해소했다. 탭은 아래 실측에서 위치가 같았다. 원본 크기 정보가 부족한 그림의 자르기와 모든 변형 글꼴 조합은 코드 검토 단계의 우려로 남는다. 화면용 글꼴 등록과 독립 출력의 글꼴 포함 방식, 인쇄 시 편집 표시를 제외하는 동작은 의도된 차이다. 실물 프린터, Windows·macOS 및 실제 GPU 전수 검증은 수행하지 않았다.
5. **독립 인쇄와 렌더러 간 차이**. 아래에 각각의 판정을 분리했다. 기존 허용치와 정본은 변경하지 않았다.
6. **원인 보완과 재검증**. 인쇄 메트릭을 바꾸지 않고 실제 출력이 쓸 수 있는 글꼴에 따라 표시를 결정했다. 원본에서는 공급한 글꼴의 전용 문자만 남는 문제가 발생했고, 독립 창에 같은 글꼴을 넣은 대조본은 정상으로 보였다. 수정 후 미공급·공급·문서 내장·부분 인쇄·오류 뒤 화면 복원을 검사했다.

## 렌더러 간 차이의 판정

[엄격한 잉크 비교](assets/issue7688-equation-print/pair.tsv)는 [수정 전](assets/issue7688-equation-print/before-pair.tsv)과 같은 24쌍 중 16쌍이 통과했다. 아래 8쌍은 이전과 같이 허용치 0.20%를 넘는다. 이 비교는 차이를 보고하는 진단용이다.

- 탭 4쌍은 화면 0.23058%, 인쇄 0.23146%다. 인쇄 [19줄의 잉크 경계](assets/issue7688-equation-print/tab-lines.tsv)가 같고 [1·6·11·16번째 줄의 탭 뒤 시작점](assets/issue7688-equation-print/tab-stops.tsv)은 274·328·381·274px로 일치한다. [화면·인쇄 모두](assets/issue7688-equation-print/tab-summary.tsv) 상대 출력의 잉크에서 1px보다 멀리 떨어진 잉크가 없었다. 두 렌더러가 칠한 총 잉크 픽셀 수의 차이만으로도 허용치를 넘는다. 이 관측으로 탭 간격을 조정할 근거는 없다.
- 수식 4쌍은 화면 0.46329%가 유지됐다. 인쇄 차이는 5,228픽셀에서 4,131픽셀로 줄어 0.58684%에서 0.46371%가 됐다. 양쪽의 등호와 백분율은 보인다. [글꼴 추가 대조](assets/issue7688-equation-print/font-controls.tsv)에서 한컴바탕을 더 제공해도 결과는 같았다. CanvasKit이 로드한 로컬 글꼴은 1종으로 기록돼 한컴바탕까지 실제 사용했다고 판단하지 않았다.

표 1쪽은 [기본 공급](assets/issue7688-equation-print/print.tsv)에서 한컴 대비 CanvasKit 96.76%였다. 문서가 요청한 한컴 윤고딕 230을 추가 공급한 별도 대조에서 98.37%가 됐다. Canvas2D는 두 조건에서 모두 98.04%였다. 글꼴을 공급하기 전의 값도 보존했다.

## #10901을 반영한 뒤의 검증

[통합 PR #10901](https://github.com/edwardkim/rhwp/pull/10901)이 바꾼 표 배치와 글자 효과를 포함해 비교를 반복했다. 기준은 `devel`의 `ca070aaf74a2d591e860f52517308f9d2e35627d`, 보완본은 `e1e48543fc626fedb3cee4a57fb7d36b20a57376`이다. 두 버전을 따로 빌드했다. Chrome에서 실제로 읽은 최적화 WASM의 SHA-256은 각각 `66f8a6986076d6595a271655f82296a97944dcfa31d2e03905c2f76792af1762`, `60ccf55fd447cbb54327e205fdfc1f87494288cad3d3944709008eec17345e22`이다.

- 같은 요청 프로필·렌더러별로 대조한 **Studio 42쌍**과 미리보기·PDF 4쌍은 앞에서 기록한 수정 전후의 PNG 해시를 각각 재현했다. CanvasKit을 요청했다가 Canvas2D로 전환된 경우도 원래 요청별로 집계했다. 추출한 PDF 텍스트의 해시도 일치했다. 기준에서 내장 글꼴 이름의 대소문자만 바꾸면 전용 문자 10개가 CSS 없이 나왔다. 보완본에서는 10개와 내장 CSS가 함께 나왔다.
- [수정 전](assets/issue7688-equation-print/before-visual.tsv)과 [수정 후](assets/issue7688-equation-print/visual.tsv)의 대표 6종과 작은따옴표 대조본 11쪽도 Native 직접 출력·Native SVG·WASM SVG의 쪽별 결과를 각각 재현했다.
- 수식 대조에서 `a==b`와 `x^==`는 `≡`를 사용했다. 인용한 `"=="`는 그대로였고 `a!=b`와 `a=b`의 연산자도 바뀌지 않았다.

Native 실행 파일의 SHA-256은 기준 `4d17f72f4cdc1f8c55b36eb1a6780d89380d39737e684f2be9501ad81877f731`, 보완본 `6edb720b92daf2dc3fcf9eab61f5f468f8d5656bf661180bed8f7a0ce00a2df5`이다. 두 파일 모두 `release-test` 프로필에 `native-skia`를 적용했다.

### 직접 PNG 출력

[주간업무계획과 보고서의 원본·독립 PDF](../pr/assets/integration_10838_10875_20261226/documents.tsv)로 양각 제목과 동치 기호를 확인했다. 이 두 문서와 수식 두 문서를 `scripts/visual_sweep.py --silhouette-only --dpi 96`으로 검사했다. 보고서에는 [2024 글꼴 환경](../pr/assets/integration_10838_10875_20261226/environments/fin-resolved.json)과 호환 모드 2024를, 나머지는 2022를 적용했다.

| 문서 | 쪽수 | Native 최저 | WASM 최저 | 확인한 부분 |
| --- | ---: | ---: | ---: | --- |
| 주간업무계획 | 21 | 99.17% | 99.17% | 양각 제목이 있는 1쪽은 99.61%·99.56% |
| 최종 보고서 | 111 | 99.38% | 99.38% | 동치 기호가 있는 33쪽은 99.54%·99.72% |
| 수식 원본 | 1 | 100.00% | 100.00% | 직접 PNG와 Studio 인쇄 창은 별도 측정 |
| 작은따옴표·미분 기호 | 3 | 99.96% | 99.99% | 단독 SVG의 기호 복원과 구분 |

[전쪽 결과](assets/issue7688-equation-print/direct-png.tsv)에는 이전 #10901의 기록과 이번 기준·보완본의 수치를 구분했다. 이번 두 빌드 사이에서는 272행 모두 점수와 PNG가 같았다. 직접 PNG가 같아도 인쇄 창이 별도로 불러오는 SVG에서 기호가 사라질 수 있으므로 파일 메뉴 인쇄를 따로 검증했다.

로컬 글꼴 묶음 네 곳을 `hancom-windows-font`, `office2024-ttf-v5.2`, `rhwp-htf-v4`, `rhwp-common` 순서로 조회했다. 공급 매니페스트의 제외 목록과 중복 해시를 제거하고 일반판과 `-small.otf`가 함께 있으면 소형판을 사용했다. 두 판을 함께 공급한 첫 시도는 브라우저의 윤곽 등록 용량을 넘었다. 정렬한 공급 목록의 SHA-256은 `1ab007f6efe403bf19fbfee259222643a4ddb15927eb3a200493457f415733eb`이다. 같은 순서로 Native에 1,039개, WASM에는 32 MiB를 넘는 `FZSong_Super.TTF`를 제외한 1,038개를 공급했다. [브라우저에 등록된 39개 원본 글꼴의 순서·해시](assets/issue7688-equation-print/direct-web-fonts.tsv)는 두 빌드에서 같았다. 글꼴 파일과 사용자별 절대 경로는 포함하지 않았다.

### 회귀와 빌드

- Studio 전체 3,082건, 브라우저 검사 9종, 별도 WASM 수식 대체 검사, 타입 검사와 배포 빌드가 통과했다.
- Native Skia 라이브러리 4,038건과 CI 통합 모듈 21개의 221건이 통과했다. 기존 라이브러리 제외 검사 11건은 통과 수에 포함하지 않았다. 수식·그림 자르기·화살표·글자 효과 집중 검사 15건도 별도로 통과했다.
- Rust 서식, 테스트 목록, 기본·WASM·workspace 전체 타깃 Clippy와 workspace 빌드가 통과했다.
- 최소 글꼴 환경에서 `cargo nextest run --locked --cargo-profile release-test --tests --test-threads 7 --no-fail-fast`로 실행한 55개 바이너리의 검사 16,187건이 모두 통과했다. 실행에서 제외된 43건은 별도다. 설치된 nextest 0.9.137이 권장 버전 0.9.140과 달라 실행 시간 관측용 JUnit의 `report-skipped` 키를 무시한다는 경고가 있었다. 이번 실행은 기본 프로필을 사용했다.
- Fontconfig에 저장소의 `ttfs/opensource`만 노출했다. NotoSansKR의 ExtraLight·Regular, NotoSansSymbols2 Regular, RHWPOldHangul Regular, RHWPPublicBatang Regular를 확인했다. 최초 회귀는 도중에 종료됐다. 그 과정에서 #6757의 PDF 검사가 공개 웹폰트를 받지 못한 원인을 확인했다. 격리 환경의 `/etc/resolv.conf`가 참조하는 WSL 설정 파일을 읽기 전용으로 연결한 뒤 빈 캐시에서 같은 검사가 통과했다. 사용자 글꼴과 시스템 글꼴은 계속 격리했다. 전체 회귀에서도 해당 검사가 통과했다.

## 재현 방법

2026-12-27 KST, Linux Chrome 159.0.8154.59, 화면 배율 100%, DPR 1, 96 DPI에서 실행했다. 최초 비교 기준은 `389e022cf7713cb69ebc330321b79e7ed01a0bfd`, 최초 대조의 보완 소스는 `9e3be999b94b61ce26e210bb7e2c24a817d52661`이다. 별도 최적화 빌드에서 브라우저가 받은 WASM SHA-256은 기준 `a325e453b527b958db19240d137e7b1bc3042b2e1e6fa72df0687cd4572f98f7`, 수정 후 `cd95b1d1c521bc7bc8995d3b6f8c54f2cab87bf57fea9c35492cd39e0b3b965c`이다.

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

## #10912와 #10913을 포함한 제출 검증

기준 `69efa5927189d0601b3902212e0664fe220eaad8`와 보완본 `8952315c6e8e01ab9a49f328b46cde1c2806db32`에서 다시 빌드했다. [입력·출력·보호 문서 전쪽 대조](../pr/assets/issue_7688_equation_print/README.md)에 해시와 검증 조건을 기록했다.

- 대표 11쪽의 Native PNG·Native SVG·WASM SVG 33건과 Studio 비교 결과가 앞선 판독과 일치했다. 그림·표·줄 구성, 표의 셀 분할, 이어받은 쪽의 홀짝 처리와 양각·동치 기호를 포함한 직접 PNG 958건도 최신 기준과 비교했다. 쪽 누락과 PNG 차이는 없었다.
- 최소 글꼴 환경으로 실행한 Rust 전체 회귀에서 16,271건이 통과했고 43건이 기본 설정으로 제외됐다. Native Skia 공식 검사 4,262건(라이브러리 4,039건과 통합 모듈 21개 223건)이 통과했고 11건은 무시됐다. 별도 집중 검사 27건도 통과했다. Rust 서식, 테스트 목록, 기본·WASM·workspace 전체 타깃 Clippy와 workspace 빌드를 확인했다. 중단된 검증은 같은 소스에서 재개해 최종 완료 결과로 집계했다.
- Studio의 자동 저장 검사 1건이 첫 실행에서 실패했다. 소스 변경 없이 해당 테스트 파일 5회와 전체 3,086건을 두 차례 다시 실행해 모두 통과했다. TypeScript와 배포 빌드, 브라우저 9종, 별도 수식 대체 검사 및 웹폰트 검사 19건도 통과했다.
- 공개 웹폰트 공통 검사 8건이 통과했다. 별도 보호 검증에서 5,264행의 점수와 PNG가 모두 최신 기준과 같았다. 공식 하한 미달 616행과 농업직업교육 보고서의 대체 글꼴은 메인테이너가 두 버전의 쪽별 동일성을 조건으로 이번 제출에 한해 수용했다. 공식 하한과 검사 기준은 유지했다.
