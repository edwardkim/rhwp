# 부록 표지와 본문을 검증한 파일

[입력과 인쇄 기록, 쪽별 판독](../../../../pdf/docs1095/1057198.md) · [한컴 2024 인쇄 작업과 글꼴 해시](../../../../pdf/docs1095/1057198-print.json)
· [글꼴 공급 설정](../../../../pdf/docs1095/1057198-fonts.json)

## 실행 조건

Linux, 96 DPI, Print 프로필에서 색상 경계 보정 전 2px 실루엣 일치율을 비교했다.
수정 후 파일은 저장 경로까지 고친 제품 소스로 다시 만들었다. 최초 인쇄 기록의
`094db08e06`과 최종 제품 소스의 부록 전쪽 PNG와 TSV가 경로별로 동일하다.
이후 Studio에서 SVG 크기를 판정하는 방식을 수정했다. Native와 WASM 빌드에 사용한 Rust 소스는 같다.

| 빌드 | 소스 | Native SHA-256 | 최적화한 WASM SHA-256 |
|---|---|---|---|
| 기준 | `a9d15578607feb54139c52fb5f0808f01454e95c` | `9d4c6c90484940484a3f0ce75ddaf9713194a7bc99a0d6daf7d3b8830c6c791e` | `941270140a18a5503d7d6618c3dc5481a3a5eeaca64fa5221795b9b6f53a22de` |
| 수정 | `cc0d80ff024dfad45e9afa49058475146af6473a` | `4cfa40979e70e4f0cba7cfa3b13464deff246de100dba8c188e899c61b2bb47f` | `aa3aaa20b9b066a43bb21caf7ba6592c33a5d5310bc373f9d922e290845a073d` |

Native는 `cargo build --locked --profile release-test --features native-skia --bin rhwp`로 빌드했다.
WASM은 Docker Compose의 `wasm` 서비스에서 wasm-pack과 wasm-opt로 빌드했다.
아래 명령에서 `RHWP_BIN`과 `WASM_PKG`는 표의 같은 소스에서 빌드한 경로다.
`FONT_DIR`에는 인쇄 기록의 글꼴을 공급하고 추가 웹폰트는 `--font-path`를 반복해 지정했다.
Native 부록 측정은 WASM 인수를 빼고 별도 출력 경로에서 실행했다.

```bash
python3 scripts/visual_sweep.py --silhouette-only --pages 1-56 --compat 2024 --dpi 96 \
  --key appendix --hwp samples/docs1095/1057198.hwp --pdf pdf/docs1095/1057198-2024.pdf \
  --font-environment pdf/docs1095/1057198-fonts.json --font-path "$FONT_DIR" \
  --rhwp-bin "$RHWP_BIN" --wasm-pkg "$WASM_PKG" --page-workers 3 --out output/pr-review/docs1095/wasm
python3 scripts/visual_sweep.py --handbook-gate --font-path "$HANBATANG_DIR" \
  --rhwp-bin "$RHWP_BIN" --page-workers 4 --out output/pr-review/docs1095/handbook
python3 scripts/visual_sweep_contributor.py --rhwp-bin "$RHWP_BIN" --wasm-pkg "$WASM_PKG" \
  --out output/pr-review/docs1095/contributor-gate
```

편람 HWPX는 정본 383쪽과 대조했고 공통 보호 문서는 저장소의
[설정](../../../../scripts/data/contributor_visual_gate.json)을 따랐다.
결재문서 36382669는 기존 HWPX 저장 검사 대조군이다. 한컴바탕을 공급하고 2024 호환으로 8쪽을 검사했다.
기준과 수정본의 PNG와 TSV가 같아서 경로별로 한 벌씩 보존했다.

## 원본과 독립 인쇄본

