# 도시농업 보도자료의 줄바꿈과 로고 위치

[문서 이슈 1188](https://github.com/planet6897/rhwp-issue-docs/issues/1188)의 국회입법조사처 보도자료
「도시농업 지원 10년, 현황과 향후 과제」를 검증했다. 이슈의 표본 0462에서 가져온 HWP와
독립 인쇄본은 원래 바이트를 유지했다. 저장 제품은 한컴오피스 2018이고, 이슈 첨부 PDF는
한컴 2024 13.0.0.564에서 한 면에 한 쪽씩 인쇄한 Hancom PDF 1.3.0.404다.
저장 제품 기준의 2020 쪽수 원장과 구분해 회귀 검사에서 두 쪽을 직접 확인한다.

## 재현 조건

2026-12-21 KST, Linux, Print 96 DPI, 2024 호환. 비교 기준은 경계 보정 전 2px 실루엣
일치율(`silhouette_raw_match_percent`)이다. 원위치에서 비교했고 모든 경로의 쪽수는 2쪽이다.

| 출력 | 수정 전 1쪽 | 수정 후 1쪽 | 수정 전 2쪽 | 수정 후 2쪽 |
|---|---:|---:|---:|---:|
| Native | 96.51% | 99.98% | 97.51% | 100.00% |
| fresh WASM | 96.51% | 99.98% | 97.55% | 100.00% |

원본은 KoPub바탕체 Light를 지정한다. 인쇄본에서 본문의 실제 글꼴은 한컴바탕이고
`「」`, `㎡`, `❷` 등 기호는 함초롬바탕이다. PDF의 글자별 글꼴과 HWP의 언어별 글꼴 ID를
대조해 두 경로에서 같은 대체 설정을 적용했다. 이슈 최초 측정과 이번 수정 전 측정은
기준 커밋과 글꼴 공급이 다르다. 표는 같은 설정으로 비교한 수치다.
공급 경로에 없는 Times New Roman은 대체됐으며 머리글의 숫자 획이 다르다.
저장소에 글꼴 파일을 추가하지 않았다.

## 코드와 판독 근거

- 목록의 저장 줄은 왼쪽 1000 HWPUNIT에서 시작하고 폭은 43780이다.
  `layout_frame.rs`의 `for_stored_body_rows`가 유효한 원본 목록의 원점을 복원한다.
  `render_normalization/stored_word_tail.rs`에서 칸에도 이 상자를 전달해
  `composer/stored_word_tail.rs`의 저장 줄 검사가 같은 상자를 판정하게 했다.
  ‘108만여’, ‘196만’, ‘5조’가 각각 다음 줄의 첫 낱말이다.
- 행 인덱스 7의 문단 10은 두 줄의 세로 위치가 59140에서 0으로 돌아가며 쪽·단 시작 표식이 없다.
  같은 폭과 같은 줄 수를 확인한 뒤 대체 글꼴로 다시 채운 글자 경계와 공백만 반영한다.
  원본의 줄 높이, 기준선, 세로 위치와 쪽별 줄 수를 유지한다. 대체 글꼴을 지정하지 않으면
  저장된 ‘교육기 / 관’을 유지하며 인쇄 조건에서는 ‘교 / 육기관’으로 이어진다.
  `normalize_flow_with_storage`에서 측정과 배치에 같은 줄을 넘긴다.
  분할 컷, 행 높이, 후속 조각의 예약과 이월 계산은 변경하지 않았다.
- 마지막 행의 주소 칸과 로고 칸은 문단 모양 27을 공유한다. 왼쪽 여백 680의 절반인
  340 HWPUNIT이 주소 칸의 줄 시작점이며 로고 칸에는 저장 줄이 없다.
  `height_measurer.rs`와 `paragraph_layout.rs`는 문단 여백을 뺀 폭으로
  `tac_object_stack_line_metrics`를 호출한다. `table_partial.rs`에서 별도로 그리는
  첫 인라인 개체도 일반 표의 `effective_margin_left_line`을 사용한다. 실제 펜 이동량으로
  앞 개체가 있는지 확인하고, 저장 펜과 정렬이 정한 원점은 유지한다.
  로고의 왼쪽 좌표는 620.19px에서 624.72px로 이동했다. 인쇄본은 624.46px이다.
- [회귀 검사](../../../../tests/cases/docs_1188_urban_agriculture.rs) 세 건은 최소 글꼴 환경에서
  수정 전 모두 실패하고 수정 후 통과했다. [대조군](../../../../samples/nars-mediation-conference/notice.hwp)은
  [독립 인쇄본](../../../../pdf/nars-mediation-conference/notice.pdf)과 비교했다.
  로고 칸에 저장 줄이 있는 이 문서의 두 쪽 PNG와 TSV는 경로별로 수정 전후 바이트가 같다.
  각 쪽은 두 경로에서 99.98%다.

## 다시 실행하기

`FONT_DIR`에는 아래의 공통 글꼴 5개를 공급한다. Native가 자동으로 보충한 글꼴과
[실제 적용 설정](native/font-environment.json)도 기록했다. 웹폰트 보충은 이미 지정된
본문과 기호의 슬롯별 대체를 유지한다.

```bash
for backend in native wasm
do
  options=()
  if [ "$backend" = wasm ]
  then
    options+=(--wasm-pkg "$WASM_PKG")
  fi
  python3 scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96 --pages 1-2 \
    --key urban --hwp samples/docs1188/43722.hwp --pdf pdf/docs1188/43722-2024.pdf \
    --font-path "$FONT_DIR" --font-environment samples/docs1188/43722-fonts.json \
    --rhwp-bin "$RHWP_BIN" "${options[@]}" --out "output/pr-review/docs1188/$backend"
done
python3 scripts/visual_sweep.py --handbook-gate --font-path "$HANBATANG_DIR" \
  --rhwp-bin "$RHWP_BIN" --out output/pr-review/docs1188/handbook
python3 scripts/visual_sweep_contributor.py --rhwp-bin "$RHWP_BIN" --wasm-pkg "$WASM_PKG" \
  --out output/pr-review/docs1188/common-final
```

편람 HWPX의 Native 383쪽은 최저 99.97%이며 381쪽이 100.00%다.
공통 보호 문서 4건은 Native와 fresh WASM에서 각각 100.00%로 표시됐다.
공통 보호 문서의 [Native](native/)와 [WASM](wasm/) 폴더에 문서별 TSV, review, overlay가 있다.

## 측정 파일

수정 전 `69604b1408d2ba01fb7b45e74d67055624ed8fc6`, 수정 후 `51b82ca5fa0c2ad2f72809c1542c4cdfa1318251`.

| 실행 파일 | SHA-256 |
|---|---|
| `devel` | `3f56fff6abdcaac883039cfe01d4d6e6b8b25dd84f17634c3653a5624002abc3` |
| `pkg-devel/rhwp.js` | `bd1c9d50a37eafa33b62b3cd732cdab27539e7c512d591611d3ee369ed11a90e` |
| `pkg-devel/rhwp_bg.wasm` | `7e22d3f66b1d3e312c0dc54a8d1cf78a582cde31e35284a846a3e36649a29774` |
| `fixed` | `ca6e4604a5e010c4d748a925787e792fce01008297559b792131eb5a93562263` |
| `pkg-fixed/rhwp.js` | `bd1c9d50a37eafa33b62b3cd732cdab27539e7c512d591611d3ee369ed11a90e` |
| `pkg-fixed/rhwp_bg.wasm` | `f1e9f3ac773330b22beb8453592a9ca08be7f0d7bfa5f6300958b8553dd85c44` |

| 공급 | 글꼴 | SHA-256 |
|---|---|---|
| 공통 | H2GTRE.TTF | `820d3212f688b546a327ea43a7202e3379cdbbd767ebac9753997e3f3d285171` |
| 공통 | H2GTRM.TTF | `0b18f81f9d463f6c498853af3bdad577e9c881a5b59dc7ef4c43287588d696d5` |
| 공통 | HANBatang.ttf | `0dbeb7b129fcec63f8d6b7f1d3b5bb991c1d599e725286518ccc598de643f014` |
| 공통 | HBATANG.TTF | `35f84328500fc2c3ee0b148aa75de0ed384bf9eee8dee9148c01b0a11a27fe05` |
| 공통 | HYWULM.TTF | `b6e5c595d3b8986aa31830c228cdf30abefcb182bcfe1c016f464fd8395679b0` |
| Native 자동 공급 | Noto Serif KR ExtraLight Regular .ttf | `0ea7b146035288e22ca008e890bd16dbfb1a1a1ba370af0f15ed2e299ac86d18` |
| Native 자동 공급 | Noto Serif KR ExtraLight Regular .woff2 | `c9a1e3ac69994d680883b53b1fd83d520733b704792522a932bfaa276117de45` |
| Native 자동 공급 | Noto Serif KR ExtraLight Bold .ttf | `d88ec0ddb32437f9df01fcd6faafed8521e1c11d27ef174d1f4c2bd39ae457d7` |
| Native 자동 공급 | Noto Serif KR ExtraLight Bold .woff2 | `504d6af6abb882acd912d47bafa383c4512a6c8c33635e4e8fb37111d9310941` |

| 파일 | 바이트 | SHA-256 |
|---|---:|---|
| [43722.hwp](<../../../../samples/docs1188/43722.hwp>) | 144896 | `71ec2de70de1d898b02430e5f5bf95d72ee21b2773608f89e4d7d49adc56bcb8` |
| [43722-2024.pdf](<../../../../pdf/docs1188/43722-2024.pdf>) | 164191 | `0716db6546c8c8bbed8a76dea2ae45f0574f6ae57789cee7c719211f4bb0bc82` |
| [43722-fonts.json](<../../../../samples/docs1188/43722-fonts.json>) | 7950 | `87b6c468b49d6cb18f7f124f6900f61076c4f60526f872b5b47a42c5ec82a28e` |
| [font-environment.json](<native/font-environment.json>) | 6651 | `3d2491c98281f29e0ae411c5e30ef4f2eb746a419dc0846b80334a8a7d2ee1e5` |
| [handbook-native.tsv](<handbook-native.tsv>) | 8428 | `261cbaa3c053a992e7058701416c4b38fb504bef61e8df22e44e5c5e7fb9a590` |
| [native/after.tsv](<native/after.tsv>) | 150 | `3d6404853a31c4fbd62a74ed586555429ce0c639cc48866d43b6c4fc0c1dc217` |
| [native/angle-2400/silhouette.tsv](<native/angle-2400/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| [native/before.tsv](<native/before.tsv>) | 148 | `27573cf7efe022ddfd9a9c424a15ffea5b9fd1f104f02ebaeafc99611d0669cb` |
| [native/control.tsv](<native/control.tsv>) | 150 | `90edd7d8b91858435d67066b268c5d5349fe87e08561b07b5e8b27a2b3d71845` |
| [native/pic-crop-01/silhouette.tsv](<native/pic-crop-01/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| [native/re-03-latin-only-hancom/silhouette.tsv](<native/re-03-latin-only-hancom/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| [native/shape-group-02/silhouette.tsv](<native/shape-group-02/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| [wasm/after.tsv](<wasm/after.tsv>) | 150 | `3d6404853a31c4fbd62a74ed586555429ce0c639cc48866d43b6c4fc0c1dc217` |
| [wasm/angle-2400/silhouette.tsv](<wasm/angle-2400/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| [wasm/before.tsv](<wasm/before.tsv>) | 148 | `4ded2284092941abd8b848e1a6a7a4dec7a89f0366f8c2dc6f02d063dd5c64ce` |
| [wasm/control.tsv](<wasm/control.tsv>) | 150 | `90edd7d8b91858435d67066b268c5d5349fe87e08561b07b5e8b27a2b3d71845` |
| [wasm/pic-crop-01/silhouette.tsv](<wasm/pic-crop-01/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| [wasm/re-03-latin-only-hancom/silhouette.tsv](<wasm/re-03-latin-only-hancom/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| [wasm/shape-group-02/silhouette.tsv](<wasm/shape-group-02/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |

확대 자료는 위가 인쇄본이고 아래가 렌더링 결과다.

| 경로 | 목록 | 1쪽 끝 | 2쪽 시작 | 로고 |
|---|---|---|---|---|
| native | [list.png](<native/list.png>) | [end.png](<native/end.png>) | [next.png](<native/next.png>) | [logo.png](<native/logo.png>) |
| wasm | [list.png](<wasm/list.png>) | [end.png](<wasm/end.png>) | [next.png](<wasm/next.png>) | [logo.png](<wasm/logo.png>) |
