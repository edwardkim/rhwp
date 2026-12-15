# #10351 3단계 · 라이브러리 비교와 패키징 안내

두 빌드의 Linux x86_64 공유 라이브러리를 같은 환경에서 비교했다.
Rust 1.93.1, Skia 0.158.0, 잠금 파일, 저장소의 `release-test` 프로필을 사용했다.
라이브러리 경로가 같으므로 각 빌드 직후 SHA-256과 크기를 측정하고 검사했다.

| PDF 가져오기 | 바이트 | SHA-256 |
| --- | ---: | --- |
| 켬 | 75,371,032 | `58fccbaa95d4908edeb738d91deb8b0edbc0104b9867d8ce1fa5bf7d64bdf01f` |
| 끔 | 49,180,776 | `b9119f24129389bfa4723f873b09a29887cbe5bcaf5164c0b1528bd7909ad311` |

```sh
lib="$CARGO_TARGET_DIR/release-test/librhwp_native_ffi.so"
for mode in disabled enabled; do
  flags=()
  if [ "$mode" = disabled ]; then flags+=(--no-default-features); fi
  cargo build --offline --locked --profile release-test -p rhwp-native-ffi --lib --features native-skia "${flags[@]}"
  stat -c %s "$lib"
  sha256sum "$lib"
  python3 -B bindings/Native/tests/native_pdf_import_contract.py --library "$lib" --pdf-import "$mode"
  python3 -B bindings/Native/tests/native_worker_pdf_contract.py --library "$lib" --native-skia enabled
  python3 -B bindings/Native/tests/session_contract.py "$lib" --native-skia enabled
  python3 -B bindings/Native/tests/native_worker_contract.py "$lib"
done
```

두 구성에서 네 검사가 모두 통과했다. PDF 출력, 편집과 저장, 큐와 소유 스레드,
셀 조합과 중첩 셀 동작을 확인했다. 측정 환경은 저장소의 공개 글꼴만 사용했다.
[패키징 문서](../../bindings/Native/examples/PACKAGING.md)에 기능 선택과
혼합 빌드의 주의 사항을 추가했다.
