# #10367 단계 5 · GL에서 새 타일을 그릴 때 쪽 그림 재사용

## 재현과 계측

`bordered-page-picture.hwpx`의 첫 쪽을 배율 0.5로 256×192 FBO에 그렸다.
타일 한 변은 128픽셀이다. 기존 32픽셀 스크롤은 처음 그린 네 타일 안에서
끝나므로, 두 타일을 더 읽어야 하는 96픽셀 스크롤을 추가했다.

`NativeGlPresenterInfo.canonicalLayerNodesReplayed`는 쪽 작업 표면의 엄격한 재생이
성공할 때마다 기존 진단값 `layer_nodes_replayed`를 누적한다. 이 수는 평면별
루트를 포함한 Rust 레이어 방문 횟수다. Skia 내부 그리기 명령 수와 구분한다.
기존 `tileCache.canonicalReplays`는 여전히 쪽 작업 표면의 재생 시도 횟수다.

계측만 추가한 대조군에서 첫 화면 42회, 같은 화면 재요청 0회, 96픽셀
스크롤 42회를 확인했다. 스크롤 때 타일 4개를 재사용했고 2개가 누락됐다.
쪽 작업 표면 재생은 1회, 뷰포트 대체 재생은 0회였다. 새 회귀 검사는
스크롤 때도 전체 트리를 다시 방문해 실패했다.

## 변경 범위

- GL 화면용 타일에서 공유 쪽 트리의 인덱스와 기존 정적 그룹 그림 캐시를
  사용한다. 필요한 평면마다 루트부터 전체를 엄격하게 기록한다. 루트 키는
  별도 구분자, 트리와 리소스 내용, 출력 옵션, 프로필, 배율, 장치 변환,
  재생 평면과 텍스트 시작 위치를 포함한다. 기존 하위 그룹의 힌트는 유지한다.
- 전체 크기의 작업 표면과 소수 원점은 유지한다. 누락된 타일을 둘러싼
  사각형을 2픽셀 넓혀 장치 좌표로 자른다. 기록한 그림의 공간 인덱스가
  재생 범위를 고른다. 정수 이동은 기존 타일 합성 때 적용한다.
  그림 자체에 장치 변환이 들어 있으므로 재생 시 캔버스 행렬만 초기화해
  역행렬을 다시 곱할 때 발생할 수 있는 반올림을 피한다.
- 그림 캐시를 끄거나 리소스 입력이 기존 그림 예산보다 크면 쪽 그림을
  기록하지 않는다. 기존 LRU가 그림과 참조 리소스의 보유량을 제한한다.
  별도 텍스처나 그림 저장소를 만들지 않는다.
- 리소스 오류가 나도 캔버스 상태를 복원한다. 기존 정리 제출, 뷰포트 대체,
  스냅샷 재확인과 타일 게시 순서를 유지한다. 공개 surface, 인쇄, PDF,
  CPU 타일의 재생 정책은 유지한다.

## 검증 결과

Mesa 22.3.6 llvmpipe에서 같은 문서와 좌표로 대조했다. 변경 후 스크롤 때
누적 방문 수가 42에서 45로 늘어, 사용된 세 평면의 루트를 한 번씩 방문했다.
타일 재사용 4개, 누락 2개, 쪽 작업 표면 재생 1회, 뷰포트 대체 0회는 같았다.

| 요청 | 계측만 적용한 대조군 | 쪽 그림 재사용 |
| --- | ---: | ---: |
| 첫 화면 | 42 | 42 |
| 같은 화면 재요청 | 0 | 0 |
| 96픽셀 스크롤 | 42 | 3 |

호스트가 검증용으로 읽은 FBO의 RGBA 바이트를 비교했다. 두 경우 모두 변경 전후에
같은 SHA-256을 얻었다.

| 화면 | SHA-256 |
| --- | --- |
| 첫 화면 | `6c261220cb4f3a76c61887bf5f8a63a15789bf70934bd0c1f698d2ec2e776ba1` |
| 96픽셀 스크롤 | `fe7b34c5564808471060186f44ee081c32354f5d3c5e17f39e3c35c59d03d382` |

네이티브 GL 타일 계약 검사와 GL 기능을 켠 FFI Clippy 검사를 통과했다.
타일 계약 검사에는 음수·소수 원점, 겹친 쪽의 배치, 캐시·표면 예산,
손상된 이미지의 반복 실패 시 기존 FBO 보존과 컨텍스트 교체가 포함된다.

## 재현 명령

Rust 1.93.1, skia-safe 0.158.0, Linux x86_64의 PySide6, Xvfb와 Mesa를
사용한다. 오프라인 빌드에는 해당 의존성과 GL용 Skia 바이너리가 필요하다.

```bash
export CARGO_TARGET_DIR=$(mktemp -d)
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR"
export QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1 MESA_SHADER_CACHE_DISABLE=true
cargo build --locked --offline -p rhwp-native-ffi --lib --features native-skia-gl
cargo clippy --locked --offline -p rhwp-native-ffi --lib --features native-skia-gl -- -D warnings
xvfb-run -a python3 -B bindings/Native/tests/native_gl_tile_contract.py \
  "$CARGO_TARGET_DIR/debug/librhwp_native_ffi.so" \
  --document tests/fixtures/pr8061_cell_picture_layer/bordered-page-picture.hwpx --require-gl
```

물리 GPU의 성능과 VRAM은 미측정이다. 전체 크기의 작업 표면은 여전히 할당한다.

같은 라이브러리로 일반 GL·복구와 창 없는 GLES 계약을 확인했다.
Mesa 22.3.6의 GL 4.5, GLES 3.2에서 모두 통과했다.

```bash
lib="$CARGO_TARGET_DIR/debug/librhwp_native_ffi.so"
for name in gl gl_recovery; do
  xvfb-run -a python3 -B "bindings/Native/tests/native_${name}_contract.py" "$lib" --require-gl
done
EGL_PLATFORM=surfaceless python3 -B bindings/Native/tests/native_gles_contract.py "$lib"
```
