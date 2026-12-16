# #10350 정적 SVG와 그림 재생

## 범위

화면의 장치 확대가 4배 이상일 때 적합한 SVG 그림, 차트와 메타파일 미리보기를
SkPicture로 재생한다. 우선 전체 그림을 확인하고 임시 기록이 성공했을 때만
그린다. 중간에 지원하지 않는 내용이 있으면 기존 방식으로 전체 그림을 그린다.
비트맵을 포함한 OLE 미리보기, 필터, 마스크, 외부 참조는 제한을 유지한다.
별도 OLE 엔진과 Direct PDF 허용 목록은 이번 변경에 포함하지 않았다.

일반 화면용 큰 JPEG는 원본 크기가 필요한 보정이나 자르기가 없을 때만 작은
크기로 디코딩한다. 고품질 모드에서 회전·전단과 축별 축소를 처리한다.
그림 입력은 정지 WebP와 ICC가 지정된 RGB를 추가로 처리한다. 색 공간은
sRGB 8비트다. 출력은 PNG 압축과 pHYs 해상도, JPEG 및 무손실 WebP를 제공한다.

## 화면에서의 결과

개발 빌드의 `DocumentCore::from_bytes`와 `build_page_layer_tree`로 각 쪽을
읽고, 같은 `SkiaLayerRenderer`에서 기본 옵션의 `scale`만 1과 4로 바꿨다.
`render_pixels_with_options`가 반환한 전쪽 RGBA 바이트를 BLAKE3로 해시했다.
[원본 표](task_m100_10350/screen.tsv)의 기준은 `bb7d231c186acba178ac3467ab24dc684861ddb8`이다.
기준 해시가 있는 4종 20쪽의 100% 화면은 모두 일치했다. 400%에서 #3460의
3쪽과 표식이 있는 꺾은선형 차트 1쪽의 픽셀이 달라졌다. 추가 5종의 기준 열은
비워 두었다. 아래 수치는 400%의 `render_raster` 진단 중 실제 재생과 전체 폴백이다.

| 문서 | 벡터 재생 | 전체 폴백 |
| --- | ---: | ---: |
| #3460 SVG 그림 | 1 | 0 |
| 표식이 있는 꺾은선형 차트 | 1 | 0 |
| #8160 WMF 도형 순서 | 12 | 0 |
| #8160 WMF 문자 위치 | 4 | 0 |
| #8160 WMF 원본 쌍 | 0 | 36 |
| #7445 WMF·EMF 도형 | 6 | 3 |
| #6469 WMF 채움 | 0 | 3 |
| #5637 및 #5724 OLE 미리보기 합계 | 0 | 2 |

## 인쇄 대조

기준판에서 한컴 PDF와 #6469의 실루엣을 비교했을 때 2쪽이 90%에 미달했다.
[원본 마스크가 확인된 사각형](../working/task_m100_10350_stage3.md)만 장치에서
합성했다. 두 쪽의 개발 빌드 대조에서 96dpi raw 실루엣이 2쪽 87.46%에서
99.27%, 3쪽 93.44%에서 99.79%로 바뀌었다. Screen과 2024 Print에 마스크가
추가되지 않음을 확인했다. 전체 Print와 fresh WASM 결과는 별도 제출 검증에서
확인한다. 일반적인 메타파일의 회전·원근 변환은 기존 재생을 유지한다.

기준판 #5637은 Native 91.84%, WASM 91.79%였다. OLE 영역만 분리하면 각각
99.76%, 99.74%다. 나머지 불일치는 글자 영역에 있었다. 1,462자 중 1,429자는
Arial Unicode MS를 요청한다. 독립 인쇄 PDF는 Haansoft Batang을 사용했고,
검증 환경에는 두 글꼴이 없어 Native에서 NotoSansKR로 대체했다. 우측 정렬
전화번호 행의 시작점 차이 66.1px는 두 글꼴의 측정 폭 차이 66.11px와 일치한다.
출력 기준과 기존 글꼴 정책은 유지했다.

## 검증과 제한

```sh
cargo build --locked --lib -p rhwp --features native-skia
cargo clippy --locked --lib -p rhwp --features native-skia -- -D warnings
cargo test --locked --lib -p rhwp --features native-skia -- gray_mask::tests
```

Rust 1.93.1 Linux x86_64에서 위 명령에 `--offline`을 사용했다. 개발 중 마스크
단위 검사 2건과 같은 라이브러리에 연결한 5개 모듈의 34건을 통과했다.
제출본에서는 새 단위 검사 2건을 공개 API로 실행하는 통합 회귀로 옮겼다.
기본 빌드는 #6469의 실제 WMF와 손상·단축 입력을 레이어 빌더에 전달한다.
Native Skia 빌드는 두 타일의 접합부와 회색값을 RGBA로 대조한다.

```sh
node scripts/run-rust-test.mjs issue_10350_vector_replay -- --cargo-profile release-test
node scripts/run-rust-test.mjs --cargo-test issue_10350_vector_replay -- --profile release-test --features native-skia
```

원본과 프레임 해시는 CPU Skia 결과이며 실기기·물리 GPU 지연은 미측정이다. 타일 반복 한도에 의한
누락은 재현되지 않았고 64MiB를 넘는 이진 효과에는 기존 대체 경로가 남아 있다.

[기록](../working/task_m100_10350_stage1.md) · [확대](../working/task_m100_10350_stage2.md) ·
[인쇄](../working/task_m100_10350_stage3.md) · [표본 추출](../working/task_m100_10350_stage4.md) ·
[그림 입력](../working/task_m100_10350_stage5.md) · [출력](../working/task_m100_10350_stage6.md)
