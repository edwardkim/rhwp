# 문자표와 사용자 정의 글머리표의 표시 근거

2026-12-21~22 KST · [#7153](https://github.com/edwardkim/rhwp/issues/7153) · 비교 기준 `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d`

## 무엇을 확인했는가

- 제보 문서와 한컴 2020 PDF의 SHA-256은 이슈 본문에 기록된 값과 모두 일치했다. 제보 원본·인쇄본과 한컴 편집 화면 캡처는 로컬에만 보관한다.
- Windows의 한컴 2020에서 원본을 읽기 전용으로 열었다. 화면에서 U+F06C 세 개는 선언 글꼴이 서로 달라도 같은 크기의 원이고, 20pt에서는 더 크다. U+F09F는 더 작은 원, U+F0A0는 네모다. 일반 문자 U+25CF와 U+26AB는 크기가 다르다. 화면 캡처로 편집기가 사용하는 내부 글꼴 이름까지 특정할 수는 없다.
- 독립 PDF에서는 Wingdings-Regular의 글리프 상자와 전진을 확인했다. 아래 값은 1em을 2,048로 잡은 원본 좌표다. 전진은 내장 글꼴의 hmtx를 읽었다. PDF의 정수 단위 /W와 구분했다. 원은 인쇄 글리프의 경계 상자에 맞춘 타원으로 그리며, 원래 글꼴의 곡선 제어점을 복제하지 않는다.

| 원문 | 윤곽 | 전진 | 왼쪽·아래 | 오른쪽·위 | 독립 인쇄 근거 |
|---|---|---:|---|---|---|
| U+F06C | 큰 원 | 1,529 | 173, 148 | 1,358, 1,332 | 제보본 1쪽 CID 4 |
| U+F09F | 중간 원 | 937 | 173, 444 | 765, 1,036 | 제보본 1쪽 CID 5 |
| U+F09E | 작은 원 | 641 | 173, 592 | 469, 888 | [민원 서식](../../../../pdf/2912695_civil_petition_form-2020.pdf) 1쪽 CID 3 |
| U+F0A0 | 작은 정사각형 | 641 | 173, 592 | 469, 888 | 제보본 1쪽 CID 6과 [synam](../../../../pdf/synam-001-hwp-2020.pdf) CID 3 |

작은 두 기호는 경계와 전진이 같아도 윤곽의 점이 각각 12개와 4개다. 제보 원본의 96 DPI 실루엣은 기준 빌드와 수정본이 모두 100.00%다. 2px 허용 범위 안에서도 원과 네모의 차이가 생기므로 기호별 출력 명령, 색, 장평과 원문 보존을 별도로 검사했다.

## 공개 대조본

[입력 HWPX](../../../../samples/issue7153/symbol-styles.hwpx)는 공개 표본 `samples/issue8680/wingdings_pua_symbols.hwpx`의 구조를 이용해 만든 시험 문서다. 실제 [한컴 2020 PDF](../../../../pdf/issue7153/symbol-styles-2020.pdf)는 한컴 2020 11.0.0.9172에서 Hancom PDF 프린터로 한 면씩 인쇄했다. 공개 원본과 독립 편집본의 [인쇄 영수증](print-receipts.json)에서 전처리가 없었음을 확인했다. 두 문서는 앞서 PDF로 저장한 자료와 96·288 DPI 모두 0픽셀 차이였다. 원고 편집 화면과 제보자가 제공한 인쇄본을 각각 따로 확인했다.

- 첫 두 줄에 A~E 사이의 원문 기호 4개를 넣고 일반 가운뎃점·검은 원 두 종류를 이어 썼다. 첫 줄은 15pt, 장평 80%, 빨강이고 다음 줄은 18pt, 장평 125%, 파랑이다.
- 세 번째 줄은 옛한글 첫가끝 세 자모 뒤에 작은 네모와 원을 둔다. 마지막 네 줄은 위 네 기호를 글머리표로 지정하고 본문과 다른 글자 모양을 사용한다.
- 같은 입력을 한컴 2020에서 HWP와 HWPX로 각각 다시 저장했다. 한컴이 다시 저장한 두 파일은 원문과 분리해 판정했다. HWP 인쇄에는 서비스의 스크립트 비활성화가 적용됐다. 두 형식 모두 공개 원본과 96·288 DPI에서 동일한 픽셀을 확인했다.

## 옛한글과 구형 문자 경계

HWP 3의 0xF06C·0xF09E·0xF0A0는 기존 조합형 해독기에서 각각 U+8918·U+F9CA·U+F9CB에 대응한다. 0x3441·0x343B는 KS 완성형 기호 좌표로 각각 ■·○가 된다. 조합형 0xD3C5와 한양 PUA U+F53A는 모두 ᄒ·ᆞ·ᆫ으로 풀린다. HWP 3은 해당 버전에서 먼저 해독하고, 문자표 도형은 해독한 문서의 검증된 유니코드 기호에만 적용한다. 일반 ■·○에 문자표 기호의 메트릭을 씌우지 않는다.

별도 대조본에서 같은 줄에 U+F53A와 U+F0A0를 붙이면 한컴 2020이 글자를 보존하면서 일부 기호를 공백으로 출력했다. 옛한글을 첫가끝 자모로 입력하면 두 기호가 보인다. rhwp는 옛한글이 있다는 이유로 인접 기호를 지우지 않는다. 원문 한 글자가 여러 자모로 표시되고, 다시 한 글리프로 그려질 때에도 기호의 위치를 자모 수에 맞춰 추적한다. 한컴 2020의 공백 출력까지 일치한다고 해석하지 않는다.

## 출력과 저장 검증

기호 변경 `ea0a57c0c5`에 최신 기준과 앵커 줄 보완을 반영한 제품 소스는 `cbea59819343de0e217e3df5c034aa6af4cd8d51`이다. Native Skia와 Chrome 159의 최적화된 웹 WASM에서 각각 전쪽을 측정했다. `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`의 PDFium 기준, 색상 경계 보정 전 2px 실루엣 일치율이며 엄격한 픽셀 동일성은 따로 SHA-256으로 판별했다. [Native 원본 TSV](native.tsv) · [브라우저 Canvas2D 원본 TSV](wasm.tsv) · [쪽별 비교](pages.tsv)

| 1쪽짜리 시험 입력 | 수정 전 Native | 수정 후 Native | 수정 전 WASM | 수정 후 WASM |
|---|---:|---:|---:|---:|
| 공개 HWPX | 94.02% | 100.00% | 93.99% | 100.00% |
| 한컴의 HWP·HWPX 재저장본 각각 | 94.02% | 100.00% | 93.99% | 100.00% |
| 세 번째 줄에 한양 U+F53A와 인접 기호를 추가한 한컴 HWP·HWPX 각각 | 92.72% | 98.06% | 92.70% | 98.06% |

![좌상 한컴 PDF, 우상 수정 전 Native, 좌하 수정 후 Native, 우하 수정 후 WASM](controls-four.png)

위쪽은 한컴 PDF와 수정 전 Native, 아래쪽은 수정 후 Native와 WASM이다. 두 번째 글머리표가 가운뎃점에서 네모로 바뀌고 첫 번째 원과 폭이 같아졌다. 본문의 작은 원·네모와 글머리표가 같은 프로그램을 쓴다. 세 번째 줄의 두 기호도 별개다.

![공개 표본을 함초롬바탕으로 그린 CanvasKit 수정 전과 후](canvaskit.png)

CanvasKit의 왼쪽은 기준 커밋, 오른쪽은 수정 후다. 두 쪽 모두 같은 함초롬바탕을 준비했다. 왼쪽에서 본문 C와 D 사이의 검은 원이 D와 맞닿고, 두 번째 머리 기호가 원으로 보인다. 오른쪽에서는 본문·머리 기호가 구별되고 원의 크기와 뒤 글자 사이 간격이 달라졌다.

### 글꼴과 그리기 경로

- 전쪽 대조에서 추가 공급한 파일은 `HANBatang.ttf`(`c5d54476…`), `HANDotum.ttf`(`1d043790…`)다. 제보 원본과 한양 PUA 혼합 대조본에서 `wingding.ttf`(`9bcd6064…`)를 추가 공급해도 각 문서의 Native와 WASM PNG는 공급 전과 바이트 단위로 같았다. 공급 파일을 배포물에 추가하지 않는다.
- SVG·Canvas2D와 Native는 공통 기호의 윤곽을 그린다. CanvasKit은 같은 도형 정보를 받은 위치에만 글꼴 대신 경로를 그린다. 문단 전체를 Wingdings로 바꾸지 않는다. 이전 동작을 포함해 타원·네모·고리·테두리·마름모의 다섯 경로를 Chrome 소프트웨어 CanvasKit에서 확인했다. 세로쓰기와 글자 겹치기의 별도 그리기 경로는 이번 추가 대상에서 제외했다.
- Chrome에 Wingdings를 FontFace로 추가하고 CanvasKit에도 직접 등록해 성공을 확인했다. 브라우저에서 공개 표본, 한양 PUA 혼합본 두 형식, 제보본, 순서 대조본의 기호 14·16·16·6·25개가 각각 그려졌다. Wingdings 등록 전후 각 경로의 SVG 문자열과 2배율 Canvas2D·CanvasKit 캡처는 각각 같았다. 이 대조는 동일 경로 내 공급 차이를 검사한다.
- 일반 U+25CF·U+26AB에는 기호 프로그램을 적용하지 않는다. 함초롬바탕을 등록한 CanvasKit에서 두 원의 크기가 다르다. 글꼴 준비 검사를 우회해 기본 Noto Sans KR·D2Coding만 준 최소 실험에서는 U+26AB가 빈 네모로 보이고, Noto Sans Symbols2를 명시적인 기호 대체 글꼴로 주면 큰 원이 된다. Studio에서 필수 글꼴을 확보하지 못하면 CanvasKit 준비 단계가 이를 보고한다. 이 시험은 원래 글꼴의 부재가 일반 문자의 모양에 미치는 영향을 보여준다.
- 브라우저에서 위 다섯 문서의 본문에 Z를 삽입하고 HWP·HWPX로 각각 두 번 저장해 다시 열었다. 총 20회에서 편집 직후와 문단 텍스트가 같고 기호의 윤곽 정보가 유지됐다. Rust 회귀에서는 매회 편집한 공개 표본의 본문과 글머리표 네 원문 코드를 문서 모델에서 직접 대조한다.

### 재현 방법

저장소 루트에서 `RHWP_BIN`은 native-skia CLI, `FONT_DIR`은 위 글꼴 폴더로 지정한다. 새 웹 WASM은 `scripts/wasm-pack-locked.sh --target web --out-dir pkg`로 만든다. 다음 명령은 공개 표본과 독립 한컴 PDF를 두 경로에서 각각 검사한다.

```bash
common=(--silhouette-only --compat 2022 --dpi 96 --key styles
  --hwp samples/issue7153/symbol-styles.hwpx --pdf pdf/issue7153/symbol-styles-2020.pdf
  --rhwp-bin "$RHWP_BIN" --font-path "$FONT_DIR")
python3 scripts/visual_sweep.py "${common[@]}" --out output/issue7153/native
python3 scripts/visual_sweep.py "${common[@]}" --wasm-pkg "$PWD/pkg" --out output/issue7153/wasm
```

## 기존 문서의 전쪽 비교

각 렌더러에서 여섯 문서 109쪽 중 HWPX 3쪽이 개선됐고 다른 108쪽은 점수가 같았다. PNG가 달라진 쪽은 각각 9쪽이다. 2px 실루엣 점수가 같아도 픽셀은 달라질 수 있다. 다음 표는 보완 뒤의 최저값이다.

| 비교표 키 | 입력 | 쪽 수 | Native 최저 | WASM 최저 | PNG 변경 쪽 |
|---|---|---:|---:|---:|---|
| 로컬 원본 | 이슈의 문자표 제보본 | 1 | 100.00% | 100.00% | 1 |
| petition | `samples/issue6032/2912695_civil_petition_form.hwp` | 2 | 99.83% | 99.87% | 1 |
| synam | `samples/synam-001.hwp` | 35 | 99.10% | 98.90% | 14–16 |
| old | `samples/pua-test.hwp` | 1 | 99.76% | 99.76% | 1 |
| bullet | `samples/pr-1674.hwp` | 35 | 98.40% | 98.53% | 11 |
| bulletx | `samples/hwpx/pr-1674.hwpx` | 35 | 98.52% | 98.35% | 3, 11 |

[쪽별 비교](pages.tsv)의 `styles-input`은 공개 입력, `styles`와 `stylesh`는 한컴에서 재저장한 HWPX와 HWP다. `matrix`와 `matrixh`는 U+F53A를 추가한 두 형식이다. 제보자 로컬 문서의 두 행을 제외했다. 나머지 독립 기준은 순서대로 `pdf/2912695_civil_petition_form-2020.pdf`, `pdf/synam-001-hwp-2020.pdf`, `samples/pua-test.pdf`, `pdf/pr-1674-hwp-2020.pdf`, `pdf/hwpx/pr-1674-hwpx-2020.pdf`다.

### 표의 마지막 조각과 제목 사이의 저장 줄

두 형식의 11쪽은 U+F06C의 윤곽이 달라졌다. HWPX 3쪽에는 대상 기호가 없다. [#1686](https://github.com/edwardkim/rhwp/issues/1686)과 [#1722](https://github.com/edwardkim/rhwp/pull/1722)가 정한 표의 순서와 쪽수를 유지하면서 [저장 줄 점유](../../../../src/renderer/typeset/controls/flow_table.rs)를 두 형식에서 함께 처리했다.

| 대상 | 3쪽 Native | 3쪽 fresh WASM | 35쪽 전쪽 측정값 |
|---|---:|---:|---|
| HWP | 99.69% 유지 | 99.70% 유지 | [Native](bullet-native.tsv) · [WASM](bullet-wasm.tsv) |
| HWPX | 80.70% → 99.69% | 80.95% → 99.70% | [Native](bulletx-native.tsv) · [WASM](bulletx-wasm.tsv) |

한컴 인쇄에서 3쪽 제목은 약 484.7px에 시작한다. HWPX에서 454.3px이던 시작점이 484.8px로 바뀌었다. 두 형식 모두 제목 위에는 앞쪽부터 이어진 표의 마지막 조각이, 아래에는 다음 표가 보인다. 같은 문단의 두 번째 표는 4쪽에 남는다. [입력과 단 사용량](../../../working/task_m100_7153_stage1.md) · [관계형 회귀](../../../../tests/cases/issue_7153_deferred_sibling_line.rs)

![HWPX 3쪽 한컴 인쇄와 Native 및 오버레이](table-native-003.png)
![HWPX 3쪽 한컴 인쇄와 브라우저 WASM 및 오버레이](table-wasm-003.png)

## 브라우저에서 저장한 파일의 한컴 재출력

공개 HWPX의 첫 번째 본문 줄에서 A 앞에 Z 한 글자를 넣었다. 한쪽은 원본 XML에서 같은 위치에 직접 Z를 넣은 대조군이고, 다른 쪽은 브라우저에서 rhwp의 편집 API로 입력하고 HWP와 HWPX 각각 한 번 저장한 뒤 다시 열어 두 번째로 저장한 네 파일이다. 한컴 2020의 Hancom PDF 프린터로 각 파일을 인쇄해 PDFium의 RGB 픽셀을 비교했다. 인쇄 서비스는 HWP 저장본의 스크립트를 비활성화했다. 이 인쇄 결과는 재열기 보조 근거로 사용하고, 독립 기준에는 전처리하지 않은 HWPX를 사용했다.

- 96 DPI(794×1,122)와 288 DPI(2,380×3,364)에서 네 파일의 차이는 각각 0픽셀이다. 독립 대조군의 RGB SHA-256은 각각 `0ef19d9611fa6b51673f4a04a63afa65eb55babbe27f07a6d8339086d7a4371c`, `dd7f0d3bcba44cbb130d1a7cd8ea0024764ac1cf1b69b44b7e48e1060d808b50`다.
- rhwp로도 네 저장본을 각각 열었다. 독립 대조군의 PDF 대비 96 DPI 실루엣은 Native·fresh WASM에서 각각 1쪽 전부 100.00%다. [저장본별 SHA-256과 결과](roundtrip.tsv)

![한컴 재출력. 왼쪽부터 독립 편집본, 두 번째 HWP, 두 번째 HWPX](hancom-roundtrip.png)

## 빌드 식별과 재검증

기준과 보완본은 별도의 경로에 실행 파일을 고정한 뒤 측정했다. 처음 준비한 비교용 웹 빌드에서 Cargo가 보완본을 재사용한 것을 확인해 그 결과를 폐기했다. 공유 대상 디렉터리에서 생성된 WASM만 분리하고 기준 소스의 재컴파일을 확인했다. Chrome이 읽은 WASM 해시와 각 실행 원장도 대조했다.

| 소스 | Native CLI SHA-256 | 최적화 웹 WASM SHA-256 |
|---|---|---|
| `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d` | `b4909bef66e5e2b302b1daeafd9acb1749b0e186c2e8772f66c53289128258fc` | `d8093e12efc4d128c5ed242ec78f962b845bd0989de22167dab669fab1469093` |
| `cbea59819343de0e217e3df5c034aa6af4cd8d51` | `78363aa471254a6e99df3d7c512c6e48884aef1be1139d71c14d67b487a21783` | `2e4caccadc13b89b5130de893704f5184a9adb6c859accbe05bc15ce9a2b6982` |

## 보호 문서 24종

위 두 빌드를 Linux의 동일 호스트에서 실행했다. OS별 경로를 바꾸지 않았고, 시스템 글꼴을 두 실행 사이에 바꾸지 않았다. [공식 쪽별 값](../../../pr/assets/visual-protected-baseline/final.tsv), [정본 명세](../../../pr/assets/visual-protected-baseline/manifest.json), [공급 명세](../../../verification/protected-font-supply/manifest.json)는 모두 기준 커밋 `11cf24faa9`에서 고정했다. 세 파일의 SHA-256은 순서대로 다음과 같다.

```text
41c9dbbb56a8a2f62dde0ac5ed606cfd8d17d6c1c5ea7eceab106d931ad39087
fcc26d441d595c924135830fdd9f1915052d92d4735bd0e7b1a7dfa0f5723d19
d71dcfc998cdfee568b4dc257ece1848497f588ed7ee0f744adc9d4482dc4444
```

입력과 한컴 인쇄본의 해시, 조판 세대, DPI, 글꼴 순서, 쪽 번호와 출력 해시를 확인했다. [문서별 집계](protection-summary.tsv) · [공식값·기준·보완본과 PNG 해시](protection.tsv)

| 경로 | 쪽 수 | 기준과 점수 동일 | PNG 변경 | 과거 하한 미달 | 과거 하한 초과 | 최저 |
|---|---:|---:|---:|---:|---:|---:|
| Native Skia | 2,632 | 2,632 | 10 | 431 | 28 | 97.27% |
| Chrome 159 WASM | 2,632 | 2,632 | 10 | 210 | 10 | 98.82% |

과거 하한 미달 641행은 전부 같은 환경에서 새로 빌드한 기준과 PNG까지 일치했다. [환경별 리뷰 하한](../../../manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)을 적용했다. 정본 수치와 허용 글꼴 목록은 유지했다. 양쪽에서 달라진 10쪽씩은 모두 과거 하한을 충족했다.

- 편람 HWP와 HWPX는 각각 383쪽이며 최저는 Native 99.97%, WASM 99.96%다. 각 문서 280·296쪽의 ‘읍·면·동’에서 원문 U+F09E와 뒤 글자의 간격을 확인했다. 296쪽 질문의 글자 묶음 폭은 397.1px에서 397.2px로 바뀌었다. 두 쪽 모두 100.00%를 유지하며 줄바꿈과 후속 글자가 보존됐다.
- 농업직업교육 보고서 609쪽 중 7·15·70·106·107·545쪽은 원형 기호 가장자리가 달라졌다. 한컴 인쇄의 U+F09E는 전진 641, 경계 (173,592)~(469,888)이다. 본문 누락·겹침·쪽 이동은 없었다. 두 경로에서 106쪽은 99.99%, 나머지 다섯 쪽은 100.00%를 유지했다.
- `sample10`의 최초 브라우저 출력은 연결 그림이 빠져 1쪽이 31.60%였다. `samples/oracle.gif`, `samples/rdb02.gif`, `samples/s1.jpg`의 바이트를 두 소스에서 대조하고 `--linked-image`로 공급했다. 전체 763쪽을 다시 측정한 결과만 사용했다. 두 빌드의 1쪽은 99.96%, 브라우저 전쪽 최저는 99.57%다.

### 실제 글꼴과 실행 환경

- [공급 순서와 SHA-256](font-supply.tsv) 1,784행에서 지시한 프로그램과 각 입력의 허용 해시를 대조했다. 농업직업교육 보고서의 지정 `MG.TTF`(`7a91c5c5…`)는 확보하지 못했다. 기준과 후보 모두 Native·WASM에 같은 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)를 공급했다. 글꼴을 추가 배포하지 않았다.
- [브라우저 등록 기록](font-registrations.tsv)은 문서마다 각 작업자의 Chrome 버전, 쪽, 등록된 family·weight·style·원본 SHA-256·face index 목록을 순서대로 직렬화해 비교한 해시다. 전체 124개 작업자에 대해 등록 원본이 카탈로그에 있고 제외 대상이 아님을 확인했다.
- [대표 쪽의 선택 관측](font-probes.tsv)은 전쪽 실행과 별도로 수집했다. 편람 296쪽 ‘읍’의 브라우저 요청에서 KoPubBatangLight와 KoPubDotumMedium을 확인했다. Native는 fallback 기록이 없을 때 사용 글꼴을 추정하지 않았다. 중첩 표의 ‘조’, sample16의 ‘세’처럼 Canvas 문자 호출이 잡히지 않는 경우에도 파일 적재만으로 글리프의 출처를 단정하지 않았다. 경로로 그린 기호는 한컴 인쇄 윤곽과 확대 그림으로 확인했다.
- Native에서 Visual Sweep이 자동으로 대체 설정을 추가하면 등록된 환경 파일과 최종 환경 해시가 달라진다. 시행령은 이 조건에서 대표 쪽 사전 검사가 환경 불일치를 보고했다. [해당 11종의 전쪽 대조](direct-env.tsv)에서 등록된 입력 조건으로 Native CLI `export-png --profile print`를 직접 실행했다. 두 빌드에서 각각 10종은 자동 경로와 PNG까지 같았다.
- [시행령 74쪽](decree-direct.tsv)은 자동 대체가 적용되면 13쪽에서 Pretendard-Regular 요청이 HCR Dotum으로 이어진다. 직접 지정한 경로와 자동 경로는 74쪽의 PNG가 다르다. 13쪽은 각각 99.74%와 97.27%였다. 직접 지정해도 과거 하한 미달이 26쪽 남았다. 두 경로 모두 같은 조건에서 두 빌드를 비교하면 전쪽 점수와 PNG가 모두 같다. 집계에는 일관되게 자동 경로를 사용했다.
