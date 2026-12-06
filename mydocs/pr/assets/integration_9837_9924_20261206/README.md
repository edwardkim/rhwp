# #9837·#9924 통합 검토 증적

렌더링 소스는 `c2f056ef47e591be6093e370bcb380df8c1bbd78`, 비교 기반은
`17f53cd2288ce56abdc6205ec50e9253919dea22`다. Native는 macOS의 `native-skia`
release 빌드, fresh WASM은 같은 소스의 locked 호스트 빌드(`--target web --no-opt`)를
사용했다. 브라우저에서 실제로 로드한 WASM의 SHA-256을 기록했다.
[글꼴과 브라우저 실행 기록](stacked/studio-canvas-audit.json)

| 검토 대상 | 원본 | Print PDF | Native 최저 | fresh WASM 최저 |
| --- | --- | --- | ---: | ---: |
| #9924 최신 원본 | `samples/issue5169_viewtext_changetracking.hwp`, 6쪽 | 한컴 2020 재출력 | 99.97% | 99.99% |
| #9924 원 PR 대조 | 같은 HWP, 6쪽 | 원 PR의 한컴 2020 보관 인쇄 | 99.58% | 99.87% |
| #9837 티베트어 | `samples/issue8701/tibetan-stacked-resaved-2024.hwpx`, 1쪽 | 한컴 2024 | 100.00% | 100.00% |
| #9837 미얀마어 | `samples/issue8701/myanmar-text-stacked-resaved-2024.hwpx`, 1쪽 | 한컴 2024 | 100.00% | 100.00% |

## 최신 HWP 변경 추적 6쪽

최신 원 PR head의 HWP로 데스크톱 한컴 2020 `11.0.0.9172`의 `Hancom PDF` 한 쪽씩
인쇄를 실행했다. `pdfinfo`에서 Creator `Hwp 2020 11.0.0.9172`, Producer
`Hancom PDF 1.3.0.550`, A4 6쪽을 확인했다. Visual Sweep의 호환 세대는 2022다.
[인쇄 영수증](viewtext/latest-original-print-receipt.json) · [제목 글꼴 대조](viewtext/latest-original-print-font.json)

표지의 공급 설정은 HCI Poppy의 원본 메트릭을 유지하면서 굴림으로 그린다.
보정 전 Native 바이너리의 소스는 `01aa17fab7b67f442571e94a5073aefaba6ef21c`다.
같은 입력·PDF·글꼴 공급에서 표지의 판정상 미일치 픽셀이 813개에서 4개로 줄었다.
동일 글꼴을 확보한 환경에서 확인했으며 글꼴 파일은 배포하지 않는다.
[글꼴 설정](viewtext/print-gulim-font-environment.json)

- [보정 전 Native TSV](viewtext/latest-original/native-before/silhouette.tsv)
- [최신 인쇄본 Native TSV](viewtext/latest-original/native/silhouette.tsv) · [fresh WASM TSV](viewtext/latest-original/wasm/silhouette.tsv)
- [원 PR 보관 인쇄본 Native TSV](viewtext/archived-reference/native/silhouette.tsv) · [fresh WASM TSV](viewtext/archived-reference/wasm/silhouette.tsv)

## 티베트어·미얀마어 화면과 인쇄

2024 인쇄 대조군에는 데스크톱 한컴 2024 `13.0.0.4225`의 `Hancom PDF` 출력을 사용했다.
인쇄와 별도로 OFL 티베트어·미얀마어 fixture와 Myanmar Text 대조군을 Chrome에서 열어
CanvasKit 소프트웨어와 Studio Canvas2D를 비교했다. Canvas2D는 호스트 공급자에서 실제
글꼴 바이트를 받아 네 음절에 사용했다. CanvasKit은 단독 자음의 저장 폭을 맞추고 겹자음과
모음의 음절 내 위치를 보존했다.
[티베트어 Print 기록](stacked/tibetan/print-receipt.json) · [미얀마어 Print 기록](stacked/myanmar/print-receipt.json)

- [티베트어 Native TSV](stacked/tibetan/native/silhouette.tsv) · [fresh WASM TSV](stacked/tibetan/wasm/silhouette.tsv)
- [미얀마어 Native TSV](stacked/myanmar/native/silhouette.tsv) · [fresh WASM TSV](stacked/myanmar/wasm/silhouette.tsv)

## 재현

저장소 루트에서 Visual Sweep을 동일한 입력·독립 Print PDF·호환 세대·검증 글꼴로 실행한다.
`--rasterizer png --dpi 96`으로 review와 overlay를 만들고, 같은 쪽의 두 PNG 디렉터리에서
`--silhouette-only --png-pair`로 전체 TSV를 얻었다. fresh WASM에는 쓰인 바이너리와
빌드 영수증을 지정한다. 인쇄 이미지는 Print 프로필이다.

```bash
python3 scripts/visual_sweep.py --file-target "${key}" "${input}" "${print_pdf}" \
  --rhwp-bin "${native_bin}" --compat "${layout_generation}" --dpi 96 \
  --rasterizer png --out "${result_dir}"
python3 scripts/visual_sweep.py --silhouette-only \
  --png-pair "${result_dir}/${key}/rhwp_png" "${result_dir}/${key}/pdf_png" \
  --out "${tsv_dir}"
```

fresh WASM은 첫 명령에 `--wasm-pkg "${wasm_pkg}"`를 추가한다. 비교 조건에 따라
`--font-environment`와 `--font-path`를 공급한다.
