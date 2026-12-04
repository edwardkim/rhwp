# #8406 PDF 편집 가져오기 본문 위·아래 끝과 1단 단 정의 저장 증적

- 측정 source: base `upstream/devel` `bf6a2bea11` + fix 커밋 `acfa5ecf97`(이 증적 커밋 직전).
- Native: `cargo build --locked --release --features native-skia`, `rhwp.exe` SHA-256
  `a3ea55eaad704808f8820e596cb7cad8f51ed4dcf64989e2638d7e3ca51cef2f`.
- fresh WASM: `scripts/wasm-pack-locked.sh --target web --out-dir pkg`, `rhwp_bg.wasm` SHA-256
  `8551d7ed70b201f4dec276b4970233c7001920855ebee8521b5dc7653f315a61`.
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

## SHA-256

```
989c4a006b99c369e013ccac48b7852b209d7426abd19e9cc0c6f7ec6b083c2c inputs/compound-editable.hwp
20882197086288b660027e3760dbc10ba02cf24d7d842cbc6b24ce82ae9cbebd inputs/shapegroup-editable.hwp
9701a4d28cc08cd2474786c212ddad659697436cfeffe45124fb25fe1a710981 inputs/short-editable-before.hwp
790c7bfabfb96a81fe2a7fc0891eb809ac5522abceeb0b1aff440861746f523d inputs/short-editable.hwp
400113c3ed1ec90811b62f98069e6fa0af52db7941d61208612642ba101ab9cc inputs/sizes1-editable.hwp
15d14bd07b53d4778ae8d7ac055b92ccb6db78b961a7bb13741541a0a90b3d1a inputs/sizes2-editable.hwp
348d979b993bd5e06a07d32800de021c9d5c4a9ed17bbc537fad58ebd78cf106 inputs/widths-editable.hwp
a1fa7dfb9990c50728c9c79f0ff3e12631a725dfab3bed2f67f4f732f4598920 pdf/issue8406/compound-editable-2024.pdf
41b5a548690c6ca6118946fea1444b82aaee2a7e8d85ee7c0e87d25277dd54f1 pdf/issue8406/shapegroup-editable-2024.pdf
42ed685aba955c5250c87a572d1976e9c1ca46b569f5f5d36840308c53217f75 pdf/issue8406/short-editable-2024.pdf
cdab247d1d8a9deb351818714af1e831ba98cce1d072c23e58d1f19096e7ada1 pdf/issue8406/short-editable-before-2024.pdf
826793ec2002af7ab31f221b2dcaa9809d23b1bd236c2531b0072a4fe681e5a3 pdf/issue8406/sizes1-editable-2024.pdf
ddb407e423bebbfe37948bacde5288f3368cde46e2d183cf289786be31f38066 pdf/issue8406/sizes2-editable-2024.pdf
c3cda27def51702609228beb412ebe0d16d0e76dbffe47a02278979bb3c8482e pdf/issue8406/widths-editable-2024.pdf
```
