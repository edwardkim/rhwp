# #10692 증적 — 함께 다음 쪽으로 넘어가는 자리차지 그림

## 입력

| 파일(`samples/issue10692/`) | 내용 | SHA-256 |
| --- | --- | --- |
| `deferred-pictures-two.hwpx` | 재현. 그림 둘이 서로 다른 빈 문단에 있고 함께 넘어간다 | `3ca5c7df97136a80435fbc922ce8513f195bcc5bf23683b2549a2ce52daefa6a` |
| `deferred-pictures-three.hwpx` | 재현. 그림 셋 | `38ad5d9c565f0039d15b6a53b01ddd3a6e50f8822c85d95827421ce556336652` |
| `deferred-pictures-same-paragraph.hwpx` | 재현. 한 문단에 그림 둘 | `e5cf995358151f271b632d9b7c68bb305bd8f3ec278b89a81414eb8510b26306` |
| `deferred-pictures-sum-over-page.hwpx` | 재현. 두 그림의 높이 합이 한 쪽을 넘는다 | `e896682f7b09d235fa05765d1a437483ed93053bc27cd604cda3091bb2b63a5d` |
| `deferred-pictures-side-by-side.hwpx` | 대조군. 한 문단의 두 그림이 가로로 떨어져 있다 | `3c3da053f238bbef995bd32293ab761dbdc397b1823b6e94ff460eb9f6459d4b` |
| `deferred-pictures-allow-overlap.hwpx` | 대조군. 두 그림 모두 겹침 허용 | `0bc41ff4ac1828b40be0d1b56424e9778de93cb56fe127538d779a2e8801d856` |
| `deferred-pictures-first-allows-overlap.hwpx` | 대조군. 앞 그림만 겹침 허용 | `d14f29397a0cbe9785acc31f1d873aa73562cbe0bd088e34e233bdc52c14259b` |
| `deferred-picture-one-control.hwpx` | 대조군. 넘어가는 그림이 하나(#8660) | `d4c70c807f716f092eab4a4e5adcd157bf0c59ed15ee511d2b644c8d73f16b80` |

여덟 파일은 [`make_deferred_pictures.py`](make_deferred_pictures.py)가 만든 합성 문서이고 글 · 그림은 지어낸 것이다. 그림은 모두 문단 기준 · 위 정렬 · 쪽 영역 안으로 제한이고, 남은 높이보다 커서 그림만 다음 쪽으로 넘어간다.

## 기준 PDF(참고 기준)

| 파일(`pdf/issue10692/`) | SHA-256 | 쪽 |
| --- | --- | ---: |
| `deferred-pictures-two-2022.pdf` | `92b96e8dff719f838d2a627aaa4f68293f32b1c9b1016e55182dd74767e692ec` | 2 |
| `deferred-pictures-three-2022.pdf` | `57ca10f5aebd8023b74dc7fa3a1b37d6a368dd9623959a1ac8a7f2c84f83afc8` | 2 |
| `deferred-pictures-same-paragraph-2022.pdf` | `a3c02b069ae43a26d3ec68738f15b9ae56339e34062c3674152085e15976d6f1` | 2 |
| `deferred-pictures-sum-over-page-2022.pdf` | `0f57ef37a5554be92f73bda6cfa29fa0621b533854ea5173e75887ec54468892` | 3 |
| `deferred-pictures-side-by-side-2022.pdf` | `4b15059c68165f0b5a834d63477ab2bbcf255447e7b414e09a2eeab27d257aa6` | 2 |
| `deferred-pictures-allow-overlap-2022.pdf` | `bf32848963f371a388e5d408845ff509faca3c36b116fb92c6ce84188da30285` | 2 |
| `deferred-pictures-first-allows-overlap-2022.pdf` | `f02405ddcfe259b61b0f350aadec5a56b07e3e346acfad294d78d9e6bf01ddfb` | 2 |
| `deferred-picture-one-control-2022.pdf` | `e53638b0e9b5ac937cf65add025a76f41e0739264e4acd35f2018cd2d11bce6e` | 2 |

- 출력: Windows 11 Pro, 한/글 2022 12.0.0.4645, **파일 → 인쇄 → `Hancom PDF` 프린터**(자동화 `Print` 동작, 전체 문서 · 1부 · 기본 배율 · 한 쪽씩). `pdfinfo`: Creator `Hwp 2022 12.0.0.4645`, Producer `Hancom PDF 1.3.0.550`, A4, PDF 1.4.
- 이 PC 에는 한컴 2020 · 2024 가 없다. [기준 PDF 인쇄 계약](../../../manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)은 2020 · 2024 Print 를 공식 기준으로 하고 2022 출력은 공식 비교에서 뺀다. 이 PDF 는 **참고 기준**이며, 2020 · 2024 Print 와의 대조는 하지 않았다.
- 인쇄본의 작성자 칸(Info `Author`, XMP `dc:creator`)에 Windows 계정 이름이 들어가 같은 길이의 공백으로 바꿨다(파일 크기 · xref 그대로).

## Visual Sweep

- 측정: 2026-12-24, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`, 판정값 `silhouette_raw_match_percent`.
- 환경: Windows 호스트의 Docker Desktop Linux 컨테이너(Debian trixie, Rust 1.93.1, Node 22, wasm-pack 0.15.0, Chromium 156). 설치 글꼴은 `fonts-dejavu-core` 뿐이고, 문서 글꼴 함초롬바탕 · 함초롬돋움(이 PC 에 설치된 `HANBatang` · `HANBatangB` · `HANDotum` · `HANDotumB`)을 `RHWP_FONT_PATH`(Native)와 `--font-path`(fresh WASM)로 같은 폴더에서 공급했다. 글꼴 파일은 저장소에 넣지 않았다.
- 기준: upstream/devel `0f0eeca90fdb6a8a8c227652cffaa60c79a7e958` — Native Skia(`--profile release-test --features native-skia`) `d1d06e785a497047…`, fresh WASM `df52e5a7d69f28a6…`.
- 후보: 코드 head `53ad5ed923102e9629343e5e5e78b1496641a563` — Native Skia `b187690d44ec4974…`, fresh WASM `969d642d8f2fe591…`.

| 입력 | 쪽 | Native 기준 → 후보 | fresh WASM 기준 → 후보 |
| --- | ---: | --- | --- |
| `deferred-pictures-two` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-two` | 2 | 53.20 → **100.00** | 53.20 → **100.00** |
| `deferred-pictures-three` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-three` | 2 | 37.67 → **100.00** | 37.67 → **100.00** |
| `deferred-pictures-same-paragraph` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-same-paragraph` | 2 | 52.78 → **100.00** | 53.17 → **100.00** |
| `deferred-pictures-sum-over-page` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-sum-over-page` | 2 | 99.67 → **100.00** | 99.67 → **100.00** |
| `deferred-pictures-sum-over-page` | 3 | 없음(쪽수 모자람) → **100.00** | 없음(쪽수 모자람) → **100.00** |
| `deferred-pictures-side-by-side` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-side-by-side` | 2 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-allow-overlap` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-allow-overlap` | 2 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-first-allows-overlap` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-pictures-first-allows-overlap` | 2 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-picture-one-control` | 1 | 100.00 → 100.00 | 100.00 → 100.00 |
| `deferred-picture-one-control` | 2 | 100.00 → 100.00 | 100.00 → 100.00 |

- 후보의 쪽수는 모든 입력에서 PDF 와 같다. 기준은 `deferred-pictures-sum-over-page` 가 2쪽(PDF 3쪽)이다. TSV: `tsv/<base|head>/<native|wasm>/<입력>_silhouette.tsv`.
- `deferred-pictures-same-paragraph` 의 기준값은 실행마다 달라질 수 있다. devel 은 한 문단의 그림 자리를 `HashMap` 순회 순서로 적용해 뒤 글의 위치가 바뀐다(Native 52.78 과 fresh WASM 53.17 의 차이). 후보는 같은 입력을 여러 번 그려도 같다.

## 대표 이미지

- `<입력>-pNNN-<base|head>-<native|wasm>-review.png`: 왼쪽 rhwp · 가운데 한/글 2022 Print · 오른쪽 차이(파랑 rhwp 만, 빨강 PDF 만, 주황 양쪽 다름).
- `<입력>-pNNN-head-<native|wasm>-overlay.png`: 후보와 PDF 의 겹침.
- 위 그림은 TSV 를 낸 실행의 rhwp · PDF PNG 에 `visual_sweep.py` 의 `make_overlay_page` · `make_compares` · `make_review_panels` 를 불러 만들었다. 그림에 적힌 판정값은 TSV 와 같다.
- `deferred-pictures-two-p002-zoom.png`: 같은 96dpi 영역(두 그림의 경계 ~ 뒤 글)을 2배로 키운 한/글 2022 Print · 기준 Native · 기준 fresh WASM · 후보 Native · 후보 fresh WASM.

판독: 기준은 넘어간 그림을 모두 2쪽 맨 위에 겹쳐 그리고, 뒤 글을 마지막 그림 하나의 높이만큼만 내린다. 후보는 Native · fresh WASM 모두 그림이 문서 순서대로 맞닿아 쌓이고 뒤 글이 마지막 그림 아래에서 시작하며, 합이 한 쪽을 넘으면 둘째 그림이 3쪽 맨 위에 온다. 남는 차이는 맞닿은 두 그림 사이의 1px 옅은 선(소수 좌표의 가장자리 보간)으로 2px 실루엣 안이다.

## 편람 HWPX Native 383쪽(`--handbook-gate`)

같은 컨테이너 · 같은 명령으로 고정 devel(`0f0eeca90fdb6a8a8c227652cffaa60c79a7e958`)과 후보(`53ad5ed923102e9629343e5e5e78b1496641a563`)를 돌렸다. 둘 다 `re_review_required` 이고 정본보다 내려간 쪽은 258쪽 하나(정본 100.00 → 99.99)다. 100.00 이 아닌 쪽은 130쪽 99.97 · 258쪽 99.99 이고 나머지 381쪽은 100.00 이다.

- `handbook/base-native-silhouette.tsv` · `handbook/head-native-silhouette.tsv`: 두 파일은 바이트 단위로 같다(SHA-256 `4fec7c41c4418aad4be585a7886d9cb896f16d70762465b48b1519511208f98e`).
- `handbook/base-gate.json` · `handbook/head-gate.json`: gate 판정과 내려받은 공개 웹폰트(URL · SHA-256).
- rhwp PNG 383장의 SHA-256 이 devel 과 후보에서 모두 같다. 258쪽의 하락은 이 변경이 만든 차이가 아니다.
