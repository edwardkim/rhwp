# #10466 증적 — 쪽을 넘어가는 표의 칸에서 음수 세로 오프셋 그림

## 입력

| 파일 | 내용 | SHA-256 |
| --- | --- | --- |
| `samples/issue10466/cell-picture-negative-offset-row-boundary.hwpx` | 재현. 앞 글 19줄 뒤 6×2 표, 1쪽 1~4행 · 2쪽 5~6행으로 **행 사이에서** 나뉨. 오른쪽 칸 = 빈 문단 + 그림(문단 기준 · 위 정렬 · 자리차지 · `flowWithText=1`, 3685×4008 HU) + 글 문단(저장 줄 `vertpos=4008`). 행별 그림 세로 오프셋 0 · −1 · −285 · −600 · 0 · −285 HU | `23b5ad7aa2bb186ae33876abc135e5f17aed14dbbce23ed9afd91195cf04f54b` |
| `samples/issue10466/cell-picture-negative-offset-one-page-table.hwpx` | 대조군. 같은 표가 1쪽에 다 들어감(앞 글 1줄) | `1db23720828940520600e4ba8e7c2cf43f9ced98e5c632304e017f950695e70e` |

두 파일은 [`make_cell_picture_negative_offset.py`](make_cell_picture_negative_offset.py)가 만든다(`python3 make_cell_picture_negative_offset.py <rhwp 저장소> <출력 폴더>`, Pillow 필요). 글은 지어낸 것이고 그림은 단색 BMP 이며, 뼈대(header · container)는 공개 견본 `samples/cell_negative_offset_stack/grid2x2.hwpx` 를 빌린다. 그래서 `rhwp info --json` 의 `lastSavedWith` 는 뼈대의 값(`hancom-office-2024`, 13.0.0.3622)을 그대로 보이며, 실제로 한컴에서 저장한 파일은 아니다.

생성기는 이슈 #10466 첨부의 두 파일도 만든다. 대조군은 첨부와 SHA-256 이 같고, 첨부 재현 파일 `cell-picture-negative-offset-table-across-pages.hwpx`(`fa946b2d0d23b1f228aa14bed35382c0351ca7e58f696dcc9047676f41be8835`, 앞 글 18줄)도 같은 해시로 나온다. 그 파일은 5행(오프셋 0)이 쪽 경계에 걸려 한/글 2022 는 행을 나누고 rhwp 는 행 전체를 다음 쪽으로 보낸다. 이 행 나눔 차이는 오프셋과 무관해 검증 입력은 앞 글을 한 줄 늘려 행 사이에서 나뉘는 행 경계 견본으로 했다.

## 기준 PDF(참고 기준)

| 파일 | SHA-256 | 쪽 |
| --- | --- | ---: |
| `pdf/issue10466/cell-picture-negative-offset-row-boundary-2022.pdf` | `ac81f7bb34608476c45e3484f8463ae665db3195747f5001f4eae82b45d0e704` | 2 |
| `pdf/issue10466/cell-picture-negative-offset-one-page-table-2022.pdf` | `c6ca9a5c5bb2fb4893775640a841cad3eab8a1ef5e17d937760fdc869486b763` | 1 |

- 출력: Windows 11 Pro, 한/글 2022 12.0.0.4645, **파일 → 인쇄 → `Hancom PDF` 프린터**(자동화 `Print` 동작, 전체 문서 · 1부 · 기본 배율 · 한 쪽씩). `pdfinfo`: Creator `Hwp 2022 12.0.0.4645`, Producer `Hancom PDF 1.3.0.550`, A4.
- 이 PC 에는 한컴 2020 · 2024 가 없다. [기준 PDF 인쇄 계약](../../../manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)은 2020 · 2024 Print 를 공식 기준으로 하고 2022 출력은 공식 비교에서 뺀다. 이 PDF 는 **참고 기준**이며, 2020 · 2024 Print 와의 대조는 하지 않았다.
- 인쇄본의 작성자 칸(Info `Author`, XMP `dc:creator`)에 Windows 계정 이름이 들어가 같은 길이의 공백으로 바꿨다(두 곳 16 바이트, 파일 크기 · xref 그대로). 바꾸기 전후를 `pdftoppm -r 96` 으로 그린 PNG 는 바이트 단위로 같다.
- 한/글 2022 는 0 · −1 · −285 · −600 행 모두 그림 아래 글 간격이 같고(8.4 ~ 8.6pt), 음수 행의 그림 위끝도 0 행과 같은 칸 안 자리다(행 경계 견본 그림 위끝 1쪽 425.1 · 509.7 · 594.3 · 678.8pt, 2쪽 121.4 · 206.1pt).

