# 빈 버전 HYhwpEQ 점열·집합 기호의 문자 배치와 글꼴 대체

## 재현

한컴 2020 11.0.0.9172에서 전처리 없이 Hancom PDF 한 장에 한 쪽으로 인쇄한 [영수증](print-receipts.json)과 [두 입력의 영수증 검사](audit.json)를 첨부했다. 두 합성 HWPX를 2022 조판 모드로 열고 **편집 없이 1쪽**을 비교한다.

- [고정 폭 HWPX](legacy-hy-commands.hwpx)와 [기준 PDF](legacy-hy-commands-2020.pdf)의 C01~04는 9pt 숫자 43과 50 사이에 CDOTS, LDOTS, CAP, CUP이 있다. C05~08은 기호 양옆에 더하기를 붙였다. 선언 폭은 모두 15,629 HU다. C09~12는 같은 이름의 현대식 명령을 대조하도록 Equation Version 60을 명시했다.
- [여러 폭 HWPX](legacy-hy-slots.hwpx)와 [기준 PDF](legacy-hy-slots-2020.pdf)는 2,925~11,600 HU에 9pt와 12pt를 섞었다. C09~12에서는 피연산자를 123과 456으로 바꿨다.
- 구형 식은 글꼴을 HYhwpEQ로 지정하고 version 속성값을 빈 문자열로 저장했다. HWPX에서 이 속성을 생략하면 현대식 기본 버전이 적용된다.
- [현대식 수식](../../../../../samples/issue10077/10077-equations.hwpx)과 [기준 PDF](../../../../../pdf/issue10077/10077-equations-2020.pdf), [구형 그룹·연산자](../../legacy_literal_operator_plane_20261025/inputs/legacy-group-operator-boundaries.hwpx)와 [기준 PDF](../../../../../pdf/legacy-literal-operator-plane/legacy-group-operator-boundaries-2020.pdf)도 각각 1쪽 전체를 비교했다.

## 원인과 검증 기준

