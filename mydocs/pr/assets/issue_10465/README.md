# #10465 증적 — 저장 줄이 있는 문단의 글자처럼 취급 표와 양수 세로 오프셋

## 입력

| 파일 | 내용 | SHA-256 |
| --- | --- | --- |
| `samples/issue10465/tac-table-text-host-offset-206.hwpx` | 재현. 문단 20 = 제목 글 · 줄 나눔 · 글자처럼 취급 5×5 표(`vertOffset=206`), 저장 줄 둘 | `39b5646ec2ea6c8ed88a637c269d5091eb167ed8d67e5acf90fa22e4a9cf3f3d` |
| `samples/issue10465/tac-table-text-host-offset-0.hwpx` | 대조군. 표의 `vertOffset` 만 0 | `b304dc86569d9eee0640351d5dad9ab53ca3e72a02381f3adea5baced94c61e9` |

두 파일은 [`make_tac_table_offset.py`](make_tac_table_offset.py)가 만든다(`python3 make_tac_table_offset.py <rhwp 저장소> <출력 폴더>`, Pillow 필요). 글은 지어낸 것이고, 뼈대(header · container)는 공개 견본 `samples/cell_negative_offset_stack/grid2x2.hwpx` 를 빌린다. 그래서 `rhwp info --json` 의 `lastSavedWith` 는 뼈대의 값(`hancom-office-2024`, 13.0.0.3622)을 그대로 보이며, 실제로 한컴에서 저장한 파일은 아니다. 이슈 #10465 첨부 파일과 SHA-256 이 같다.

## 기준 PDF(참고 기준)

| 파일 | SHA-256 | 쪽 |
| --- | --- | ---: |
| `pdf/issue10465/tac-table-text-host-offset-206-2022.pdf` | `40c6c357da51f821d72333a857ae57ab2b39f3a7a98687d51c8c668d99414db6` | 1 |
| `pdf/issue10465/tac-table-text-host-offset-0-2022.pdf` | `e0ecd82edb1a01780aba2a38e2802b36c6f16c6e2fa56800b2ecef672f6a7887` | 1 |

- 출력: Windows 11 Pro, 한/글 2022 12.0.0.4645, **파일 → 인쇄 → `Hancom PDF` 프린터**(자동화 `Print` 동작, 전체 문서 · 1부 · 기본 배율 · 한 쪽씩). `pdfinfo`: Creator `Hwp 2022 12.0.0.4645`, Producer `Hancom PDF 1.3.0.550`, A4, PDF 1.4.
- 이 PC 에는 한컴 2020 · 2024 가 없다. [기준 PDF 인쇄 계약](../../../manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)은 2020 · 2024 Print 를 공식 기준으로 하고 2022 출력은 공식 비교에서 뺀다. 이 PDF 는 **참고 기준**이며, 2020 · 2024 Print 와의 대조는 하지 않았다.
- 인쇄본의 작성자 칸(Info `Author`, XMP `dc:creator`)에 Windows 계정 이름이 들어가 같은 길이의 공백으로 바꿨다(두 곳 16 바이트, 파일 크기 · xref 그대로). 바꾸기 전후를 `pdftoppm -r 96` 으로 그린 PNG 는 바이트 단위로 같다.
- 한/글 2022 에서 206 과 0 은 같은 자리에 그린다(1쪽 글 기준선 제목 줄 427.3 · 표 1행 463.4 · 표 5행 652.8 · 표 뒤 문단 688.9pt, 두 PDF 같음).

## Visual Sweep

