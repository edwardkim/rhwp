# #10693 증적 — 어울림 그림 옆 글 바로 뒤의 새 쪽 표

## 입력

| 파일(`samples/issue10693/`) | 내용 | SHA-256 |
| --- | --- | --- |
| `square-wrap-then-next-page-table.hwpx` | 재현. 어울림 그림 옆 글 5문단 · 자리차지 그림 뒤에, 저장 첫 줄 `vertpos=0` 인 빈 문단의 자리차지 표(높이 62981 HU) | `0bd5b00ab803dd8aab55ad623fcb0c6b22a37b7fe68854ed5e273339cfa130c1` |
| `square-wrap-then-next-page-short-table.hwpx` | 재현. 표 높이만 30000 HU. 앞쪽에 남은 높이가 있어도 새 쪽에서 시작하는지 본다 | `48f501d7e55a102a56613f26df891c7a34020ee2239cfab54b45cf30107e48dd` |
| `no-square-wrap-next-page-table-control.hwpx` | 대조군. 어울림 그림만 없음 | `26375ed22d125f133a2a95ab3872d4103e800f47abf87fce6931d2bb93d56913` |

세 파일은 [`make_square_wrap_next_page_table.py`](make_square_wrap_next_page_table.py)가 만든 합성 문서이고 글 · 그림은 지어낸 것이다. 이슈 #10693 첨부와 배치 값이 같고, 문단 번호 · 그림 항목 번호 · 도장 시각만 다르다.

## 기준 PDF(참고 기준)

| 파일(`pdf/issue10693/`) | SHA-256 | 쪽 |
| --- | --- | ---: |
| `square-wrap-then-next-page-table-2022.pdf` | `81e468748d1d2da34f2101cb5f1b7fc70e345c3d1cf5585187b6dd47ecd802f7` | 3 |
| `square-wrap-then-next-page-short-table-2022.pdf` | `1906eeeb27a16e193cdeca4d6627352d68ed14cb05c124f6d68dc350cbe2d02f` | 2 |
| `no-square-wrap-next-page-table-control-2022.pdf` | `475fc61c387c0787d11cc04b592f8820af85ccdb8220fc58a38bd56113897fbf` | 3 |

- 출력: Windows 11 Pro, 한/글 2022 12.0.0.4645, **파일 → 인쇄 → `Hancom PDF` 프린터**(자동화 `Print` 동작, 전체 문서 · 1부 · 기본 배율 · 한 쪽씩). `pdfinfo`: Creator `Hwp 2022 12.0.0.4645`, Producer `Hancom PDF 1.3.0.550`, A4, PDF 1.4.
- 이 PC 에는 한컴 2020 · 2024 가 없다. [기준 PDF 인쇄 계약](../../../manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)은 2020 · 2024 Print 를 공식 기준으로 하고 2022 출력은 공식 비교에서 뺀다. 이 PDF 는 **참고 기준**이며, 2020 · 2024 Print 와의 대조는 하지 않았다.
- 인쇄본의 작성자 칸(Info `Author`, XMP `dc:creator`)에 Windows 계정 이름이 들어가 같은 길이의 공백으로 바꿨다(파일 크기 · xref 그대로).

## Visual Sweep

