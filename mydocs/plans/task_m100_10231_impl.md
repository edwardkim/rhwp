# #10231 렌더·편집 경로의 단계별 벤치와 작업량 회귀 검사 — 구현 계획서

[수행 계획](task_m100_10231.md) · [이슈 #10231](https://github.com/edwardkim/rhwp/issues/10231) · 2026-12-12 · 구현 계획과 다섯 단계 일괄 승인

기준은 `affde1d04fe65724f6ed8e524e2b35a7ffffd3b6`이다. 공용 Native 진단과 바인딩까지 한 PR에 담아
업스트림 `devel`에 제출한다. 코드 변경은 아래 다섯 단계로 나누고 각 단계의 분석, 실제 실행 명령과 결과를
`mydocs/working/task_m100_10231_stage<N>.md`에 기록한다. 첫 단계에 두 계획서를, 마지막 단계에
`mydocs/report/task_m100_10231_report.md`를 포함한다.

## 1. 단계별 측정 경로

[bench.rs](../../src/diagnostics/bench.rs)의 기존 워밍업과 네 열, 합계, TSV 순서를 유지한다.
기존 `layout`은 `max(0, median(load) − median(parse))` 추정치다. 아래 여섯 값은 이 합계에 더하지 않는다.
기존 명령의 실행 비용을 유지하기 위해 확장 측정은 명시적으로 요청할 때만 실행한다.
사람용 `--stages`는 추가 표를 출력하고 2단계의 `--json`은 같은 여섯 값을 자동으로 포함하도록 제안한다.

| 측정값 | 한 번의 측정 범위 | 섞이지 않게 할 비용 |
| --- | --- | --- |
| `layerTree` | 별도로 연 문서에서 매 쪽 `build_page_layer_tree_shared_with_profile`을 Screen으로 호출 | 기존 SVG가 채운 캐시를 재사용하지 않는다. |
| `layerJson` | 바로 위에서 받은 트리의 `to_json()` 호출. 그림과 글꼴은 기본 옵션대로 포함 | 트리 생성, JSON 캐시 조회와 출력 파일 쓰기를 분리한다. |
| `skiaRaster` | 같은 트리에 `SkiaLayerRenderer::render_pixels_with_options`로 배율 1의 CPU RGBA 픽셀 생성 | PNG 인코딩과 파일 쓰기를 제외한다. 한 문서의 렌더러를 쪽 사이에 재사용한다. |
| `directPdf` | 별도로 연 문서의 전쪽에 `render_pages_pdf_direct_native_with_diagnostics`를 Print로 한 번 실행 | 인쇄 트리·사전 검사·링크·PDF 생성은 포함한다. 호환 PDF로 우회하지 않는다. |
| `hitTest` | 첫 지원 본문 위치의 캐럿 높이 중앙에서 `native_hit_test` 1회. 내부 JSON 해석 포함 | 위치 탐색과 캐럿 준비를 먼저 끝내고 캐시가 준비된 조회임을 표시한다. |
| `insertText` | 같은 초기 문서의 같은 본문 위치에서 `insert_text_native`로 ‘가’ 삽입 1회 | 앞선 회차의 편집을 이어받지 않는다. 문서 열기와 변경 내용 확인은 타이머 밖에서 수행한다. |

- 쪽별 측정값은 한 회차의 전쪽 합을 먼저 구하고, 워밍업 한 회를 제외한 회차들의 중앙값을 구한다.
  문서와 쪽 산출물의 수명을 짧게 유지한다. 한 쪽의 픽셀과 JSON은 다음 쪽에 누적하지 않는다.
- 본문은 빈 `cell_path`와 문자 오프셋 0에서 `check_native_interaction_support`와 `native_caret_rect`를 통과한 위치를 사용한다.
  실제 hit-test 반환 위치가 유효한지, 삽입 전후 텍스트가 맞는지 확인하고 원본 파일은 그대로 둔다.
- 기본 빌드와 `native-skia` 빌드를 각각 실행한다. 기능 비활성, 지원 본문 부재, Direct PDF 사전 검사 거절을 구분한다.
  실제 실행 중 발생한 오류나 일부 회차 실패는 성공 회차만 모아 중앙값으로 발표하지 않는다.
- 새 검사는 `tests/cases/`에서 일반 문서, 본문 위치가 없는 입력, 기능 비활성, 거절과 실제 오류를 다룬다.
  기존 `cli_exit_codes_diagnostic_commands`와 #3884도 실행한다.

## 2. JSON과 명령 설명 동기화

[성능 로드맵 R53](../tech/agent_roadmap/track_f_scale_perf.md)에 따라 성공 시 버전이 있는 단일 객체를 한 줄로 출력한다.
기존 `--batch` 입력의 정렬과 `-n 0`을 1회로 처리하는 규칙은 보존한다.

| 필드 | 계약안 |
| --- | --- |
| `schemaVersion`, `metric`, `unit`, `note` | 버전 1.0, 중앙값, ms, 동일 환경에서의 비교 지침과 조판 추정식 |
| `iterations`, `warmups`, `nativeSkia` | 유효 반복 수, 제외한 워밍업 수, 해당 빌드의 기능 여부 |
| `samples[]` | 파일명, 입력·HWPX 바이트 수, 쪽 수, 측정한 본문 위치, 기존 네 값과 기존 합계, 추가 여섯 값 |
| 단계별 결과 | 측정된 값은 유한한 0 이상 수치다. 미실행 값은 null과 사유를 함께 내고 Direct PDF 거절은 원 쪽과 사유를 보존한다. |
| `work` | 3단계에서 측정 구간별 정수 카운터를 추가한다. 시간과 단위를 섞지 않고 실행하지 않은 작업과 관측한 0회를 구분한다. |

1. 표·JSON·TSV가 같은 측정 결과를 소비한다. `--json --tsv`에서는 TSV까지 쓴 다음 JSON만 표준 출력에 낸다.
   미등록 옵션은 종료 코드 2, 전체·부분 처리 실패와 TSV 쓰기 실패는 1이며 모두 표준 출력 0바이트를 요구한다.
2. `tests/diagnostics_flag_contract.rs`와 #3884 G1·G2의 기존 세 검사를 새 계약에 맞게 전환한다.
   유효한 JSON을 파싱하고 사람용 문구 혼입을 검출한다. `--jsonx` 같은 오타, 값 누락, 혼합 실패를 별도로 검증한다.
   `dump`와 `diag`의 거부 검사는 그대로 둔다.
3. `src/cli/catalog.rs`, `src/cli/metadata/{capabilities/extended,help/public}.rs`, CLI 매뉴얼을 맞춘다.
   `bench --batch`와 별개의 `batch <명령>` 지원 여부는 변경하지 않는다.
4. [JSON 명령과 MCP 일치 검사](../../tests/cli_json_contract.rs)에 맞춰 `src/cli/metadata/mcp/advanced.rs`에
   `hwp_bench`를 등록한다. 읽기 전용 단일 파일에 한정하고 폴더 스캔·파일 쓰기 인자는 노출하지 않는다.
   [출처 지도](../../crates/rhwp-contracts/src/provenance.rs)와 [필드 사전](../manual/agent_knowledge_map.md)을 함께 갱신한다.
5. `cli_catalog_contract`, `cli_scoped_help_contract`, `cli_json_contract`, `capabilities_schema_contract`,
   `provenance_contract`, `knowledge_map_field_dictionary_contract`, `mcp_tool_annotations_contract`를 실행한다.
   실제 CLI 출력과 선언한 필드의 누락·잉여를 양방향으로 대조한다.

## 3. 작업량과 회귀 검사

[기존 카운터](../../src/diagnostics/perf_counters.rs)의 스레드별 포화 누적 방식으로 각 구간 전후의 차이를 구한다.
다른 테스트에 영향을 주는 전역 초기화를 피한다. worker가 실행한 작업은 해당 세션의 응답에서 읽는다.

| 작업 | 기록 위치 | 양성 대조와 재사용 검사 |
| --- | --- | --- |
| 쪽 트리 복사 | `src/renderer/render_tree.rs`의 `PageRenderTree` 복제. 파생 Clone을 직접 구현할 때 기존 root와 frame을 모두 보존한다. | 명시적 복사 1회와 빌림 0회를 비교한다. 공유 참조 획득은 세지 않는다. |
| 레이어 트리 생성 | `src/paint/builder.rs`의 공통 `build_with_print_footer` | 새 문서에서 최초 생성, 동일 프로필 재조회 시 동일 Arc와 추가 생성 0회, 다른 프로필 생성 여부를 검증한다. |
| 재조판 문단 | `src/renderer/typeset/section.rs`에서 한 번에 처리한 문단 범위와 `src/renderer/pagination/engine.rs`의 실제 진행량 | 최초 로드 구간을 제외한다. 재조판을 유발하는 편집과 단순 조회를 비교한다. 분할 표의 중단·재개는 같은 문단을 중복 집계하지 않는다. |
| 타일 재생 | `src/native_host/region_cache.rs`의 기존 `tile_replays` | [기존 회귀](../../tests/cases/issue_536_native_region_cache.rs)에서 첫 요청 증가, 같은 영역 재요청 증가량 0, RGBA 동일성을 확인한다. |
| 문서 스냅샷 | `src/document_core/commands/document.rs`의 `save_snapshot_native` | `src/native_host/editor.rs`의 `current_baseline`이 직전 결과를 재사용하는 연속 편집과 잘못된 revision의 사전 거절을 대조한다. |

새 작업량 검사는 최소 세 건을 독립적으로 실행한다. 최초 생성이 실제로 발생하는 대조군을 두고,
계측이 빠지거나 반복 작업이 다시 생겼을 때 검사가 이를 탐지하는지 확인한다.
정확한 횟수와 상한은 승인 후 실제 경로를 재현해 정한다. 기존 정책을 최적화하거나 시간 임계값을 두지 않는다.

## 4. Native 열기와 추정 항목 확인

- `src/native_host/runtime/worker.rs`에서 실제 `Open` 실행 구간에 한해 요청별로 측정한다.
  `src/document_core/commands/document.rs`의 파싱, 스타일 해석, 문단 재구성, 페이지네이션과
  `src/native_host/mod.rs`의 글꼴 준비를 구분한다. 글꼴 변경으로 다시 조판하는 비용은 글꼴 준비에 한 번만 반영한다.
- `src/native_host/runtime.rs`에서 완료 결과와 단계별 값을 함께 이동시킨다. 기존 Rust 수신 API와 공개 구조체를 유지하고
  `bindings/Native/src/session.rs`에서 성공한 열기 완료 응답의 `requestId` 옆에만 `openTimingsUs`를 추가한다.
  시간 단위는 정수 마이크로초다. 모르는 값은 생략한다. 중간 실패나 취소 뒤 다음 요청으로 수치가 넘어가면 안 된다.
- [장문서 측정 도구](../../bindings/Native/examples/native_long_document_probe.py)는 새 필드가 없어도 동작해야 한다.
  `openMs`와 `openToFirstTileMs`를 유지한다. 시작·대기·전송과 기타 초기화가 있으므로 내부 단계 합과 일치를 강제하지 않는다.
- `issue_536_native_runtime`, `native_worker_contract.py`, `native_worker_file_store_contract.py`로 구버전 응답,
  연속 열기·교체, 실패, 취소, 일반 Info 요청을 확인한다. 셀 입력은 `benchmark_cell_typing.py`로 비교한다.
- M4는 임시 경로의 복구 저장, `native_search_contract.py`의 검색, worker hit-test와 실행 취소 이력의 메모리 계측을 확인한다.
  문서 스냅샷의 개수와 실제 보관 바이트를 구분한다. M6는 Chromium의 기존 스크롤 측정과 `e2e:issue-3137-perf`를
  실행해 WASM 호출별·편집 단계별 누락을 재현한다. 중첩 호출의 포괄 시간을 더하지 않는다.
  두 항목 모두 확인된 공백만 보완하며 나머지는 제외 근거를 기록한다.

## 5. 거대 셀, release 비교와 기준선

[거대 셀 회귀](../../tests/issue_1949_giant_cell_render_perf.rs)의 전쪽 SVG 루프에서
`src/renderer/layout/table_layout.rs`의 `cell_units_uncached`가 실제로 처리한 문단 수를 센다.
최초 셀 계산과 같은 셀을 쪽마다 다시 계산하는 경우를 구분해 상한을 정한다. 115쪽과 기존 SVG 검사는 유지한다.

[비교 벤치](https://github.com/edwardkim/rhwp/blob/dd02c9d02b92115294c81d1a57dc735cced24d2e/gym/tools/competitive_bench.py)와 `gym/docs/competitive_bench.md`의 자동 탐색, 재현 명령,
결과 설명을 release 기본값으로 통일한다. release가 없으면 준비 명령을 안내한다. 이전 JSON에서 읽은 빌드 조건은 보존한다.
새 release 결과와 기존 debug 결과를 각각 검증하고, 실제 출처가 불확실하면 빌드 종류를 단정하지 않는다.

### 검증 입력 준비 결과

기준 커밋의 [영수증 색인](../../tools/oracle_public/print_receipt_index.json)에서 공공기관 인쇄 기록의 SHA-256을 확인했다.
아래 네 건은 입력과 PDF 양쪽 SHA-256 및 `pdfinfo`의 쪽수가 기록과 일치했다. 인쇄 제품은 한컴 2020 11.0.0.9172다.
표에는 해시 앞 12자리를 표시한다.

| 공개 입력 | 입력 | 인쇄본 | 쪽 |
| --- | --- | --- | ---: |
| `samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx` | `6f135b68115c` | `279f409767d8` | 2 |
| `samples/hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free.hwp` | `5bbe230d94cf` | `c4417d9eea96` | 4 |
| `samples/hwp/korean-public-institutions/seoul-south-program-form-2026-script-free.hwp` | `fe17fd32070e` | `bd881e18f5b1` | 3 |
| `samples/hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free.hwp` | `e859afffa7e4` | `2309d7eb854a` | 6 |

별도로 수행 계획의 수식 문서와 #1949를 측정한다. #1949는 115쪽의 원본 인쇄 기록과 입력 해시를 대조한 뒤 기준을 확정한다.
기준 커밋에서 `python3 -m unittest discover -s scripts/tests -p 'test_gym_competitive_bench*.py'` 157건이 통과했다.
Rust 1.93.1에서 Native Skia의 잠금 파일 의존성 확인도 통과했다. 처리 시간, 작업량과 시각 일치율은 아직 미측정이다.

### 제출 전 검증

1. 단계별 집중 검사 뒤 커밋한다. 최종 제출 후보는 별도 작업 트리에서 검증하고 변경 시 영향받은 검사를 다시 실행한다.
   [로컬 검증 4.3](../manual/pr_review/local_validation.md)에 따라 통합 suite 준비, fmt, 기본·WASM Clippy,
   workspace 빌드와 전체 대상 Clippy, 정책 검사, 최소 글꼴 환경의 전체 release-test와 Native Skia 라이브러리·통합 모듈을 순차 실행한다.
2. 새 WASM과 브라우저 로드 해시를 대조한다. Studio를 변경하면 Node 24와 잠금 파일 기준 설치, 타입 검사, 단위 테스트,
   운영 빌드와 관련 E2E를 수행한다. 편집 후 두 번의 저장·재열기에서 내용 보존을 확인한다.
3. 같은 환경에서 release 빌드로 워밍업 1회 뒤 5회씩 측정한다. 세 종류 이상에서 실제 성공한 단계별 중앙값과 작업량을 보고한다.
   Native PNG 해시, SVG 바이트, PDF 추출 텍스트를 기준 커밋과 비교한다. 전쪽 Native·새 WASM TSV 및 대표 PNG를 확인하고
   글꼴로 설명되지 않는 98% 미만 쪽이나 전후 차이는 해소한 뒤 제출한다.
4. 최신 `upstream/devel`과 검증 SHA를 기록하고 공백, 기존 PR의 CI·충돌과 병합 시뮬레이션을 재확인한다.
   검증한 커밋을 포크 작업 브랜치에 올리고 Open PR 한 건에 실행 명령, 환경, 결과, 미측정·제외 근거와 에이전트 사용 내역을 남긴다.
