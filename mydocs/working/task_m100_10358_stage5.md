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

## 후속 호환성 확인 · 읽기 전용 복구 사본

WinUI의 `--document-recovery-contract-only`가 포크 제품 코어에서 통과했으나
위 라이브러리는 `exportRecoverySnapshot` 명령을 몰라 `invalidArgument`를
반환했다. 포크 `dd435109c038`의 복구 응답을 대조해 ABI v1에서 지원 여부를
독립적으로 표시했다. 전체 문서 스냅숏의 전달이나 반영 API는 추가하지 않았다.

[소유 스레드](../../src/native_host/runtime/worker.rs)는 문서 ID와 리비전을
확인하고 조합 중인 복구 요청을 거절한다. 직렬화는 읽기 전용 문서 참조를
사용한다. 새 토큰을 만들지 않으므로 파일 기록 중인 저장의 토큰이 유지된다.
128 MiB를 예약하고 완료 전 취소 시 결과를 버린다. 호스트가 복구 버퍼를
받지 못해도 사용자 저장 토큰의 정리 요청은 발생하지 않는다.

[추가한 Rust 검사](../../tests/cases/issue_10358_save.rs)는 두 형식의 저장 준비 후
추가 입력, 오래된 리비전 거절, 복구 문서 열기, 원래 저장의 승인과 실행 취소,
응답 전 바이트 예약과 취소, 조합 보호를 다룬다. 위 라이브러리의 실행 결과는
이 추가 검사에 적용하지 않는다. 변경 후 빌드에서 다음 계약을 함께 확인한다.

```sh
python3 -B bindings/Native/tests/native_background_contract.py --library "$so"
python3 -B bindings/Native/tests/native_worker_contract.py "$so"
```

첫 검사는 복구 버퍼로 별도 worker를 열고 본문과 미저장 상태를 확인한다.
둘째 검사의 `buffer_quota_contract`는 64개 버퍼 핸들을 보유한 상태에서
복구 응답 실패와 원래 사용자 저장의 취소 가능 여부를 확인한다.

### 복구 호환 검증 결과

Linux x86-64, Rust 1.93.1, Native Skia 개발 빌드에서 수정한 라이브러리의
SHA-256은 `3938c9e1c3cc4f1cd6ad031f075f16d3d34d96e2db66b7288f20063ddc813cfa`다.
저장·검색·PDF의 집중 검사 10건이 통과했다. 두 Python 계약과 검색·PDF 검사,
저장·PDF의 진행·취소 중에 타일과 조합 입력이 처리되는 네 경우가 통과했다.

제품 앱의 .NET 10.0.404 Release 검증 프로그램으로도 확인했다. 초기 U8
빌드에서 `invalidArgument`로 거절한 `--document-recovery-contract-only`와
`--background-save-contract-only`, 백업 및 메모리 압박 검사가 통과했다.
복구 사본의 직렬화는 동기 작업이다. 메모리 한도 때문에 보조 저장의 응답을
받은 뒤에 요청한다. 사용자 저장 토큰은 승인 또는 취소 전까지 남는다.
