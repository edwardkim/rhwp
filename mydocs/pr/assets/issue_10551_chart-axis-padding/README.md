# issue_10551_chart-axis-padding: 자동 값축 끝 여유 5% 의 시각 증적

Issue: #10551

## 입력과 기준 Print PDF

| 입력 | SHA-256(앞 16자) | 기준 PDF | SHA-256(앞 16자) |
| --- | --- | --- | --- |
| `samples/issue5447/누적세로막대형-계열삭제.hwp` | `3285f6a41e8519f4` | `pdf/issue5447/누적세로막대형-계열삭제-hwp-2020.pdf` | `94ca31f59aae6390` |
| `samples/issue5447/누적세로막대형-계열삭제.hwpx` | `82e52e3e5d4b7507` | `pdf/issue5447/누적세로막대형-계열삭제-hwpx-2020.pdf` | `3f0314b4229489d0` |
| `samples/issue5652/누적세로막대형-계열삭제.hwp` | `2a76d9703440b88b` | `pdf/issue5652/누적세로막대형-계열삭제-hwp-2020.pdf` | `a96bb7f136d71dda` |
| `samples/issue5652/누적세로막대형-계열삭제.hwpx` | `5f99f8dd6928a512` | `pdf/issue5652/누적세로막대형-계열삭제-hwpx-2020.pdf` | `484e37fa7c944d4a` |

기준 PDF 는 저장소에 있는 것을 그대로 썼다(630a598672 추가, `tools/oracle_public/oracle_pairs.json` 의
`hancomVersion: "2020"`). `pdfinfo`: `Creator: Hwp 2022 0.0.0.0`, `Producer: Hancom PDF 1.3.0.550`,
1쪽, A4. 조판 세대는 `--compat 2022`.

## 실행 환경

- macOS 26.5.1 (arm64), Python 3.12 venv, pypdfium2 5.13.0(PDFium 153.0.7999.0), Node.js 26.12.1
- base: devel `4834687802133464f826036681cbf48dc55bcab1`, `scripts/review_base_tools.py` 로 만든
  Native Skia release CLI(SHA-256 `9be30c1fb2dacd75…`)와 release web 패키지(`rhwp_bg.wasm` `2cfc03deda197d50…`)
- 후보: `e0716c82b0eb6078ac7a4039d242b14e3b48a41c`(이 브랜치의 코드와 같은 소스), 같은 스크립트로 만든
  Native Skia release CLI(`4978166772677abd…`)와 release web 패키지(`rhwp_bg.wasm` `e57c5e460a1e22b9…`)

## 명령

```bash
venv/bin/python scripts/visual_sweep.py --silhouette-only --hwp <입력> --pdf <기준 PDF> --key <key> \
  --rhwp-bin <tools>/rhwp --compat 2022 --dpi 96 --out output/pr-review/task-10551/sweep/<side>-native
venv/bin/python scripts/visual_sweep.py --silhouette-only --hwp <입력> --pdf <기준 PDF> --key <key> \
  --rhwp-bin <tools>/rhwp --wasm-pkg <tools>/pkg --compat 2022 --dpi 96 --out output/pr-review/task-10551/sweep/<side>-wasm
# 대표 review/overlay(후보, 일반 모드)
venv/bin/python scripts/visual_sweep.py --hwp <입력> --pdf <기준 PDF> --key <key> --pages 1 \
  --rhwp-bin <tools>/rhwp [--wasm-pkg <tools>/pkg] --compat 2022 --dpi 96 --out output/pr-review/task-10551/sweep/cand-<backend>-review
```

## 결과(silhouette_raw_match_percent, 전 1쪽)

| 입력 | base Native | base WASM | 후보 Native | 후보 WASM |
| --- | --- | --- | --- | --- |
| issue5447 HWP | 73.75 | 69.13 | 99.04 | 95.99 |
| issue5447 HWPX | 73.75 | 69.13 | 99.04 | 95.99 |
| issue5652 HWP | 73.75 | 69.13 | 99.04 | 95.99 |
| issue5652 HWPX | 73.75 | 69.13 | 99.04 | 95.99 |

TSV 원본: `native/`, `wasm/`(후보), `base/native/`, `base/wasm/`(base). 쪽수는 네 경우 모두 PDF 와 같은 1쪽.

직접 판독: 후보 Native·WASM 의 값축 눈금은 PDF 와 같은 0·2·4·6·8·10 이고, 막대 높이·눈금선·범례 자리도
1px 안팎에서 맞는다. base 는 값축이 0·5·10·15 라 막대 높이가 PDF 와 다르다.

후보 WASM 의 남은 차이는 차트 글자 모양이다. 차트 XML 의 글꼴은 `함초롬돋움` 이고, SVG 의 차트 묶음은
`font-family="함초롬돋움"` 만 적는다. Native 는 차트 글자를 바탕체 계열 대체 글꼴로, WASM Canvas 는
브라우저 기본 고딕으로 그린다. `HCRDotum.woff`(Studio 웹폰트 목록의 주소)를 TTF 로 바꿔 `--font-path` 로
주면 Native 문서 글꼴 선택에는 `HCR Dotum` 이 잡히지만 차트 PNG 는 바이트 단위로 같다. 차트 경로가 공급
글꼴을 쓰지 않는 것으로, 이 PR 범위 밖의 기존 동작이다. 바꾸지 않은 대조군 차트
(`누적세로막대형-대조군.hwpx`)도 devel 과 후보 모두 Native 99.02 / WASM 95.59 로 같은 수준이다.

## 공통 보호 검사와 편람

- 기여자 공통 보호 검사(`scripts/visual_sweep_contributor.py --public-webfonts`, 후보 도구): 4문서 × 2경로 모두
  `passed`. TSV 는 `contributor-gate/`. 공개 웹폰트 없이 로컬 글꼴을 함께 쓰면 `angle-2400.hwpx` WASM 이
  99.63 으로 `re_review_required` 가 되며, devel base 도구로 돌려도 8개 TSV 가 바이트 단위로 같다.
- 편람 HWPX Native 383쪽(`--handbook-gate`, 후보 도구): 최저 97.75(272쪽), 258쪽 99.99, 130쪽 99.97,
  나머지 100.00. 정본 대비 258·272쪽이 낮아 `re_review_required`. devel base 도구로 같은 명령을 돌린 383쪽
  TSV 가 후보와 바이트 단위로 같다(SHA-256 `fd1137b13a7a086c…`). 272쪽은 첫 문단 줄바꿈("창구 마/련")과
  ○ 기호 모양이 PDF 와 달라 이 macOS 의 글꼴 공급(`HCR Batang` 웹폰트 대체)에서 생기는 차이로 보이며, 차트는 없다.
  TSV 는 `handbook/`.