- 측정: 2026-12-17, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`, 판정값 `silhouette_raw_match_percent`.
- 환경: Windows 호스트의 Docker Desktop Linux 컨테이너(Debian trixie, Rust 1.93.1, Node 22, wasm-pack 0.15.0, Chromium 156). 설치 글꼴은 `fonts-dejavu-core` 뿐이고, 문서 글꼴 함초롬바탕 · 함초롬돋움(이 PC 에 설치된 `HANBatang` · `HANBatangB` · `HANDotum` · `HANDotumB`)을 `RHWP_FONT_PATH`(Native)와 `--font-path`(fresh WASM)로 같은 폴더에서 공급했다. 글꼴 파일은 저장소에 넣지 않았다.
- 기준: upstream/devel `33a27b227f` — Native Skia(`--profile release-test --features native-skia`) `55cc0381f99d6e39…`, fresh WASM `4ffe5f64cc6e8581…`.
- 후보: 코드 head `4c1094ede3` — Native Skia `0d7aed074756ef56…`, fresh WASM `032231666abc2858…`.

| 입력 | 쪽 | Native 기준 → 후보 | fresh WASM 기준 → 후보 |
| --- | ---: | --- | --- |
| offset-206 | 1 | 31.48 → **100.00** | 31.47 → **100.00** |
| offset-0(대조군) | 1 | 100.00 → 100.00 | 100.00 → 100.00 |

rhwp 쪽수와 PDF 쪽수는 모든 실행에서 같다(`document_page_counts`). TSV: `tsv/<base|head>/<native|wasm>/<입력>_silhouette.tsv`.

## 대표 이미지

- `tac-table-text-host-offset-206-p001-<base|head>-<native|wasm>-review.png`: 왼쪽 rhwp · 가운데 한/글 2022 Print · 오른쪽 차이(파랑 rhwp 만, 빨강 PDF 만).
- `tac-table-text-host-offset-206-p001-head-<native|wasm>-overlay.png`: 후보와 PDF 의 겹침.
- `tac-table-text-host-offset-206-p001-zoom.png`: 같은 96dpi 영역(제목 줄 ~ 표 뒤 문단)을 2배로 키운 한/글 2022 Print · 기준 Native · 기준 fresh WASM · 후보 Native · 후보 fresh WASM.

판독: 기준은 제목 줄 아래를 표 줄 높이만큼 비우고 표를 그 아래에 그려 표 4 · 5행과 표 뒤 문단이 쪽 밖으로 나간다. 후보는 Native · fresh WASM 모두 표가 제목 줄 바로 아래에서 시작하고, 행 경계 · 칸 글 · 표 뒤 문단이 PDF 와 같은 자리에 온다. 남는 차이는 표 안쪽 선의 굵기 · 색(한/글은 안쪽 선을 바깥 선보다 가늘고 옅게 그린다)이며 2px 실루엣 안이고, 오프셋 0 대조군에서도 같다.

## 편람 HWPX Native 383쪽(`--handbook-gate`)

같은 컨테이너 · 같은 명령으로 고정 devel(`33a27b227f7ef09c0f1fc8d4f860d5320bef4718`)과 후보(`4c1094ede38713d1a98d762183fb41bc0f7a0cb1`)를 돌렸다. 둘 다 `re_review_required` 이고 하락 쪽은 272쪽 하나(정본 100.00 → 97.74)다. 130쪽은 99.97, 나머지 381쪽은 100.00 이다.

- `handbook/base-native-silhouette.tsv` · `handbook/head-native-silhouette.tsv`: 두 파일은 바이트 단위로 같다(SHA-256 `4b77abbbe01dbf4359d93e831436f1060118f4209c0b7d1fc9a5fa46190f704a`).
- `handbook/base-gate.json` · `handbook/head-gate.json`: gate 판정과 내려받은 공개 웹폰트(URL · SHA-256).
- rhwp PNG 383장의 SHA-256 이 devel 과 후보에서 모두 같다(목록의 SHA-256 `4c1087ec2268e24f506369bfe1461c088cfc8c7d4cafb7bc451a14213daf1d9e`).
- `handbook/handbook-p272-linebreak-zoom.png`: 272쪽 첫 글머리 문단을 2배로 키운 rhwp(devel · 후보 같음)와 기준 PDF. 둘째 줄 끝이 rhwp «창구 마 / 련», PDF «창구 / 마련» 이다. 같은 바이너리에서 `--compat 2024` 만 빼면 PDF 처럼 나누고, 글꼴 공급 인자를 빼도 결과가 같다.
