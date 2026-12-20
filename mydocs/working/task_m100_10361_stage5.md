# #10361 5단계 · PDF 객체와 실제 래스터

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0의 개발용
`cargo build --offline --locked -p rhwp --lib --features native-skia`에
새 회귀 모듈을 연결했다. 그림과 호스트 5건, PCX 3건, SVG 3건이 통과했다.
각 모듈을 `rustc --edition 2021 --test --cfg 'feature="native-skia"'`로
빌드하고 같은 debug/deps에서 rhwp, skia_safe, image, flate2, pcx를 지정했다.
다음 환경 변수로 18개 PDF를 남겨 독립적으로 검사했다.

```sh
export RHWP_10361_OUTPUT="$PWD/output/pdf10361"
mkdir -p "$RHWP_10361_OUTPUT"
export RHWP_10361_PCX_DIR="$RHWP_10361_OUTPUT" RHWP_10361_VECTOR_DIR="$RHWP_10361_OUTPUT"
for m in issue_10361_binary_images issue_10361_pcx issue_10361_vector; do
  node scripts/run-rust-test.mjs "$m" -- --features native-skia
done
cd "$RHWP_10361_OUTPUT"
for file in *.pdf; do
  stem="${file%.pdf}"
  pdfinfo "$file"
  pdfimages -list "$file"
  pdfimages -png "$file" "$stem"
  pdftoppm -r 96 -singlefile "$file" "$stem"
  pdftotext -enc UTF-8 "$file" "$stem.txt"
done
cmp background-pcx.ppm background-png.ppm
```

- 흑백 그림과 배경은 회색 120에 밝기 10을 주면 흰색, 대비 10을 주면
  검은색이었다. 각 PDF가 해당 단색 PNG의 PDF와 바이트 단위로 같았다.
  무보정 8×8 패턴의 64칸은 검정과 흰색 각 32칸으로 교차했다.
- 253E164F57A1BC6934-empty.hwp 두 쪽의 960×540과 540×960 그림을
  PDF에서 추출했다. 비교 빌드 b80736852fc에서 `export-svg`로 만든
  각 PNG와 RGB가 같았다. PDF의 채움 알파는 38/255에 해당했다.
- 복학원서.hwp의 PCX를 사용한 쪽 배경과 RGB를 별도 디코드한 PNG의
  320×240 PPM SHA-256은 모두
  `feacf315597a4954712851c1a0f3530f89245c3dceed36ed578b1df4f506a824`였다.
- 두 삼각형의 기본 출력에는 마스크를 합쳐 이미지 항목이 4개였고
  벡터 모드에는 없었다. 빨강·파랑 경로와 채움 연산이 존재했다. 첫 대조는
  배치 원점 (8, 8)을 빠뜨려 (5, 5)를 읽었다. 원점을 반영해 양쪽의
  (5, 5)는 흰 배경, (13, 13)은 빨강, (45, 53)은 파랑임을 확인했다.
  두 방식의 가장자리 안티앨리어싱이 달라 전체 해시는 다르다.

`pdfimages -list raster.pdf`로 32×16 CSS 픽셀인 두 그림이 각각 48×24,
144 ppi임을 확인했다. 배치 그림에는 캔버스 변환과 표본화 제한이 적용되므로
항상 RawSvg와 해상도가 같다고 보장할 수 없다. 192 dpi 마스크 검사를
각각 한 그림만 담은 두 PDF로 분리해 배치 그림이 빠져도 잡도록 보강했다.
이 추가 검사의 결과는 최종 SHA의 Native Skia 검증에 기록한다.
