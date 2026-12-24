# #10691 증적 — 앞 표의 띠를 위에서 가로지르는 자리차지 표

## 입력

| 파일(`samples/issue10691/`) | 내용 | SHA-256 |
| --- | --- | --- |
| `float-table-crosses-band-negative-offset.hwpx` | 재현. 표 TWO 의 세로 오프셋 −21116 | `68453663086c17a827a347d8177b5f362227bb2f4cdedb0c1c00493802c719fb` |
| `float-table-crosses-band-zero-offset.hwpx` | 재현. TWO 의 세로 오프셋 0 | `eb2f1b6d71fbcfdabcf7442518dbcd4b6e1459329dc550691fc9b2f10a61e138` |
| `float-table-crosses-band-next-page.hwpx` | 재현. TWO 가 표 ONE 아래 남은 자리에 다 들어가지 않는다 | `1f464d0a1b9177d743ea30d1468e0c2164e25c72453ad39054493e05f6e1512d` |
| `float-table-after-text-control.hwpx` | 대조군. ONE 의 조판 부호가 제목 글 뒤에 있다 | `b985d0868f3c59490e3abcec99c5608b5a053335d64eb7fc312382ba646b4de3` |
| `float-tables-side-by-side.hwpx` | 대조군. 두 표가 가로로 떨어져 있다 | `dc192dd737d8e86978829bdaee1985715e2098346ade2df78d7cb581f9634969` |
| `float-table-crosses-band-first-allows-overlap.hwpx` | 대조군. ONE 만 겹침 허용 | `1bb512bf1ac0ad3186d1a1f984a8afe3c8c366d0056d0fb139f792b893483a17` |
| `float-table-crosses-band-not-restricted.hwpx` | 대조군. TWO 만 «쪽 영역 안으로 제한» 을 껐다 | `842520b565caaec41108bc8d14ef3a0b1d4dd11c5d92d72733538fa068bf9e0c` |

일곱 파일은 [`make_float_table_crosses_band.py`](make_float_table_crosses_band.py)가 만든 합성 문서이고 글은 지어낸 것이다. 뼈대(header · container)는 공개 견본 `samples/cell_negative_offset_stack/grid2x2.hwpx` 를 빌린다. 이슈 #10691 첨부 견본은 저장 줄 위치가 한/글 계산과 3pt 어긋나 있어, 저장 줄을 일관되게 고친 견본으로 검증했다. 겹치는 증상은 같다.

## 기준 PDF(참고 기준)

| 파일(`pdf/issue10691/`) | SHA-256 | 쪽 |
| --- | --- | ---: |
| `float-table-crosses-band-negative-offset-2022.pdf` | `589cba6ba87fc16cc0d0fbe72736f9262ff07eb638d4570104a01e6b85705b9d` | 1 |
| `float-table-crosses-band-zero-offset-2022.pdf` | `55667d395bf6bc69fe004976b5a5c5bdff3bc7ae566c15027edad82e678bfece` | 1 |
| `float-table-crosses-band-next-page-2022.pdf` | `fde770ca044b27e3f0b03b533541b12f7f66555d9f03a6f123ee7be5a9ae84cb` | 2 |
| `float-table-after-text-control-2022.pdf` | `477012b69287c83d9aaa140457b8a7d7a450d6a6dfe620485fadbd8e760bbc43` | 1 |
| `float-tables-side-by-side-2022.pdf` | `0a06774774504433a91679c34d788c7b8f197606454cf10c8c11e4604e5e08f2` | 1 |
| `float-table-crosses-band-first-allows-overlap-2022.pdf` | `ccafedbc2fb3b0307565b59bfbd6f2d1f9ef215d81de00670cf7fb036c5512c0` | 1 |
| `float-table-crosses-band-not-restricted-2022.pdf` | `d18b47104b2ceaf5b4c81ae4b9cff3603aa4b9b94d8fba66a6fc259ec0e85a6c` | 1 |

- 출력: Windows 11 Pro, 한/글 2022 12.0.0.4645, **파일 → 인쇄 → `Hancom PDF` 프린터**(자동화 `Print` 동작, 전체 문서 · 1부 · 기본 배율 · 한 쪽씩). `pdfinfo`: Creator `Hwp 2022 12.0.0.4645`, Producer `Hancom PDF 1.3.0.550`, A4, PDF 1.4.
- 이 PC 에는 한컴 2020 · 2024 가 없다. [기준 PDF 인쇄 계약](../../../manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)은 2020 · 2024 Print 를 공식 기준으로 하고 2022 출력은 공식 비교에서 뺀다. 이 PDF 는 **참고 기준**이며, 2020 · 2024 Print 와의 대조는 하지 않았다.
- 인쇄본의 작성자 칸(Info `Author`, XMP `dc:creator`)에 Windows 계정 이름이 들어가 같은 길이의 공백으로 바꿨다(파일 크기 · xref 그대로).

## Visual Sweep