- 측정: 2026-12-24, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`, 판정값 `silhouette_raw_match_percent`.
- 환경: Windows 호스트의 Docker Desktop Linux 컨테이너(Debian trixie, Rust 1.93.1, Node 22, wasm-pack 0.15.0, Chromium 156). 설치 글꼴은 `fonts-dejavu-core` 뿐이고, 문서 글꼴 함초롬바탕 · 함초롬돋움(이 PC 에 설치된 `HANBatang` · `HANBatangB` · `HANDotum` · `HANDotumB`)을 `RHWP_FONT_PATH`(Native)와 `--font-path`(fresh WASM)로 같은 폴더에서 공급했다. 글꼴 파일은 저장소에 넣지 않았다.
- 기준: upstream/devel `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958` — Native Skia(`--profile release-test --features native-skia`) `d1d06e785a497047…`, fresh WASM `df52e5a7d69f28a6…`.
- 후보: 코드 head `dfeaca60776a74df5965695e8644d60be4f8a198` — Native Skia `cbd89f766e8145c8…`, fresh WASM `29855146586169a7…`.

| 입력 | 쪽 | Native 기준 → 후보 | fresh WASM 기준 → 후보 |
| --- | ---: | --- | --- |
| `square-wrap-then-next-page-table` | 1 | 96.58 → **98.31** | 96.80 → **98.55** |
| `square-wrap-then-next-page-table` | 2 | 1.39 → **100.00** | 1.40 → **100.00** |
| `square-wrap-then-next-page-table` | 3 | 없음(쪽수 모자람) → **100.00** | 없음(쪽수 모자람) → **100.00** |
| `square-wrap-then-next-page-short-table` | 1 | 95.20 → **98.31** | 95.42 → **98.55** |
| `square-wrap-then-next-page-short-table` | 2 | 없음(쪽수 모자람) → **100.00** | 없음(쪽수 모자람) → **100.00** |
| `no-square-wrap-next-page-table-control` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `no-square-wrap-next-page-table-control` | 2 | 100.00 → 100.00 | 100.00 → 100.00 |
| `no-square-wrap-next-page-table-control` | 3 | 100.00 → 100.00 | 100.00 → 100.00 |

- 후보의 쪽수는 모든 입력에서 PDF 와 같다. 기준은 `square-wrap-then-next-page-table` 이 2쪽(PDF 3쪽), `short-table` 이 1쪽(PDF 2쪽)이다. TSV: `tsv/<base|head>/<native|wasm>/<입력>_silhouette.tsv`.
- 후보 1쪽에 남는 차이는 어울림 그림 옆 글 다섯 줄(인쇄본보다 1.6 ~ 3.2pt 아래)과 그 아래 자리차지 그림의 위치(3.3pt 아래)다. devel 에서도 같은 자리이며(두 판의 `Beside 5` 457.7pt, 그림 489.2pt / 인쇄본 454.5pt, 485.9pt), 이 변경과 무관하다.

## 대표 이미지

- `<입력>-pNNN-<base|head>-<native|wasm>-review.png`: 왼쪽 rhwp · 가운데 한/글 2022 Print · 오른쪽 차이(파랑 rhwp 만, 빨강 PDF 만, 주황 양쪽 다름).
- `<입력>-pNNN-head-<native|wasm>-overlay.png`: 후보와 PDF 의 겹침.
- 위 그림은 TSV 를 낸 실행의 rhwp · PDF PNG 에 `visual_sweep.py` 의 `make_overlay_page` · `make_compares` · `make_review_panels` 를 불러 만들었다. 그림에 적힌 판정값은 TSV 와 같다.
- `square-wrap-then-next-page-table-p001-zoom.png`: 같은 96dpi 영역(어울림 그림 · 옆 글 · 자리차지 그림 위끝)을 2배로 키운 한/글 2022 Print · 기준 Native · 기준 fresh WASM · 후보 Native · 후보 fresh WASM.

판독: 기준은 표를 이미 찬 1쪽 맨 위에서부터 글과 그림 위에 겹쳐 그린다. 후보는 Native · fresh WASM 모두 1쪽에 표가 없고, 표가 2쪽 맨 위에서 시작해 행 경계 · 칸 글이 PDF 와 같은 자리에 온다.

## 편람 HWPX Native 383쪽(`--handbook-gate`)

같은 컨테이너 · 같은 명령으로 고정 devel(`0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`)과 후보(`dfeaca60776a74df5965695e8644d60be4f8a198`)를 돌렸다. 둘 다 `re_review_required` 이고 정본보다 내려간 쪽은 258쪽 하나(정본 100.00 → 99.99)다. 100.00 이 아닌 쪽은 130쪽 99.97 · 258쪽 99.99 이고 나머지 381쪽은 100.00 이다.

- `handbook/base-native-silhouette.tsv` · `handbook/head-native-silhouette.tsv`: 두 파일은 바이트 단위로 같다(SHA-256 `4fec7c41c4418aad4be585a7886d9cb896f16d70762465b48b1519511208f98e`).
- `handbook/base-gate.json` · `handbook/head-gate.json`: gate 판정과 내려받은 공개 웹폰트(URL · SHA-256).
- rhwp PNG 383장의 SHA-256 이 devel 과 후보에서 모두 같다. 258쪽의 하락은 이 변경이 만든 차이가 아니다.
