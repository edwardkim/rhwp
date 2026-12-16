# Native 참조 host 사용법

`native_host.py`는 Native C ABI를 사용하는 **창 없는 Python 표준 라이브러리 예제**다.
WASM·브라우저·DOM 없이 문서 열기, RGBA 렌더, 본문 편집·조합, 저장·재열기를 실행한다.
Python 3.9 이상과 `native-skia` 기능으로 빌드한 공유 라이브러리가 필요하다.
예제는 라이브러리를 자동 탐색하거나 빌드하지 않으므로 `--library`를 지정한다.

## 라이브러리 준비

저장소 루트에서 기존 공용 target을 재사용한다. worktree에서도 기본 작업공간의 같은 절대 경로를 쓴다.
다른 Cargo 작업이 끝난 뒤 순차 실행한다. 자세한 환경은
[개발 환경 안내](../../../mydocs/manual/dev_environment_guide.md)를 따른다.

```sh
cargo build --locked -p rhwp-native-ffi --features native-skia \
  --profile release-test --target-dir /home/tsjang/rhwp/target/pr-review
```

Linux 출력은 `target/pr-review/release-test/librhwp_native_ffi.so`다.
macOS는 `.dylib`, Windows는 `rhwp_native_ffi.dll`을 사용한다.
예제의 `/path/to/`와 target 경로는 실제 작업공간과 운영체제에 맞게 바꾼다.
호출 시에는 라이브러리와 입력·출력 경로를 절대 경로로 지정하면 현재 디렉터리에 영향을 받지 않는다.

## 새 문서 편집·저장

```sh
python3 /path/to/rhwp/bindings/Native/examples/native_host.py \
  --library /path/to/librhwp_native_ffi.so \
  --output /path/to/new-document.hwpx
```

빈 문서를 만들고 페이지 영역을 RGBA로 렌더한 뒤 hit-test·caret를 조회한다.
본문 편집에서 `ㄱ → 가 → 각` 조합을 한 번 확정하고 undo/redo를 실행한다.
HWPX 버퍼를 복사·해제하고 **새 파일**을 기록한 뒤 저장 revision을 acknowledge한다.
세션을 닫고 다시 열어 `rhwp_read_text`로 내용을 확인한다.
JSON 요약에는 렌더 메타데이터, 저장 진단과 재열기 결과가 포함된다.
픽셀 해시는 산출물의 신원이며 한컴과의 시각 일치 증거는 아니다.

## 기존 문서 조회·사본 저장

```sh
python3 /path/to/rhwp/bindings/Native/examples/native_host.py \
  --library /path/to/librhwp_native_ffi.so \
  --input /path/to/source.hwp \
  --output /path/to/new-copy.hwpx
```

`--input`을 지정하면 그 문서에서 편집 데모를 실행하지 않는다.
인라인 객체처럼 지원하지 않는 상호작용 대상은 명시적으로 보고하고 viewer 세션을 유지한다.
렌더·포맷 오류는 실패로 반환한다. 입력을 읽기만 하고 출력은 배타적으로 새로 만든다.
기존 대상·심볼릭 링크·원본 파일을 덮어쓰지 않는다. 이 예제 CLI는 암호 입력을 제공하지 않는다.

## 버퍼·저장·좌표 계약

- 파일 I/O는 host 책임이다. 파일 기록·flush·close가 끝난 뒤에만 저장 token을 acknowledge한다.
  기록 실패 시 token을 취소하고 이번 호출이 만든 미완성 파일만 제거한다.
  acknowledge 실패 시 완성된 출력은 보존한다.
- 이 예제의 새 파일 저장은 기존 파일 교체나 crash recovery journal 구현이 아니다.
  교체·복구 adapter는 `native_file_store.py`와 상위 bindings 안내를 참고한다.
- Native 결과 문자열은 `rhwp_string_free`로 해제한다. 렌더·저장 버퍼는 복사한 뒤
  `rhwp_session_buffer_release`로 해제한다. 실패 경로에서도 `finally`에서 세션을 닫는다.
- 세션 handle은 thread 소유이므로 모든 호출은 같은 thread에서 실행한다.
- `originX`/`originY`는 배율 적용 후 페이지 픽셀 좌표다. hit-test·caret는 배율 적용 전의
  페이지 조판 좌표다. 이 예제의 영역 배율은 1이므로 조판 좌표를 그대로 전달한다.

## 검증 명령

라이브러리 없이 파일 기록·정리·checkpoint 순서의 mock 계약만 확인한다.

```sh
python3 /path/to/rhwp/bindings/Native/tests/native_host_smoke.py --mock
```

실제 Native ABI에서 빈 문서 편집·저장·재열기와 입력 문서 조회·사본 저장을 확인한다.

```sh
python3 /path/to/rhwp/bindings/Native/tests/native_host_smoke.py \
  --library /path/to/librhwp_native_ffi.so
```

