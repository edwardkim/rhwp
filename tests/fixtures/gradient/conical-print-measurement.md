# 한컴 2020 원뿔형 채우기 실측

한컴 2020 11.0.0.9172가 같은 6쪽 HWPX를 Hancom PDF 1.3.0.550으로 인쇄했다. 쪽마다 채우기는 `CONICAL`, 각도 0°, 두 색 `#C8CCF8 → #FFFFFF`, `step=50`, `stepCenter=50`이다. [원본 HWPX](conical-center-contract.hwpx) · [독립 인쇄 PDF](../../../pdf/issue536/conical-center-contract-2020.pdf) · [두 파일의 SHA-256 및 인쇄 출처](../../../mydocs/pr/assets/seo-rii-20261204/claims/9777/print-reference.json)

## 각도와 중심

96 DPI PDFium에서 중심을 기준으로 오른쪽을 0°, 아래를 90°로 읽었다. 오른쪽에서 위 또는 아래 반원을 따라 왼쪽으로 갈수록 밝아진다. 반지름을 바꾸어도 같은 방향의 색은 같았다. 두 방향의 부채꼴이 만나는 중심 픽셀은 여러 색의 영향을 받는다. [좌표·실측 RGB 72행](conical-print-colors.tsv)

| 시계 방향 | 0° | 45° / 315° | 90° / 270° | 135° / 225° | 180° |
| --- | --- | --- | --- | --- | --- |
| Print RGB | #c8ccf8 | #d5d8f9 | #e4e6fb | #f1f2fd | #ffffff |

| 쪽 | 셀 크기, 96 DPI px | 지정 중심 (%) | 셀 안에 남는 측정 방향 | PDF의 부채꼴 path / 고유색 |
| ---: | --- | --- | --- | ---: |
| 1 | 240 × 240 | 50, 50 | 8방향 | 98 / 49 |
| 2 | 320 × 160 | 50, 50 | 8방향 | 98 / 49 |
| 3 | 160 × 320 | 50, 50 | 8방향 | 98 / 49 |
| 4 | 320 × 160 | 0, 50 | 315°, 0°, 45° | 50 / 25 |
| 5 | 320 × 160 | 100, 50 | 135°, 180°, 225° | 48 / 24 |
| 6 | 320 × 160 | 50, 0 | 45°, 90°, 135° | 49 / 49 |

PDF의 DeviceRGB 채움 path는 각 쪽의 지정 중심에서 만나며 셀 경계에서 잘린다. `mutool draw -F trace -o page-%d.xml pdf/issue536/conical-center-contract-2020.pdf`로 좌표와 색을 확인할 수 있다. 2쪽에서 중심 (241,176)의 왼쪽·오른쪽 80px, 위·아래 40px에 있는 네 위치의 R은 왼쪽 **247**, 오른쪽 **207**이다. 물리 좌표의 각도 153.4°와 26.6°를 0~180°의 두 색 사이에 선형 대입하면 약 247과 208이다. 상자의 두 변을 각각 정규화해 135°와 45°로 대입하면 241과 214가 된다. 실측에는 물리 좌표의 각도가 더 가깝다. 비영 각도의 회전 부호, 다색 stop, 다른 단계 수에는 별도 Print 입력이 필요하다.

## 제품 출력과 대조

1쪽 반경 60px의 0° / 90° / 180°에서 Native의 RGB는 `#e4e6fb / #e4e6fb / #e2e4fb`이고, Print는 `#c8ccf8 / #e4e6fb / #ffffff`이다. Native는 반지름에 따라 변하고, layer SVG는 수직 선형 그라데이션을 기록해 같은 가로줄의 동·서 지점이 같은 색이다. 2쪽에서 layer SVG의 동·서 40px는 모두 `#e2e4fb`이다. Native와 fresh WASM은 이 72개 위치에서 RGB가 모두 같았다. 상류 검토의 전쪽 raw 실루엣은 Native 27.23–45.52%, fresh WASM 27.24–45.52%다. [전체 쪽 raw 비교](../../../mydocs/pr/assets/seo-rii-20261204/claims/9777/paired-pages.tsv)

Native와 WASM RGB는 통합 검토의 제품 head `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`에서 보존한 무손실 PNG를 사용했다. 각 `native/review-NNN.png`, `wasm/review-NNN.png`의 왼쪽 RHWP 패널 (x=0, y=32, w=794, h=1122)을 원래 배율로 추출했다. 1쪽은 양쪽 모두 보존된 `raw-001.png`와 RGB 전체가 같았다. layer SVG는 v0.9.1 CLI(`a1dddd5c03def317c7284ae2d53436bc26c06380ece3d76b1a5c47812ed86008`)의 `export-svg --backend layer --profile print` 6쪽을 librsvg 2.54.7로 SVG의 명시 크기 그대로 흰 바탕에 그렸다. [통합 검토 이미지](../../../mydocs/pr/assets/seo-rii-20261204/claims/9777/README.md)