## Visual Sweep

- 측정: 2026-12-17 ~ 18, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`, 판정값 `silhouette_raw_match_percent`.
- 환경: Windows 호스트의 Docker Desktop Linux 컨테이너(Debian trixie, Rust 1.93.1, Node 22, wasm-pack 0.15.0, Chromium 156). 설치 글꼴은 `fonts-dejavu-core` 뿐이고, 문서 글꼴 함초롬바탕 · 함초롬돋움(이 PC 에 설치된 `HANBatang` · `HANBatangB` · `HANDotum` · `HANDotumB`)을 `RHWP_FONT_PATH`(Native)와 `--font-path`(fresh WASM)로 같은 폴더에서 공급했다. 글꼴 파일은 저장소에 넣지 않았다.
- 기준: upstream/devel `33a27b227f` — Native Skia(`--profile release-test --features native-skia`) `55cc0381f99d6e39…`, fresh WASM `4ffe5f64cc6e8581…`.
- 후보: 코드 head `b6c1cedd3f` — Native Skia `af37b2b0a97a7e59…`, fresh WASM `e19840904896b01b…`.

| 입력 | 쪽 | Native 기준 → 후보 | fresh WASM 기준 → 후보 |
| --- | ---: | --- | --- |
| row-boundary | 1 | 89.73 → **100.00** | 89.74 → **100.00** |
| row-boundary | 2 | 91.44 → **100.00** | 91.46 → **100.00** |
| one-page-table(대조군) | 1 | 100.00 → 100.00 | 100.00 → 100.00 |

rhwp 쪽수와 PDF 쪽수는 모든 실행에서 같다(`document_page_counts`). TSV: `tsv/<base|head>/<native|wasm>/<입력>_silhouette.tsv`.

## 대표 이미지

- `cell-picture-negative-offset-row-boundary-p00<1|2>-<base|head>-<native|wasm>-review.png`: 왼쪽 rhwp · 가운데 한/글 2022 Print · 오른쪽 차이(파랑 rhwp 만, 빨강 PDF 만, 주황 양쪽 차이).
- `cell-picture-negative-offset-row-boundary-p00<1|2>-head-<native|wasm>-overlay.png`: 후보와 PDF 의 겹침.
- `cell-picture-negative-offset-row-boundary-p001-zoom.png`: 1쪽 1 · 2행(오프셋 0 · −1)의 그림 칸을 같은 96dpi 영역으로 2배 키운 한/글 2022 Print · 기준 Native · 기준 fresh WASM · 후보 Native · 후보 fresh WASM.

판독: 기준은 Native · fresh WASM 모두 음수 행(1쪽 2 · 3 · 4행, 2쪽 6행)에서 그림을 PDF 보다 조금 아래에 놓고, 그림 아래 글을 빈 줄 높이만큼 더 내려 글이 그 행의 아래 테두리에 걸려 잘린다. 행 테두리 자리는 PDF 와 같다. 후보는 Native · fresh WASM 모두 그림 자리와 그림 아래 글이 PDF 와 같은 자리에 온다. 0 행(1 · 5행)과 대조군은 수정 전후가 같다.

## 편람 HWPX Native 383쪽(`--handbook-gate`)

같은 컨테이너 · 같은 명령으로 고정 devel(`33a27b227f7ef09c0f1fc8d4f860d5320bef4718`)과 후보(`b6c1cedd3f979d0bebbcacd97d303f4ec87d61b6`)를 돌렸다. 둘 다 `re_review_required` 이고 하락 쪽은 272쪽 하나(정본 100.00 → 97.74)다. 130쪽은 99.97, 나머지 381쪽은 100.00 이다.

- `handbook/base-native-silhouette.tsv` · `handbook/head-native-silhouette.tsv`: 두 파일은 바이트 단위로 같다(SHA-256 `4b77abbbe01dbf4359d93e831436f1060118f4209c0b7d1fc9a5fa46190f704a`).
- `handbook/base-gate.json` · `handbook/head-gate.json`: gate 판정과 내려받은 공개 웹폰트(URL · SHA-256).
- rhwp PNG 383장의 SHA-256 이 devel 과 후보에서 모두 같다.
- `handbook/handbook-p272-linebreak-zoom.png`: 272쪽 첫 글머리 문단을 2배로 키운 rhwp(devel · 후보 같음)와 기준 PDF. 둘째 줄 끝이 rhwp «창구 마 / 련», PDF «창구 / 마련» 이다. 같은 바이너리에서 `--compat 2024` 만 빼면 PDF 처럼 나누고, 글꼴 공급 인자를 빼도 결과가 같다.