- 측정: 2026-12-24, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`, 판정값 `silhouette_raw_match_percent`.
- 환경: Windows 호스트의 Docker Desktop Linux 컨테이너(Debian trixie, Rust 1.93.1, Node 22, wasm-pack 0.15.0, Chromium 156). 설치 글꼴은 `fonts-dejavu-core` 뿐이고, 문서 글꼴 함초롬바탕 · 함초롬돋움(이 PC 에 설치된 `HANBatang` · `HANBatangB` · `HANDotum` · `HANDotumB`)을 `RHWP_FONT_PATH`(Native)와 `--font-path`(fresh WASM)로 같은 폴더에서 공급했다. 글꼴 파일은 저장소에 넣지 않았다.
- 기준: upstream/devel `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958` — Native Skia(`--profile release-test --features native-skia`) `d1d06e785a497047…`, fresh WASM `df52e5a7d69f28a6…`.
- 후보: `5ade7962ba8b7003f02dd70197cd116aa00f7c02` — Native Skia `12659bea1d88e376…`, fresh WASM `9a55ac8fec222c99…`.
- 이 측정 뒤의 코드 head `38db62e1bad11a433bdfcee8528397c45cd584b1` 는 글자 겹침 원장(`tests/fixtures/text_overlap_baseline.tsv`)에 겹침 대조군 두 견본을 등록한 커밋이다. `src/` 가 같아 위 실행 파일의 결과를 그대로 쓴다.

| 입력 | 쪽 | Native 기준 → 후보 | fresh WASM 기준 → 후보 |
| --- | ---: | --- | --- |
| `float-table-crosses-band-negative-offset` | 1 | 53.64 → **100.00** | 53.62 → **100.00** |
| `float-table-crosses-band-zero-offset` | 1 | 53.64 → **100.00** | 53.62 → **100.00** |
| `float-table-crosses-band-next-page` | 1 | 71.22 → **100.00** | 71.22 → **100.00** |
| `float-table-crosses-band-next-page` | 2 | 없음(쪽수 모자람) → **100.00** | 없음(쪽수 모자람) → **100.00** |
| `float-table-after-text-control` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `float-tables-side-by-side` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `float-table-crosses-band-first-allows-overlap` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `float-table-crosses-band-not-restricted` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |

- 후보의 쪽수는 모든 입력에서 PDF 와 같다. TSV: `tsv/<base|head>/<native|wasm>/<입력>_silhouette.tsv`.

## 대표 이미지

- `<입력>-pNNN-<base|head>-<native|wasm>-review.png`: 왼쪽 rhwp · 가운데 한/글 2022 Print · 오른쪽 차이(파랑 rhwp 만, 빨강 PDF 만, 주황 양쪽 다름).
- `<입력>-pNNN-head-<native|wasm>-overlay.png`: 후보와 PDF 의 겹침.
- 위 그림은 TSV 를 낸 실행의 rhwp · PDF PNG 에 `visual_sweep.py` 의 `make_overlay_page` · `make_compares` · `make_review_panels` 를 불러 만들었다. 그림에 적힌 판정값은 TSV 와 같다.
- `float-table-crosses-band-negative-offset-p001-zoom.png`: 같은 96dpi 영역(제목 글 ~ 표 TWO 첫 행들)을 2배로 키운 한/글 2022 Print · 기준 Native · 기준 fresh WASM · 후보 Native · 후보 fresh WASM.

판독: 기준은 두 표를 같은 자리에 겹쳐 그려 ONE 과 TWO 의 칸 글을 읽을 수 없고, 안 들어가는 견본은 쪽수가 1쪽으로 모자란다. 후보는 Native · fresh WASM 모두 TWO 가 ONE 바로 아래에서 시작하고, 안 들어가는 견본은 TWO 만 2쪽 맨 위로 가며 뒤 글은 1쪽 ONE 아래에 남는다. 재현 세 견본의 표 가로선 y 는 인쇄본과 1px 안에서 같다(96dpi, x=600 에서 셈). 차이 그림의 빨강 · 주황 선은 이 1px 안의 자리와 테두리 굵기 차이다.

## 편람 HWPX Native 383쪽(`--handbook-gate`)

같은 컨테이너 · 같은 명령으로 고정 devel(`0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`)과 후보(`5ade7962ba8b7003f02dd70197cd116aa00f7c02`)를 돌렸다. 둘 다 `re_review_required` 이고 정본보다 내려간 쪽은 258쪽 하나(정본 100.00 → 99.99)다. 100.00 이 아닌 쪽은 130쪽 99.97 · 258쪽 99.99 이고 나머지 381쪽은 100.00 이다.

- `handbook/base-native-silhouette.tsv` · `handbook/head-native-silhouette.tsv`: 두 파일은 바이트 단위로 같다(SHA-256 `4fec7c41c4418aad4be585a7886d9cb896f16d70762465b48b1519511208f98e`).
- `handbook/base-gate.json` · `handbook/head-gate.json`: gate 판정과 내려받은 공개 웹폰트(URL · SHA-256).
- rhwp PNG 383장의 SHA-256 이 devel 과 후보에서 모두 같다. 258쪽의 하락은 이 변경이 만든 차이가 아니다.