1. 구형 글줄에서 네 명령이 일반 기호의 가운데 정렬 상자로 바뀌면 수식 전체가 저장된 폭을 쓰지 못했다. 두 PDF의 Type3 글꼴에서 숫자의 전진은 500, 네 명령의 전진은 1,000이다. UPM은 1,000이다. 구형 좌표 평면에서 전각 명령 하나에 4.5단위를 주고 피연산자와 함께 선언 폭에 배치한다.
2. [원점만 수정한 앞선 비교](https://github.com/seo-rii/rhwp/blob/dd020ffd05695113e6a36ca6643767858f42bedd/mydocs/pr/assets/issue_536/review-20261228-followup/oldeq/glyphs.tsv)에서는 일반 대체 글꼴 때문에 C03·04의 교집합과 합집합이 8×8px까지 작아졌고 C02·10의 가로 점열이 인쇄본보다 2~4px 낮았다. 두 인쇄본에서 20번 글리프 스트림의 점열 중심은 기준선 위 350, 지름은 120이다. 21·22번의 교집합과 합집합은 폭 790, 높이 910, 세로획 폭 55다. 원본 글꼴의 윤곽이나 바이트를 복제하지 않고 이 메트릭으로 원과 반원을 구성했다.
3. 가로 위치는 `legacy_coordinate_plane::place_plan`이 확정한다. 숫자와 LDOTS·CAP·CUP의 원점은 `GlyphRun.positions`에, CDOTS의 원점은 `LayoutBox.x`에 기록한다. 수식의 선언 폭은 논리 전진에만 쓰인다. `GlyphRun::legacy_symbol_ink`가 실제 글자 크기와 기준선을 사용해 만든 도형을 Native Skia, Canvas2D, SVG가 함께 쓴다. CDOTS는 기존 수학 기호로 그린다.
4. 원본 글꼴을 직접 설치하지 않은 조건에서 [공급 글꼴과 해시](fonts.tsv)를 기록했다. 원본 글꼴이 해당 문자를 가지고 있으면 이를 우선 사용한다. 세 문자의 지원 여부는 적재된 글꼴의 cmap에서 확인한다. 공개 바탕 글꼴을 구형 수식 글꼴 이름으로 등록한 Chromium 대조에서 [15자를 모두 원 문자로 그렸다](wasm-source-coverage.tsv). 이 대조는 글꼴 선택만 검증한다.

## 회귀 검사

`tests/cases/issue_10077_legacy_hy_symbols.rs`의 두 검사를 Rust 1.93.1의 `rustc --test`로 컴파일해 Native CLI의 `wasm-api,native-skia,native-webfont-download` 빌드와 연결했다. devel과 수식 렌더러 및 문서 모델이 같은 `03263fb63ca`에서 CDOTS·LDOTS 모두 일반 기호 상자여서 두 검사 모두 실패했다. 이 대조 빌드는 devel에서 HWP 본문 파서만 달라진 빌드다. 검사는 문단과 수식 개체를 직접 구성한다. `9bee61faac2`에서는 두 검사 모두 통과했다.

## 전쪽 검증

2026-12-30에 devel `c0fc8c6cfe8`과 후보 `9bee61faac2`를 대조했다. [후보 CI WASM](https://github.com/seo-rii/rhwp/actions/runs/52683532010)을 사용했다. PDFium 96 DPI로 원본과 독립 인쇄본의 잉크를 양방향 2px 이내에서 비교했다. 색상 경계를 보정하기 전 일치율이다. 모든 입력은 1쪽이고 제외 영역은 없다. [전체 점수](scores.tsv), [실행 파일과 입력·출력 해시](artifacts.tsv), [픽셀이 바뀐 영역](changes.tsv)을 확인할 수 있다.

| 1쪽 전체 | Native 전 | Native 후 | WASM 전 | WASM 후 |
|---|---|---|---|---|
| 고정 폭 | [63.09%](commands-before-native.tsv) | [99.59%](commands-after-native.tsv) | [64.72%](commands-before-wasm.tsv) | [98.62%](commands-after-wasm.tsv) |
| 여러 폭 | [67.60%](slots-before-native.tsv) | [99.61%](slots-after-native.tsv) | [67.90%](slots-before-wasm.tsv) | [98.25%](slots-after-wasm.tsv) |
| 현대식 #10077 | [97.81%](modern-before-native.tsv) | [97.81%](modern-after-native.tsv) | [98.52%](modern-before-wasm.tsv) | [98.52%](modern-after-wasm.tsv) |
| 구형 그룹·연산자 | [99.83%](group-before-native.tsv) | [99.83%](group-after-native.tsv) | [97.71%](group-before-wasm.tsv) | [97.71%](group-after-wasm.tsv) |

`scripts/visual_sweep.py --silhouette-only --rasterizer png --compat 2022 --dpi 96 --page-workers 1`에 각 문서의 `--hwp`, `--key`, `--pdf`, `--rhwp-bin`, `--out`을 지정했다. 설치 글꼴을 제외하고 `scripts/visual_sweep_native_webfonts.py`가 준비한 웹 글꼴과 글꼴 환경을 사용했다. WASM 검사에는 해당 빌드의 `--wasm-pkg`를 추가했다.

실제 WASM SVG에서 구형 20개 식의 [124자 원점](origins.tsv)을 독립 인쇄본과 대조했다. 최대 오차는 가로 0.54px, 세로 1.21px다. 도형으로 그린 15개 문자는 경계 상자의 가운데에서 해당 명령의 수평 중심 거리를 뺀 값을 원점으로 보고 같은 행 숫자의 기준선을 사용했다. [도형의 크기와 기준선 대비 중심](ink.tsv)은 실제 글자 크기로 나눈 값이다. [기호별 잉크 범위](glyphs.tsv)에는 옆 숫자와 분리할 수 있는 고정 폭 C01~08과 여러 폭 C09~12를 담았다. [행별 미일치 픽셀](regions.tsv)과 [두 대조 문서의 전체 SVG·렌더 트리 해시](wasm-control-hashes.tsv)도 함께 확인했다.

고정 폭 C03에서 왼쪽에 몰렸던 수식이 인쇄본과 같은 가로 범위(123~290px)를 차지한다. C03·04의 교집합과 합집합은 Native와 WASM 모두 인쇄본과 같은 10×11px와 10×12px가 됐다. 더하기를 넣은 C05~08에서도 양쪽 숫자와 기호가 분리된다. 고정 폭 C02(9pt)와 여러 폭 C10(12pt)의 LDOTS는 두 출력 모두 인쇄본보다 1px 높다. 고정 폭 C05의 CDOTS는 인쇄본보다 1px 좁고, 대체 글꼴의 숫자 획 굵기에도 차이가 남아 있다.

고정 폭의 현대식 C09~12와 별도 대조 문서 두 건에서 수정 전후 RGB 차이는 각 출력 경로에서 0픽셀이다. 대조 문서 중 현대식 Native 97.81%와 구형 그룹 WASM 97.71%는 기존과 동일하며 98%에 미달한다. 이번에 수정한 두 입력의 최저값은 여러 폭 WASM 1쪽의 98.25%다.

아래 확대 그림에서 각 번호는 위에서부터 인쇄본, 수정 전 Native, 수정 후 Native, 수정 전 WASM, 수정 후 WASM 순서다. 확대 영역은 판독용이며 위의 일치율은 모두 전쪽에서 측정했다.

| 대조 | 숫자 사이 | 두 번째 조건 |
|---|---|---|
| 고정 폭 | [C01~04](commands-1.png) | [더하기 사이 C05~08](commands-2.png) |
| 여러 폭 | [C01~04](slots-1.png) | [12pt C09~12](slots-3.png) |

| 전쪽 비교 그림 | Native | WASM |
|---|---|---|
| 고정 폭 | [검토 그림](commands-native-review.png) | [검토 그림](commands-wasm-review.png) |
| 여러 폭 | [검토 그림](slots-native-review.png) | [검토 그림](slots-wasm-review.png) |
| 현대식 #10077 | [출력](modern-native.png) | [출력](modern-wasm.png) |
| 구형 그룹·연산자 | [출력](group-native.png) | [출력](group-wasm.png) |
