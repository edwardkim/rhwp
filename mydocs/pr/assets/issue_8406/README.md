# #8406 PDF 편집 가져오기 본문 위·아래 끝과 1단 단 정의 저장 증적

- 측정 source: `83775f9bfa`(base `upstream/devel` `a6f8fafae3` 위 fix 두 개와 증적). rebase 전 base `bf6a2bea11` 측정값과
  TSV·review·overlay PNG 가 바이트까지 같고, 가져온 HWP 여섯 건도 바이트까지 같다.
- Native: `cargo build --locked --release --features native-skia`, `rhwp.exe` SHA-256
  `816c3732b22ad2d7c18a7a77bd1956da725cac5c83453b25d3cb558836f7ae1a`.
- fresh WASM: `scripts/wasm-pack-locked.sh --target web --out-dir pkg`, `rhwp_bg.wasm` SHA-256
  `bdf6e3337fa22d87590d15ee6ef95ce62ed603a655f7c657b85169748d3ec356`.
- 측정: `scripts/visual_sweep.py --silhouette-only --dpi 96`, `RHWP_FONT_PATH` 없음(Windows 11 설치 글꼴),
  Chrome `VISUAL_SWEEP_CHROME`.

## 입력과 기준

| 키 | 원본 PDF(한/글 2020 출력, 1쪽) | 가져온 HWP | 한/글 2024 Print(MCP `13.0.0.4225`, 1쪽) |
|---|---|---|---|
| short | `samples/issue7688/reference/short-2020.pdf` | `inputs/short-editable.hwp` | `pdf/issue8406/short-editable-2024.pdf` |
| compound | `samples/issue7688/reference/compound-2020.pdf` | `inputs/compound-editable.hwp` | `pdf/issue8406/compound-editable-2024.pdf` |
| sizes1 | `samples/issue7688/reference/sizes-1-2020.pdf` | `inputs/sizes1-editable.hwp` | `pdf/issue8406/sizes1-editable-2024.pdf` |
| sizes2 | `samples/issue7688/reference/sizes-2-2020.pdf` | `inputs/sizes2-editable.hwp` | `pdf/issue8406/sizes2-editable-2024.pdf` |
| widths | `samples/issue7688/reference/widths-2020.pdf` | `inputs/widths-editable.hwp` | `pdf/issue8406/widths-editable-2024.pdf` |
| shapegroup | `samples/issue7688/reference/shape-group-2020.pdf` | `inputs/shapegroup-editable.hwp` | `pdf/issue8406/shapegroup-editable-2024.pdf` |

가져오기 명령: `rhwp import-pdf <원본.pdf> <키>.hwp --layout editable`.

수정 전 대조: `inputs/short-editable-before.hwp`(`bf6a2bea11` 가져오기, rhwp 2쪽)와 그 한/글 2024 Print
`pdf/issue8406/short-editable-before-2024.pdf`(5쪽, 글자마다 줄 바꿈), 쪽 모음 `short-before-hancom2024.png`.

## 결과

`native/` · `wasm/` 아래 `hancom2024/`(한/글 2024 Print 대비)와 `source2020/`(원본 PDF 대비)에
키별 `silhouette.tsv` 원본을 그대로 둔다. 여섯 입력 모두 1쪽이고 네 조합 모두 100.00% 이다.

대표 review·overlay: `short-review-native.png`, `short-overlay-native.png`, `short-review-wasm.png`,
`short-overlay-wasm.png`(한/글 2024 Print 대비).

## samples PDF 전체 회귀(편집 가져오기, Native)

`samples/` 아래 PDF 93건을 base(`a6f8fafae3`, exe SHA-256 `186d7a65…2cff`)와 후보로 각각 `import-pdf --layout editable` 했다.

- 저장본이 바이트까지 같은 13건 외에, 쪽수가 같은 문서는 모든 쪽의 원본 PDF 대비 raw 실루엣이 base 와 같다(하락 0).
- 쪽수가 바뀐 27건: 25건이 원본 PDF 쪽수와 같아졌고(모두 base 보다 1쪽 적음), 2건은 원본에 가까워졌다
  (`2022년 국립국어원 업무계획.pdf` 44→43, 원본 35 / `hwpx/form-002.pdf` 15→12, 원본 10).
