# #10351 1단계 · 바인딩의 기본 기능

`rhwp-native-ffi`의 기본 `pdf-import` 기능 하나가 기존 코어의 가져오기,
JBIG2, JPEG 2000, ICC 네 기능을 함께 켠다. 개별 그래픽 백엔드의 의존성과
Cargo.lock은 그대로다. 기본 기능을 끄면 이전에는 강제로 켜졌던 가져오기도
빠지므로 이런 빌드에서 PDF 입력이 필요하면 명시적으로 켜야 한다.

## 재현

```sh
cargo tree --locked -p rhwp-native-ffi --features native-skia -e normal --prefix none
cargo tree --locked -p rhwp-native-ffi --features native-skia --no-default-features -e normal --prefix none
cargo tree --locked -p rhwp-native-ffi --features native-skia,pdf-import --no-default-features -e normal --prefix none
```

Linux x86_64, Cargo 1.93.1에서 로컬 캐시로 실행했다. 첫 번째와 세 번째 출력은
변경 전 기본 빌드의 출력과 바이트 단위로 일치했다. 첫 열의 중복을 제거해 세면
기본 269개, 가져오기 제외 223개다. 줄어든 패키지 이름 46개에
rhwp-pdf-import-backend, office_oxide, rhwp-hayro-jbig2와
rhwp-hayro-jpeg2000이 포함됐다. skia-safe, rhwp-svg2pdf와 pdf-writer는
세 구성에 모두 남았다. 실제 크기와 실행 동작은 후속 단계에서 확인한다.