본문 도형과 수식의 좌표 선택, 속성 편집, 실행 취소, HWP·HWPX 재열기는 다음 명령으로 확인한다.
요청과 응답 형식은 [Native 본문 도형·수식 속성](../../../mydocs/tech/native_editable_objects.md)에 정리했다.

```sh
python3 bindings/Native/tests/native_editable_object_contract.py --library /path/to/librhwp_native_ffi.so
```

셀 범위를 지정할 때는 `tableCellGridRange` 기능을 확인하고 `tableCellSelection`에 현재 셀의 `anchor`, 쪽과 글꼴 세대, `gridRange`를 보낸다. `startRow`, `startColumn`, `endRow`, `endColumn`은 모두 0부터 시작하며 끝 좌표를 포함한다. 응답의 `gridRange`는 걸쳐 있는 병합 셀 전체를 포함하고, `bounds`는 요청한 쪽의 강조 영역을 담는다.

좌표 입력창처럼 강조 영역을 그리지 않는 화면은 `tableCellSelectionSummary` 지원 여부를 확인한 뒤 `anchor`와 `gridRange`가 있는 요청에 `"summaryOnly": true`를 추가할 수 있다. 이 요청은 페이지 그리기 트리를 조회하지 않으며, `bounds`와 `cellIndices`에 빈 배열을 반환한다. 병합 범위와 양 끝점, 실제 선택된 셀 수, 쪽·글꼴 세대·문서 버전 검증은 일반 범위 요청과 같다. 점, 이동 방향, 별도 `focus`, 전체 표 또는 개별 셀 목록으로 선택할 때는 일반 요청을 사용한다.

직사각형 범위의 `anchor`와 `focus`를 그대로 `tableCellAppearance`와 `executeCommand`의 `formatTableCells`에 사용한다. 예를 들어 배경은 `properties: {"fillType":"solid","fillColor":"#336699"}`로 지정한다. 테두리 방향은 `borderLeft`, `borderRight`, `borderTop`, `borderBottom`이며 `borderScope`는 `each`, `outer`, `inner`, `asOne`을 지원한다. 같은 범위의 변경은 한 번에 실행 취소할 수 있다. 선택 안에 보호 셀이 있거나 요청한 테두리가 보호된 이웃 셀과 공유되면 수정 요청을 거부한다.

```sh
python3 bindings/Native/tests/native_cell_block_format_contract.py --library /path/to/librhwp_native_ffi.so
```

mock 통과와 실제 라이브러리·대상 플랫폼 실행은 구분해 보고한다.
실행하지 않은 macOS/Windows SDK·OS UI·한컴 시각 검증을 완료로 해석하지 않는다.

## 장문서의 Native Skia CPU 타일 탐색

아래 명령은 실제 worker에서 첫 쪽·가운데 쪽·끝 쪽과 문서에 포함된 256·257쪽을 두 번씩 방문한다.
각 쪽의 왼쪽 위 최대 512×512 픽셀을 96 DPI로 렌더하고 RGBA 버퍼를 복사·해제한다.

```sh
python3 bindings/Native/examples/native_long_document_probe.py \
  --library /path/to/librhwp_native_ffi.so 'samples/2025 행정업무운영 편람(최종).hwp'
```

JSON에는 문서·라이브러리 해시, 실제 쪽수, 입력 바이트를 준비한 뒤 worker 생성부터 첫 타일 복사까지 걸린 시간,
각 쪽의 크기 조회부터 타일 복사까지 걸린 시간, 첫 방문 후와 캐시를 0바이트로 줄이기 전후의 통계가 들어간다.
`revisitTileHits`와 `revisitTileReplays`는 두 번째 방문에서 발생한 타일 적중 수와 재생 수다.
worker가 `tileReplays`를 제공할 때만 재생 수를 기록한다.
문서·리비전·글꼴 세대나 픽셀 형식이 요청과 다르거나
같은 쪽의 RGBA 해시가 달라지거나 캐시가 설정한 한도를 넘으면 명령이 실패한다.
Linux와 macOS에서는 Python 프로세스 전체의 최대 RSS를 바이트로 기록한다. 다른 플랫폼에서는 이 값이 `null`이다.
타일의 반복 일치와 한컴 기준 전쪽 시각 대조는 별도로 판정한다.

`--viewport`를 지정하면 `workerOpenViewport` 기능을 확인한 뒤 첫 쪽부터 열고
`readyPagesAtOpen`, `completeAtOpen`, `firstTile`을 추가로 기록한다.
`observedCompleteMs`는 첫 타일을 받은 뒤 `info` 조회에서 전체 조판 완료를 관찰한 시점이다.
먼저 받은 타일은 전체 쪽 수 필드가 확정되면 달라질 수 있어 완료 후 재방문 검사에서 분리한다.
아래 명령은 같은 라이브러리에서 두 경로의 확정 쪽 수와 전쪽 RGBA 해시를 비교한다.
`--all-pages`는 탐색 지표를 기록한 뒤 캐시를 비우고 96 DPI로 각 쪽 전체를 그린다.