- 원본과 쪽수가 같아진 25건은 base 에서는 쪽수가 달라 측정할 수 없었다. 후보 최저값 중 98% 미만인
  `21868765_별표2_보건소_분장사무.pdf`(45.46)·`hwpx/form-01-2024.pdf`(71.99)·`issue6938/mixed_chart.pdf`(93.69)·
  `issue7190/36473713_leading_control_lines-2020.pdf`(92.80)·`issue7406/7406_OLE__CHART.pdf`(97.25)·
  `issue7688/reference/equation-inline-2020.pdf`(97.36)·`pua-test.pdf`(96.77)은 표·차트·수식 인식이 원본과 다른
  가져오기 한계로, 이 수정 범위(쪽 넘침) 밖이다.

## 필수 게이트(`83775f9bfa`)

fmt·native/wasm32/workspace all-targets Clippy·workspace build·manifest `--check --base-ref a6f8fafae3` 통과.
nextest release-test 14461건 중 14459 통과, 실패 2건 `issue_7765_current_source_frames::{completed_current_object_frame_keeps_the_next_table_print_origin, final_fragment_keeps_the_empty_line_box_inside_its_print_border}`
은 base `a6f8fafae3` 에서도 같다(해당 문서 `samples/86712_regulatory_analysis.hwp` 27~33쪽 render tree 가 base·후보 exe 에서 같음,
문서의 단 정의는 모두 bit 12 on 이라 파서 변경 비해당). Native Skia lib + CI 통합 모듈 21개 통과.
`--handbook-gate` 편람 HWPX Native 383쪽 최저 99.97%(100.00% 381쪽) 통과, 기여자 공통 검사 passed.

## SHA-256

```
e4f9289ee475a063104e943afb296e5e4b06f387dca672e0e83a4c9d3bd19138 inputs/compound-editable.hwp
1f2a39a0652ceb9dbd4e55ff7c74d6730ec942d193b42b2440c25533c8ae5ae4 inputs/shapegroup-editable.hwp
9701a4d28cc08cd2474786c212ddad659697436cfeffe45124fb25fe1a710981 inputs/short-editable-before.hwp
e2a62bb6d014a2e9bf9440202c33d1625ac3fce3fd10e23ca927d4b6dd8c5d1d inputs/short-editable.hwp
fb0321284c9f05e38f56fa7522b138ff1971a6b439b7fcc029591fcd51799ba1 inputs/sizes1-editable.hwp
4c36ff24ed1298002c410b232b9a06f3e3d56da86bc3093f8ff7ab79bcadded7 inputs/sizes2-editable.hwp
7e5a0e4b36471487c4cd5a319c2436676c06ce75201a2b467f36d0275cec57a8 inputs/widths-editable.hwp
b618951ef352b04f2e8e0747e5951ea2f55328b8722838629b930a8b05756e05 pdf/issue8406/compound-editable-2024.pdf
50bfdf545427416f93be6c57c8477dfbf03f24c82e9b6543e6c5ea9017921b2d pdf/issue8406/shapegroup-editable-2024.pdf
ec766b10eb9ecc115daad92f73ae109062ba9c0d079f6f4aafaaf87c93d1d198 pdf/issue8406/short-editable-2024.pdf
cdab247d1d8a9deb351818714af1e831ba98cce1d072c23e58d1f19096e7ada1 pdf/issue8406/short-editable-before-2024.pdf
a064083eb1f949686bfcc44da149bafa060c433e2bea6474304718350040191b pdf/issue8406/sizes1-editable-2024.pdf
21a968589946d880ac5f6e35eed622209514d3b169f08f8081842ed2b4b63420 pdf/issue8406/sizes2-editable-2024.pdf
64f1185989930cd7daefa21fcbf34cd0c8abe82dd6fef5cbd3eba0e4881cc8e7 pdf/issue8406/widths-editable-2024.pdf
```