| 파일 | 바이트 | SHA-256 |
|---|---:|---|
| [1057198.hwp](<../../../../samples/docs1095/1057198.hwp>) | 323,584 | `0fa361e9551ca44466fe8b76fee3574bd6e14c4a55f7698aefe01421b019d123` |
| [1057198-2024.pdf](<../../../../pdf/docs1095/1057198-2024.pdf>) | 624,192 | `f387f574c8363a550dcb1aebde1ba92519dab2420207ed5abb6333e3f88f0496` |
| [36382669_결재문서본문_’26년 제3차 강사선정 심의회 운영결과.hwpx](<../../../../samples/hwpx/opengov/36382669_결재문서본문_’26년 제3차 강사선정 심의회 운영결과.hwpx>) | 1,480,456 | `0f2ae84c476985c6966a1950b8339d339b5099dc3d3d7bc915e7a99823edc524` |
| [36382669_instructor_selection_result-2024.pdf](<../../../../pdf/issue7702/36382669_instructor_selection_result-2024.pdf>) | 282,447 | `8fcbf5353a6497ee0674aa781c1434c86db279acda2f0354998a95d420f64f6a` |
| [2025 행정업무운영 편람(최종).hwpx](<../../../../samples/2025 행정업무운영 편람(최종).hwpx>) | 13,639,865 | `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6` |
| [2025 행정업무운영 편람(최종)-hwpx-kopub-2024.pdf](<../../../../pdf/2025 행정업무운영 편람(최종)-hwpx-kopub-2024.pdf>) | 4,692,840 | `299cb2d994bba8b63f78b681bd74580286e298f25689b4ff4f40c66c54bfa85e` |
| [re-03-latin-only-hancom.hwp](<../../../../samples/re-03-latin-only-hancom.hwp>) | 9,216 | `52b8da3a7cd5625a5e9624aaa532be5faa29d9fc0fc96cc982109729d53cb09f` |
| [re-03-latin-only-hancom-hwp-2020.pdf](<../../../../pdf/re-03-latin-only-hancom-hwp-2020.pdf>) | 11,752 | `d82ea49f681c651d090a11f58ffb9db1a0ae2e37ff71b016400870432f7e53e3` |
| [angle-2400.hwpx](<../issue_8371/angle-narrow/angle-2400.hwpx>) | 6,848 | `16accd1b849e2c8e90071b0979df8d9bbf7ad0b4d265a3a6ad73c40bd32c5de5` |
| [angle-2400-2020.pdf](<../issue_8371/angle-narrow/angle-2400-2020.pdf>) | 10,328 | `c6f881cfc1fc0412ae39152526ab8259dc51d4520494bbb8527b08aa2db76712` |
| [pic-crop-01.hwp](<../../../../samples/pic-crop-01.hwp>) | 131,072 | `3b5afbe4cdb18faa49452a9cbed770d5caa27aed2f83b708e9ab8516c65ebf4c` |
| [pic-crop-01-2022.pdf](<../../../../pdf/pic-crop-01-2022.pdf>) | 19,211 | `4ae5f6f8bc308bedf16fbca139de448c42d29b42bbba22221f4a1acc9694c4d3` |
| [shape-group-02.hwp](<../../../../samples/shape-group-02.hwp>) | 16,384 | `12a4b4962a57b4d292d23a1809255ddb7e8400af4dc7884c5bcb7b4767a6628f` |
| [shape-group-02-hwp-2020.pdf](<../../../../pdf/shape-group-02-hwp-2020.pdf>) | 89,651 | `ab759c9c2031f4a6fe64c75381a2c5dbf215777a98b1b0b7cd0243f801662dc7` |

## 전체 페이지 TSV

측정별 `silhouette_manifest.json`의 `tsv_sha256`을 원본 및 제출 파일의 SHA-256과 대조했다.
아래 링크는 헤더와 모든 쪽의 측정값을 담은 파일이다.

