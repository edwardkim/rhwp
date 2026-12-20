# #10231 4단계 — Native 열기와 왕복 측정

열기 요청의 경과 시간에는 큐 대기와 호출 경계 비용이 함께 들어간다.
성공한 열기 요청마다 worker 내부의 파싱·스타일 해석·재구성·페이지네이션·글꼴 준비를 따로 측정한다.
각 구간은 선택 필드이며 값 0과 미측정을 구분한다. 글꼴 준비 중 재조판은 해당 구간에만 포함한다.

기존 Linux Native ABI에서 공개 표 문서 두 종류를 열어 셀에 한글을 넣고 검색, 캐럿 위치 조회,
임시 폴더 복구 저장을 실행했다. 작업 결과에는 경과 시간이 없었고 실행 취소 이력의 실제 바이트 수도 제공되지 않았다.
타일 재생 누계는 기존 통계를 읽을 수 있다.

## 구현과 검증

성공한 Open의 결과에만 `openTimingsUs`를 붙인다. 기존 Rust 수신 API는 그대로 두고
타이밍이 필요한 수신자에게 완료 객체와 단계별 값의 쌍을 제공한다. 출력 채널에서 둘을 함께 움직인다.
계측을 요청하지 않은 로드와 WASM에서는 시계를 읽지 않는다.
기존 worker 응답에 단계가 없어도 probe의 외부 경과 시간은 유지한다.

Linux x86_64, Rust 1.93.1의 아래 개발 빌드에서 실행했다. 처리 시간은 필드와 단위 확인용이다.
다른 환경의 기준값과 성능 차이를 계산하지 않았다.

```bash
cargo build --locked --lib --bin rhwp -p rhwp -p rhwp-native-ffi --features rhwp/native-skia,rhwp-native-ffi/native-skia
lib="$CARGO_TARGET_DIR/debug/librhwp_native_ffi.so"
python3 -B bindings/Native/tests/native_worker_contract.py "$lib"
python3 -B bindings/Native/tests/native_search_contract.py "$lib"
python3 -B bindings/Native/tests/native_worker_file_store_contract.py --library "$lib"
python3 -B bindings/Native/tests/native_cell_paragraph_commands_contract.py --library "$lib"
python3 -B bindings/Native/examples/native_long_document_probe.py --library "$lib" samples/hwpx/basic-table-01.hwpx
python3 -B bindings/Native/examples/benchmark_cell_typing.py --library "$lib" --rounds 1 --render-patch --worker-operations
```

- 네 Python 계약이 통과했다. 중첩 셀 편집·조합과 검색 치환 뒤 HWP·HWPX를 각각 저장하고 두 차례 다시 열었다.
  텍스트·범위 보존, 복구 파일과 저장 이후 편집 상태도 검사했다. 파일 저장소 모의 검사 40건도 통과했다.
- 공개 표 HWPX를 연 요청의 파싱 95,357, 스타일 2,188, 문단 재구성 1,751, 페이지네이션 60,130,
  글꼴 준비 1,568µs를 확인했다. 외부 열기 297.50ms, 첫 타일까지 1,395.45ms, 같은 타일 재방문 시 추가 재생 0회였다.
- 두 문서에서 한글 확정 6회씩을 실행했다. 검색·hit-test·복구 자동 저장 요청의 왕복은 각각
  `issue2007_nested_cell_pagination_42065.hwp`에서 13.31·20.71·1,023.78ms,
  `3191107_leave_request_form.hwpx`에서 1.70·128.07·220.20ms였다. 각 요청 1회이며 시간 상한을 적용하지 않는다.
  이력 해제 시 Rust 할당량 변화는 독립 프로세스로 최종 보고서에 기록한다.
- `rustc --edition 2021 --test`로 같은 빌드의 rlib를 연결했다. 3단계의 작업량 4건, bench 5건이 통과했다.
  처음에 빌드 도구용 serde_json을 직접 연결했을 때 trait 버전이 달라 worker 검사가 컴파일되지 않았다.
  엔진과 같은 기능의 의존성을 연결해 `issue_536_native_runtime`의 Open·Info·취소·재요청 검사를 통과했다.
