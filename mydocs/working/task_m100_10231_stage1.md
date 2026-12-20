# #10231 1단계 — 렌더·편집 구간 분리

기존 전쪽 SVG는 화면 레이어 트리를 준비한다. 같은 문서를 계속 사용하면 새 트리를 만드는 시간을 캐시 조회 시간으로 오인한다.
기존 표와 TSV를 유지하면서 확장 측정은 별도 문서로 시작한다. 매회 같은 본문 위치의 한 글자 삽입과 캐럿 조회를 검사하고
Native Skia의 유무와 PDF 사전 검사 거절을 구분한다.

## 변경과 검증

`--stages`는 별도로 연 문서에서 화면 트리, JSON, Skia 픽셀, Direct PDF, hit-test와 한 글자 삽입을 측정한다.
전쪽 작업은 쪽별 시간 합의 중앙값을 사용한다. 본문이 없는 경우와 PDF 사전 검사 거절은 별도 사유로 보고한다.
삽입 후 원문에서 첫 글자만 추가되었는지 확인한다. 기존 합계와 TSV에 추가 구간을 더하지 않는다.

Linux x86_64, Rust 1.93.1에서 `cargo build --locked -p rhwp --bin rhwp`와
`rhwp bench samples/field-01.hwp -n 1 --stages`가 성공했다.
같은 빌드의 rlib와 CLI를 사용해 `rustc --edition 2021 --test`로 아래 파일을 실행했다.
`CARGO_MANIFEST_DIR`은 저장소 루트, `CARGO_BIN_EXE_rhwp`는 해당 실행 파일이다.

| 검사 | 기본 빌드 통과 |
| --- | ---: |
| `tests/cases/issue_10231_bench_stages.rs` | 2 |
| `tests/cases/issue_3884_bench_json_failure_stdout.rs` | 5 |
| `tests/cases/issue_3884_g2_unknown_flags.rs`의 bench | 3 |
| `tests/cli_exit_codes_diagnostic_commands.rs`의 bench | 1 |

`cargo build --locked -p rhwp --bin rhwp --features native-skia` 후
`rhwp bench samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx -n 1 --stages`에서
2쪽의 여섯 구간을 모두 측정했다. Native Skia 구성의 `issue_10231_bench_stages` 4건도 통과했다.

처음 만든 사전 검사 입력은 떠 있는 도형만 있어 본문 캐럿을 찾을 수 없었다.
본문을 넣어 다시 실행하자 평행 그림자는 일반 도형과 변환으로 분리되어 PDF 출력까지 성공했다.
`src/paint/parallel_shadow.rs`와 `src/model/shape/shadow.rs`를 확인해 분리할 수 없는 원근 그림자(9)를
거절 사례로 사용했다. 원본 0쪽의 `UnsupportedShapeShadow`와 래스터 측정 성공을 함께 검사한다.
