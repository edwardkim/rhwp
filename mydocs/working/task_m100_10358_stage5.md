# #10358 5단계 · 완료 순서와 보존 검사

Linux x86_64, Rust 1.93.1, Native Skia. 해당 시점의 코어 소스는 eaf1e7ccdfa이다.
새 통합 회귀 8건과 Native 바인딩 계약을 실행했다. 호출 방법과 제한은
[worker 예제](../../bindings/Native/examples/BACKGROUND_EXPORTS.md)에 기록했다.

- 저장 2건에서 동기와 같은 HWP·HWPX 바이트, 재열기와 재저장, 편집 이후의
  확인과 체크포인트, 실패 및 취소 시의 보존 조건을 확인했다.
- PDF 2건에서 33쪽 출력과 타일, 바이트 제한을 확인했다.
- 검색 4건에서 129번째 결과, 캐시 무효화, 보호 셀과 본문 일괄 치환을 확인했다.
- API의 저장, 검색, PDF 계약과 별도로 GDB의 non-stop 모드로 보조 스레드만
  멈췄다. 저장 및 PDF 각각의 정상 완료와 취소, 총 4가지 순서에서 소유
  스레드가 64×64 타일과 한글 조합 갱신을 먼저 완료했다. 이 검사는
  동시 처리 가능성을 확인한다. 사용자 화면 지연과 처리량은 미측정이다.

재현하려면 nm과 GDB가 있는 Linux에서 심볼을 제거하지 않은 개발 빌드를 쓴다.
저장과 PDF 시점에 별도의 디버거 연결 권한을 요구하지 않도록 테스트가 직접
자식 프로세스를 실행한다. 출력 경로는 빌드에 지정한 경로다.

```sh
cargo rustc --offline --locked -p rhwp-native-ffi --features native-skia --lib --crate-type cdylib
so="$CARGO_TARGET_DIR/debug/librhwp_native_ffi.so"
python3 -B bindings/Native/tests/native_background_contract.py --library "$so"
python3 -B bindings/Native/tests/native_search_contract.py "$so"
python3 -B bindings/Native/tests/native_worker_pdf_contract.py --library "$so" --native-skia enabled
python3 -B bindings/Native/tests/native_background_overlap.py --library "$so"
```

사용한 라이브러리의 SHA-256은
`e083a84f5e3567f68744a7d80ca7e61f48da59a5c838c78bfbea1fa50ff41862`이다.