```sh
probe=bindings/Native/examples/native_long_document_probe.py
lib=/path/to/librhwp_native_ffi.so
doc='samples/2025 행정업무운영 편람(최종).hwp'
mkdir -p output
python3 "$probe" --library "$lib" --all-pages "$doc" >output/sync.json
python3 "$probe" --library "$lib" --viewport --all-pages "$doc" >output/viewport.json
jq -se 'length == 2 and (.[0].pageCount == .[1].pageCount) and (.[0].finalPages == .[1].finalPages)' output/sync.json output/viewport.json
```

`openTimingsUs`는 worker의 성공한 `Open` 또는 `OpenViewport` 완료 응답에서 읽은 단계별 시간이다.
각 값은 정수 마이크로초이며 파싱(`parse`), 스타일 해석(`styles`), 문단 재구성(`recompose`),
페이지네이션(`pagination`), Native Skia 글꼴 준비(`fontPreparation`)를 구분한다.
글꼴 준비 중 다시 조판한 시간은 글꼴 준비에만 포함한다. 측정하지 않은 단계는 생략한다.
구버전 worker가 이 필드를 제공하지 않으면 보고서에서도 생략한다.
`openMs`에는 worker 생성, 대기, 데이터 전송과 기타 초기화도 포함되므로 단계 합과 다를 수 있다.

## 표 안의 한글 입력 시간 측정

저장소의 17쪽 중첩 표 HWP와 1쪽 휴가 신청서 HWPX를 열고 셀에 `한글입력확인`을 한 글자씩 확정한다. 문서 열기와 입력 위치 설정을 마친 뒤 각 `applyImeEdit` 호출의 경과 시간과 호출 스레드의 CPU 시간을 밀리초 단위로 기록한다. 화면에 새 프레임이 표시될 때까지의 시간은 별도로 측정해야 한다.

```sh
python3 bindings/Native/examples/benchmark_cell_typing.py \
  --baseline-library /path/to/baseline/librhwp_native_ffi.so \
  --library /path/to/candidate/librhwp_native_ffi.so --rounds 16 > typing.json
```

두 라이브러리를 같은 컴파일러와 빌드 옵션으로 준비한다. 각 회차는 버전마다 새 프로세스로 시작하며 기준과 후보의 실행 순서를 번갈아 배치한다. JSON에는 문서·버전별 중앙값과 음절별 원본 측정값이 담긴다. 하나의 빌드만 측정하려면 `--baseline-library`를 생략한다. Native Skia 빌드에 `--render-patch`를 추가하면 한 글자를 확정하기 직전부터 새 캐럿을 찾아 그 주변의 RGBA 픽셀을 호스트 메모리로 복사하기까지의 시간도 기록한다.

`--worker-operations`를 추가하면 각 회차의 입력 측정을 마치고 별도 worker에서 같은 문서를 다시 연다.
같은 셀에 `한글입력확인`을 한 번에 삽입한 뒤 아래 작업을 한 번씩 측정한다.
`runs[].worker_ms`는 각 회차의 경과 시간이며 `median_worker_ms`는 작업별 중앙값이다.
단위는 밀리초이며 요청 전송과 완료 대기가 포함된다.

- `search_text`는 삽입한 문자열을 최대 2건까지 검색해 응답을 받는 시간이다.
- `hit_test`는 편집 후 캐럿 위치에서 hit-test 응답을 받는 시간이다. 캐럿 좌표는 측정 전에 조회한다.
- `recovery_autosave`는 HWPX 복구본 준비, 버퍼 복사, 임시 폴더에 게시 및 검증, 저장 토큰 취소까지의 시간이다.
  원본을 덮어쓰지 않으며 저장 전후 편집 상태가 같은지 확인한다. 임시 폴더는 회차마다 삭제한다.

worker가 제공하는 `canUndo`로 이력 생성 여부를 확인한다. 이력의 실제 메모리 사용량은 ABI에서 제공하지 않아 미측정이다.

## 지원 범위

이 예제의 편집 데모는 지원되는 본문 텍스트 범위다. cell 편집·inline control affinity,
OS 키 바인딩·clipboard transport·접근성 등록·창·GPU 표시·OS IME 후보창을 구현하지 않는다.
조합 이벤트는 코드가 직접 공급한다. HWPX는 현재 editor focus 대신 원본/기본 caret 정책을
보존할 수 있으므로 `caretSaved`·`caretPreservedFromSource`를 확인한다.
`save.report`의 내용 손실 진단은 실제 앱의 저장 UI에서 판단할 정보로 전달해야 한다.