`a4837e45c2`에서 Native type 3은 `radial_gradient`, Studio CanvasKit의 도형 type 3은 `MakeRadialGradient`, SVG type 3은 선형 그라데이션 분기를 사용한다. CanvasKit은 소스 경로를 확인했다. 위 TSV에서 WASM은 통합 검토의 fresh WASM 이미지다. [Native](../../../src/renderer/skia/fill.rs) · [CanvasKit](../../../rhwp-studio/src/view/canvaskit-renderer.ts) · [SVG](../../../src/renderer/svg.rs)

## 측정 재현

Python 3.11+, Pillow와 CI의 pypdfium2 5.13.0을 사용한다. 셀 짧은 변의 1/4과 3/8 반경에서 매 45°의 3×3픽셀 채널 중앙값을 읽는다. 짧은 변의 1/8에서는 출력된 셀 제목 `RADIAL n`이 일부 수평 샘플을 덮으므로 두 반경을 제목 바깥에 잡았다. 중심은 테두리에서 안쪽 3픽셀 이상 떨어진 지점을 읽어 별도로 표시한다. 회귀 검사는 6쪽의 셀 내부 두 반경에서 허용 오차 2 RGB 단위로 독립 Print 색을 확인한다.

```sh
python3 scripts/measure_conical_print.py pdf/issue536/conical-center-contract-2020.pdf \
  --candidate page1.png page2.png page3.png page4.png page5.png page6.png > comparison.tsv
python3 scripts/test_measure_conical_print.py
```

PNG를 생략하면 독립 Print의 색만 기록한다. 추가 현장 입력인 [서울시 일일굴착복구공사현황보고](https://opengov.seoul.go.kr/sanction/36392900)의 원문 HWPX는 저장소의 `samples/hwpx/opengov/36392900_결재문서본문_일일굴착복구공사현황보고.hwpx`와 SHA-256이 같다(`7fd5a81ab23da7e21ca24b277c497e3ad35d944ab83a71ac8089f33d180f2319`). 이 문서는 중심 (0%, 0%), 각도 90°, #CCFFFF에서 흰색으로 변하는 CONICAL 셀(borderFill 7)을 포함한다. 그 문서의 한컴 Print는 이 측정에 포함되지 않는다.

## 90° 회전 대조

[90° 진단 HWPX](conical-center-angle90-diagnostic.hwpx)는 위 합성 입력의 여섯 채우기에서
각도만 0°에서 90°로 바꾼 파일이다. 한컴 2020 11.0.0.9172의
[인쇄 PDF](../../../pdf/issue536/conical-center-angle90-diagnostic-2020.pdf)는 6쪽 모두
Hancom PDF 한 쪽씩 인쇄 경로(`pdf_print_method=0`, `hancom2020_pdf_driver_one_up`)로
출력했다. PDF 저장 대체본은 아니다. 입력 SHA-256은
`355a0d5a5e0cb876a9f649440629aa75fef5edd1eb744c183fa1523024f9bf63`이며
PDF SHA-256은 `6f170edbeee128b509bf3ff539b27bdda1536d210ac2dcc9ae57afdc8413c8c8`이다.

위 96 DPI 측정에서 중심이 가운데인 1–3쪽을 비교했다. 0° 표본 좌표를 중심 기준으로
화면에서 반시계 방향 90° 돌리면, 반경 두 개와 방향 여덟 개에서 RGB 48개가 모두
일치한다. 1쪽의 위쪽은 `#c8ccf8`, 왼쪽과 오른쪽은 `#e4e6fb`, 아래쪽은
`#ffffff`이다. 벡터 경계도 회전한 방향과 일치한다.

별도로 서울시 공개 원문을 같은 한컴 2020 인쇄 경로로 출력했다. 원문 첫 쪽의 9개 셀과
둘째 쪽으로 이어진 1개 셀에서, 채우기는 위쪽에 첫 색을 두었을 때 보이는 오른쪽 아래
사분면과 일치한다. 이 원문의 PDF는 2쪽이며 SHA-256은
`ff8a9312a509e23389f711b4fae23c9e6b42933de95dea1e3bb5b60563d4af8f`이다.
다른 각도, 단계 수, 다색 램프의 계약으로 일반화하지 않는다.