| 대상 | 출력 | 쪽수 | 파일 | 바이트 | SHA-256 |
|---|---|---:|---|---:|---|
| 1057198 | native-skia | 56 | [1057198-before-native.tsv](<../../../../pdf/docs1095/1057198-before-native.tsv>) | 1,246 | `7790572c4552602afefc0d9474b12fe0807943cc1f47bbe32998552f16acf48d` |
| 1057198 | native-skia | 56 | [1057198-native.tsv](<../../../../pdf/docs1095/1057198-native.tsv>) | 1,244 | `1c8896c4edbf528748f51168793601e73142240483f6587988293d6c695cb654` |
| 36382669 | native-skia | 8 | [36382669-native.tsv](<../../../../pdf/docs1095/36382669-native.tsv>) | 258 | `5b58b226312497040c3b4a56d8cb40977f4e2a7d60abdbbf91ece45b7100d4a7` |
| 1057198 | wasm-canvas2d | 56 | [1057198-before-wasm.tsv](<../../../../pdf/docs1095/1057198-before-wasm.tsv>) | 1,246 | `4f6885319bfac54f1d25323c8d3fe046a719cb3fe503a4273b2b69c4eec2bd99` |
| 1057198 | wasm-canvas2d | 56 | [1057198-wasm.tsv](<../../../../pdf/docs1095/1057198-wasm.tsv>) | 1,244 | `83db986d37b7a64ee2e19f232f8a3665415ffc954c92b696718fcdc9d857a530` |
| 36382669 | wasm-canvas2d | 8 | [36382669-wasm.tsv](<../../../../pdf/docs1095/36382669-wasm.tsv>) | 258 | `10354fd164bcea4e656b42b33d83a8d7d7efb1959e957180015dafa452e7c1f5` |
| 1057198 | native-skia | 383 | [1057198-handbook.tsv](<../../../../pdf/docs1095/1057198-handbook.tsv>) | 8,428 | `261cbaa3c053a992e7058701416c4b38fb504bef61e8df22e44e5c5e7fb9a590` |
| re-03-latin-only-hancom | native-skia | 1 | [silhouette.tsv](<native/re-03-latin-only-hancom/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| re-03-latin-only-hancom | wasm-canvas2d | 1 | [silhouette.tsv](<wasm/re-03-latin-only-hancom/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| angle-2400 | native-skia | 1 | [silhouette.tsv](<native/angle-2400/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| angle-2400 | wasm-canvas2d | 1 | [silhouette.tsv](<wasm/angle-2400/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| pic-crop-01 | native-skia | 1 | [silhouette.tsv](<native/pic-crop-01/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| pic-crop-01 | wasm-canvas2d | 1 | [silhouette.tsv](<wasm/pic-crop-01/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| shape-group-02 | native-skia | 1 | [silhouette.tsv](<native/shape-group-02/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| shape-group-02 | wasm-canvas2d | 1 | [silhouette.tsv](<wasm/shape-group-02/silhouette.tsv>) | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |

## Studio에서 부록 표지 확인

2026-12-21 KST에 Chrome의 로컬 글꼴 접근을 허용하고 원본 첫 쪽을 Screen 프로필로 열었다.
아래 표는 CanvasKit 기본 모드의 소프트웨어 표면이다. 이 화면 검사는 위 Print 측정과 구분한다.

| 기준 devel | 수정 후 (SVG 크기 판정 `09b125d4e8`) |
|---|---|
| ![제목이 겹치고 앞 표의 학교 그림이 빠진 표지](studio/before.png) | ![부록 제목과 학교 그림이 보이는 표지](studio/after.png) |

EMF에서 변환한 SVG(`bin:0:1:src`)의 크기는 656.39×1121.47이다.
브라우저가 보고한 656×1121과 헤더에서 올림한 657×1122가 달라 두 CanvasKit 모드 모두
`imageDecodeFailed`를 기록했다. 자원 한도는 올림값으로 계산하고 디코딩된 크기는 원본 두 축에서 구한 반올림값도 허용했다.
기본·호환 모드는 요청한 백엔드에서 그림 실패가 0건이었고 Canvas2D에서도 부록 제목과 학교 그림을 확인했다.
