# #10269 쪽별 무효화와 캐시 보관 한도

#536, #8701의 공용 코어와 Native 작업이다. 비교 기준은 [#88](https://github.com/seo-rii/rhwp/pull/88)의
`c7664c34f8164a51d919f887c51bd51456a93b6c`이고 구현 마지막 커밋은 `1e04cf8a08433eca5080902b5016d75882aeb412`이다.
제출 커밋의 별도 작업 트리에서 실행한 검증 명령과 원자료는 PR 본문에 기록한다.

## 작업량

Linux x86_64, Rust 1.93.1에서 양쪽에 같은 합성 입력과 공개 HWPX를 사용했다.
작업량은 호출 스레드 또는 같은 세션의 누적 카운터 차이다.

| 입력과 측정 구간 | 선행판 | 변경판 |
| --- | ---: | ---: |
| 17쪽, 9쪽에서 IME 일괄 확정 후 전쪽 타일 재생 | 17 | 1 |
| 같은 순회에서 타일 적중 | 0 | 16 |
| #1949 첫 구역 여섯째 쪽의 초기 셀 문단 처리 | 2,619 | 2,619 |
| 둘째 구역 셀 입력 후 첫 구역 같은 쪽 재방문 | 2,619 | 0 |

타일은 0.25배로 쪽당 하나를 사용했다. 17쪽 각각을 캐시 회수 뒤 전체 래스터와 대조했다.
기존 단일 본문 입력의 CPU 타일 보존은 선행판에도 있었다. **IME 일괄 확정**의 결과다.
셀 편집 검사는 `samples/issue1949_giant_cell_nested_tables_perf.hwpx`를 메모리에서
두 구역으로 만들어 썼다. 삭제 후에도 첫 구역의 같은 SVG를 얻었다. 두 구역의 본문
높이가 다르면 같은 재방문에서 2,619개 문단을 다시 처리한다. 문서 열기, 셀 입력 자체의
전체 지연, 실기기 GPU 시간과 프로세스 RSS 변화는 미측정이다.

## 적용 범위

- [세대와 인쇄](../working/task_m100_10269_stage1.md), [CPU](../working/task_m100_10269_stage2.md),
  [GPU](../working/task_m100_10269_stage3.md)에서 편집 revision과 렌더 입력의 수명을
  분리했다. 한 쪽만 바뀐다는 근거가 있는 편집만 한정한다. 쪽 나눔, 공통 머리말·꼬리말,
  쪽 번호, 반복 제목처럼 다른 쪽을 바꿀 수 있으면 다시 만든다. 글꼴·뷰·장치 확인은 유지한다.
  이전 revision의 프레임은 게시하지 않는다.
- [비용 계산과 축출](../working/task_m100_10269_stage4.md)은 문서별 쪽 64 MiB,
  레이어 128 MiB, JSON 64 MiB로 분리했다. 한도보다 큰 입력은 반환 후 보관하지 않는다.
  공유 객체의 중복 계상과 호출자가 유지하는 참조가 있어 실제 RSS와 차이가 있다.
- [셀 조판](../working/task_m100_10269_stage5.md)은 동기 셀 본문 편집에서 변경 구역
  앞 원본 표로 제한했다. 소유자와 조판 조건을 확인할 수 없으면 다시 계산한다.
- [메모리 압박](../working/task_m100_10269_stage6.md)은 문서 소유 스레드에서 처리한다.
  기존 동기 명령과 worker의 새 명령으로 회수한다. OS의 알림 수신과 여러 세션 간 분배는
  제품 앱 범위다. GPU 프레젠터와 외부에서 보유한 스냅샷은 각 소유자가 반납한다.

## 재현

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
cargo test --locked --profile release-test --features native-skia --lib issue4128_cold_cell_rect
for t in issue_10269_page_generations issue_10269_page_cache issue_10269_section_cell_units issue_10269_cache_pressure issue_536_native_region_cache issue_8701_native_gpu_tiles issue_536_native_render_snapshot issue_536_native_runtime; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
cargo build --locked --lib --bin rhwp -p rhwp -p rhwp-native-ffi --features rhwp/native-skia,rhwp-native-ffi/native-skia
python3 -B bindings/Native/tests/native_worker_contract.py "$CARGO_TARGET_DIR/debug/librhwp_native_ffi.so"
python3 -B bindings/Native/tests/session_contract.py "$CARGO_TARGET_DIR/debug/librhwp_native_ffi.so" --native-skia enabled
```

선행판에서는 새 IME 검사 함수와 `issue_10269_section_cell_units`의 첫 검사를 각각
같은 이름의 모듈에 넣고 위 명령으로 실행한다. 선행판에 없는 `core.clear_render_caches()`를
호출하는 마지막 독립 재렌더는 변경판에서만 실행한다. 카운터를 출력할 때는 cargo test의
테스트 인자에 `--nocapture`를 준다. 선행판에서 작업량 단언이 실패하면 출력된 카운터를
비교한다. [공개 문서 전쪽 비교 절차](task_m100_10231_report.md#출력-비교-재현)는 같은
폰트와 인쇄본, 배율을 사용한다.
