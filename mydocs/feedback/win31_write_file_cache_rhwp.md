# 피드백 — Windows 3.1 Write의 파일 캐시를 rhwp 대용량 문서에 적용하는 방법

2026-12-30 · Windows 3.1 소스 연구 제2장 · 2027년 1분기 성능 개선 검토용

**반복 그림은 공통 트리에서, 다시 찾은 쪽은 Canvas2D와 Native Skia에서 각각 측정한다.**
같은 그림을 읽어도 쪽별 그리기 명령을 만들면서 원본이 복제될 수 있다. 한편 Native의 전체 쪽 캐시는
네 쪽까지만 보관한다. 다섯 쪽을 같은 순서로 재방문하자 24 MiB에서도 적중이 없었고, 같은 예산의
타일 캐시에서는 30개 모두 적중했다. 2절은 그림 복사, 3절은 두 출력 경로와 재방문 실험을 다룬다.

- **목표**는 현재의 한컴오피스 대비 조판·렌더링 품질을 유지하면서 긴 문서의 열기와 쪽 이동 비용을 줄이는 것이다.
- **상태**는 소스 검토, 캐시 분리 실험, 기존 WASM·Native 빌드의 화면 API 실험까지다. 제품 코드는 변경하지 않았다. 실제 편집기의 응답 시간 개선은 아직 검증하지 않았다.
- **기준**은 rhwp `a313c908a43d`이며, 문서 작성 시 `427042ac0cc0`에서 관련 파일의 차이가 없음을 확인했다.
  두 출력 경로는 `347a25dd14c0`에서 추가로 검토했다. 적용 전에는 대상 브랜치의 심볼과 기존 개선 이력을 다시 확인한다.

**후속 실측** · [383쪽 행정업무운영 편람의 Canvas2D·Native 성능 보고서](../report/handbook383_canvas_native_r1_20261230.md)에서
문서 열기, 첫 쪽 우선 조판, 반복 이동, 전 쪽 순회와 Native 전체 쪽·타일의 픽셀 차이를 확인했다.
이 편람에서 파싱 시간의 비중은 동기 열기 기준 Canvas 11.4%, Native 전체 쪽 6.6%였다.
첫 화면 개선은 부분 조판부터, 이동 성능은 192·257쪽의 첫 그리기와 재방문부터 검토한다.
아래 반복 그림의 83.3% 감소는 독립적인 캐시 실험 결과다.

**제3장** · [Windows 3.1 Write는 언제 쪽을 나눴을까](win31_write_pagination_rhwp.md)에서 원본의 쪽 경계 결정과 편집 후 이동을 실험하고, 편람의 큰 표에 진입할 때 드는 시간을 분석했다.

## 1. 개발 에이전트가 먼저 할 일

| 순서 | 확인할 질문 | 첫 실험과 판단 근거 |
|---|---|---|
| 1. 반복 그림 | 캐시에 적중한 뒤에도 같은 그림을 몇 벌 보관하는가? | `test-image.hwpx`에서 쪽 렌더 트리와 레이어 트리의 그림별 할당 수와 보유 바이트를 센다. 여러 노드가 동일한 읽기 전용 데이터를 보유하는 경로 한 곳에 공유 읽기를 적용해 비교한다. |
| 2. 원본 컨테이너 | 본문 파서와 지연 로딩 리더가 같은 입력 전체를 각각 복사하는가? | HWP와 HWPX별로 리더 생성 횟수, 복사한 바이트, 두 버퍼가 동시에 살아 있는 시간과 최대 메모리를 잰다. |
| 3. 쪽 이동 | 미리 준비한 이웃 쪽 때문에 방금 본 쪽을 다시 그리는가? | Canvas 일반·워커와 Native 전체 쪽·타일을 나눠 `1 → 2 → 1`, 다섯 쪽 정순·역순 재방문, 먼 쪽 왕복을 기록한다. 조판·그리기·화면 재사용 횟수를 구분한다. |

세 실험을 각각 같은 기준 빌드와 비교한다. 첫 실험에서 중복 보관이 관측되지 않으면
`ImageNode` 타입 변경을 보류하고, 어느 단계에서 데이터가 이미 공유되거나 폐기되는지 기록한다.

## 2. 핵심 근거 — 캐시 적중과 데이터 복사는 별개의 비용이다

### rhwp에서 확인한 호출 경로

1. [그림 배경](../../src/renderer/layout/fill_background.rs#L78)과
   [그림 글머리표](../../src/renderer/layout/paragraph_layout/picture_bullet.rs#L32) 등은
   [`find_bin_data_bytes`](../../src/renderer/layout/utils.rs#L41)를 통해
   `load_limited(MAX_BIN_DATA_BYTES)`를 호출한다.
2. [HWP 리졸버](../../src/parser/mod.rs#L2237)와 [HWPX 리졸버](../../src/parser/hwpx/mod.rs#L145)는
   캐시 사용이 허용된 경우 [`BinDataReadCache`](../../src/model/bin_data.rs#L183)를 이용한다.
   캐시는 컨테이너별로 최대 16개, 합계 8 MiB까지 유지한다. 조회 키에 읽기 상한도 포함한다.
3. [`load_limited`](../../src/model/bin_data.rs#L232)는 적중 시 `hit.to_vec()`을 반환한다.
   [`load_limited_shared`](../../src/model/bin_data.rs#L247)는 같은 상황에서 기존 `Arc<[u8]>`를 반환한다.
   [`BinDataBytes::Loaded`](../../src/model/bin_data.rs#L388)는 공유 API에서도 새 할당이 생길 수 있다.
4. [`ImageNode.data`](../../src/renderer/render_tree.rs#L1910)는 `Option<Vec<u8>>`이고
   노드는 `Clone`을 파생한다. 공유 API를 호출한 직후 다시 `Vec`으로 바꾸면 복사 지점만 옮겨진다.

### 실측 — 한 그림을 다섯 번 조회하고 반환값을 모두 유지한 경우

[시험 문서](../../samples/test-image.hwpx)의 `Contents/section0.xml`에서
`binaryItemIDRef="image1"` 참조 5개를 확인했다. `BinData/image1.bmp`는 128,526바이트다.
이 바이트를 공급하는 함수를 두고, 각 API마다 새 캐시에서 같은 키와 같은 상한으로 5회 조회했다.
반환값을 모두 살려 둔 채 데이터 시작 주소가 같은 버퍼는 한 번만 합산했다.

| 측정값 | `load_limited` | `load_limited_shared` |
|---|---:|---:|
| 공급 함수 호출 / 캐시 적중 | 1회 / 4회 | 1회 / 4회 |
| 호출자가 보유한 고유 버퍼 | 5개 | 1개 |
| 호출자가 보유한 데이터 | 642,630 B | 128,526 B |
| 캐시까지 포함한 고유 데이터 | 771,156 B | 128,526 B |

**이 조건에서 캐시와 반환값의 고유 데이터 합계가 642,630바이트(83.3%) 감소했다.**
입력 원본, 할당기 비용, 디코딩된 픽셀과 화면 버퍼는 집계에서 제외했다. XML 참조 수는 실험의
반복 횟수로 사용했다. 실제 화면에서 다섯 노드가 동시에 유지되는지, 전체 프로세스 메모리와
표시 시간이 얼마나 줄어드는지는 제품에서 따로 측정해야 한다. 재현 명령은 부록 A에 있다.

### 적용 시 지킬 조건

- **공유 범위**는 변하지 않는 원본 그림 바이트로 한정한다. 밝기, 자르기, 배치, 변환과 효과는
  노드별로 유지한다. 읽기만 하는 소비자는 슬라이스를 사용하고, 변경이나 소유권 이전이 필요한 경계에서만 복사한다.
- **호환성**을 확인한다. `ImageNode.data`와 [생성자](../../src/renderer/render_tree.rs#L2088)는 공개되어 있다.
  내부 공유 경로를 먼저 검토하고, 필드 타입을 바꾸면 기존 Rust 호출자와 직렬화, Native·WASM 출력에 미칠 영향을 기록한다.
- **읽기 제한**을 유지한다. [기존 제한 읽기 테스트](../../src/model/bin_data.rs#L634)처럼 상한이 작아지면
  원본을 다시 검사한다. OLE 접두사 처리, 빈 값, 상한 초과, 예약·취소 검사가 필요한 경로도 확인한다.
- **수명과 메모리**를 구분한다. LRU에서 항목을 제거해도 렌더 트리가 `Arc`를 들고 있으면 데이터는 남는다.
  캐시 내부 집계와 살아 있는 전체 고유 바이트를 따로 보고한다. 그림 교체·실행 취소·문서 닫기 후에도 확인한다.

## 3. Canvas2D와 Native Skia에서 무엇이 재사용되는가

**그림 원본, 쪽별 그리기 명령, 최종 화면을 따로 센다.** 앞 절의 83.3%는 원본 읽기 실험에만 적용된다.
아래에서는 화면용 `Screen` 프로필을 추적했다. [Studio의 CanvasKit 선택 분기](../../rhwp-studio/src/view/page-renderer.ts#L223)와
인쇄·PDF 출력은 이 비교에서 제외했다.

### 공통 경로 — 조판 결과에서 그리기 명령까지

- [Native 진입점](../../src/document_core/queries/rendering.rs#L1626)은 `require_portable_metrics()`를 통과한 뒤
  WASM도 호출하는 [공통 함수](../../src/document_core/queries/rendering.rs#L1689)로 들어간다.
  함수 이름에 `canvas`가 들어 있어도 이 단계에서 브라우저에 그리지는 않는다.
  각 실행 환경이 자기 문서 안에서 `Arc<PageLayerTree>`를 재사용한다. WASM과 Native의 메모리는 서로 독립적이다.
- [레이어 캐시 적중](../../src/document_core/queries/rendering.rs#L1787) 시 저장된 트리를 바로 반환한다.
  빗나가면 [`PageRenderTree`](../../src/renderer/render_tree.rs#L2724)를 가져와 [레이어 트리를 만들고 보관](../../src/document_core/queries/rendering.rs#L2017)한다.
  레이어 캐시가 빗나가도 조판 결과나 쪽 렌더 트리는 남아 있을 수 있다.
- [그림 처리](../../src/paint/builder.rs#L782)에서 빌린 `ImageNode`가
  [`into_owned()`](../../src/paint/builder.rs#L885)까지 빌린 상태로 오면 노드와 그 안의 `Vec`을 복제한다.
  [`PaintOp::Image`](../../src/paint/paint_op.rs#L377)는 노드와 선택적인
  [변환 결과](../../src/paint/paint_op.rs#L49)를 함께 소유할 수 있다.
  원본과 변환 결과의 크기를 따로 기록하고, 원본을 버리는 분기까지 일괄 복제로 세지 않는다.

### 두 출력 경로에서 달라지는 비용

| 경로 | 실제 동작 | 개발 시 분리해서 잴 값 |
|---|---|---|
| Studio Canvas2D | [본문 레이어](../../rhwp-studio/src/view/page-renderer.ts#L939)를 요청하면 [WASM](../../src/wasm_api.rs#L246)이 트리를 `WebCanvasRenderer`로 그린다. [부분 조판 워커](../../rhwp-studio/src/core/viewport-document.worker.ts#L112)는 [같은 Canvas2D 경로](../../src/wasm_api.rs#L1570)로 `OffscreenCanvas`에 그린 뒤 `ImageBitmap`을 전달한다. | [그림·디코딩 캐시](../../src/renderer/web_canvas.rs#L148), [Studio 쪽 화면 캐시](../../rhwp-studio/src/view/canvas-view.ts#L1750)의 적중·축출·[픽셀 예산](../../rhwp-studio/src/view/page-surface-lru.ts#L10), 워커의 그리기·전송·표시 횟수 |
| Native Skia | [`renderRegion`](../../src/native_host/region_cache.rs#L446)은 보관된 쪽에서 요청 영역을 읽으면 트리 조회 전에 반환한다. [`renderTiledRegion`의 일반 경로](../../src/native_host/region_cache.rs#L641)는 트리를 얻고 타일별로 재사용을 판단한다. | [그림 리소스](../../src/renderer/skia/image_cache.rs#L10), [쪽·타일 통계](../../src/native_host/region_cache.rs#L38)의 `hits`, `replays`, `tileHits`, `tileReplays`, `tileTreeReplays`, 호스트로 복사한 바이트 |

그리기 명령을 재생할 때도 비용이 다르다. [Canvas](../../src/renderer/web_canvas.rs#L1124)는 변환 결과가 있으면
[임시 노드 생성 중 `resolved.cloned()`](../../src/renderer/image_resolver.rs#L915)으로 변환 바이트를 복제한다.
[Skia](../../src/renderer/skia/renderer.rs#L2590)는 그 지점에서 변환 결과 또는 원본의 슬라이스를 빌린다.
두 경로 모두 [자르기 영역을 보정할 때](../../src/renderer/image_resolver.rs#L950) 노드 복제가 생길 수 있다.
**트리에 남는 바이트와 재생 중 잠시 복사한 누적 바이트를 구분한다.** 변환 결과가 없는 그림에는
Canvas의 위 복사량을 더하지 않는다. 아래 화면 실험으로 이 분기의 실행 횟수까지 알 수는 없다.

우선 두 경로에서 `ImageNode`와 `PaintOp::Image`가 같은 원본을 중복 보관하는지 확인한다.
Canvas 재생 시 변환 바이트 복사가 따로 크다면, 임시 노드의 자르기·효과 보정은 유지하면서 바이트만
빌려 읽는 방식을 별도 변경으로 시험한다. 이때 Native의 글꼴 검사를 포함한 공통 호출 규약은 유지한다.

### 화면 실험 — 같은 그림을 쓰는 다섯 쪽을 두 번 그리기

기존 로컬 빌드로 `test-image.hwpx`를 열고 배율 1에서 매번 전체 쪽(794 × 1,123픽셀)을 요청했다.
첫 방문은 1→2→3→4→5, 재방문은 같은 순서 또는 5→4→3→2→1이다. 쪽 번호는 1부터 표기했다.
각 경로 안에서 같은 쪽의 첫 방문과 재방문 RGBA 해시가 일치했다. 경로 간 속도나 화질의 우열은 평가하지 않았다.

**Canvas2D** · Chrome 159.0.8154.59, DPR 1, `pkg/rhwp_bg.wasm` 0.9.3(이하 SHA-256 앞 12자리 `941270140a18`)을 썼다.
정순으로 두 번 돌며 매번 새 출력 캔버스에 [`renderPageToCanvas`](../../src/wasm_api.rs#L1537)를 직접 호출했다.
출력 캔버스의 `drawImage` 호출은 총 10회였고 열 번 모두 같은 212 × 202 원본 캔버스 객체를 받았다.
이는 그림을 그릴 때의 입력 객체 재사용을 보여 준다. WASM 안의 바이트 복사·디코딩 횟수는 별도 계측이 필요하다.
Studio의 화면 캐시와 워커는 이 호출에서 거치지 않았다.

**Native** · WSL의 `target/pr-review/release-test/librhwp_native_ffi.so`(`af4476670682`)로
API·예산·방문 순서마다 새 세션을 열었다. 표에는 두 번째 순회에서 증가한 횟수만 적었다.
전체 쪽 요청은 한 쪽당 1건, `renderTiledRegion` 한 번에 필요한 타일은 한 쪽당 6개다.

| 예산 | 재방문 순서 | 전체 쪽 적중 / 요청 | 타일 적중 / 요청 | 타일을 위해 트리를 재생한 횟수 |
|---|---|---:|---:|---:|
| 8 MiB | 정순 | 0 / 5 | 0 / 30 | 5 |
| 8 MiB | 역순 | 2 / 5 | 12 / 30 | 3 |
| 16 MiB | 정순 | 0 / 5 | 0 / 30 | 5 |
| 16 MiB | 역순 | 4 / 5 | 24 / 30 | 1 |
| 24 MiB | 정순 | 0 / 5 | 30 / 30 | 0 |

**왜 24 MiB에서도 전체 쪽 적중이 0회인가?** 한 쪽의 RGBA는 3,566,648바이트다.
다섯 쪽이 24 MiB 안에 들어가지만 [전체 쪽은 최대 4개, 타일은 최대 64개](../../src/native_host/region_cache.rs#L15)다.
[교체 로직](../../src/native_host/region_cache.rs#L218)에 따라 첫 순회 뒤 2~5쪽이 남는다.
다시 1쪽을 넣으면 다음에 필요한 2쪽이 밀려난다. 이 일이 다섯 번 이어진다.
타일 30개는 24 MiB에서 두 제한을 모두 통과했다. 기본 예산은 8 MiB다.
**예산 변경을 결정하기 전에** 실제 뷰포트 크기와 이동 방향별로 항목 수, 바이트, 선행 그리기 중
어느 조건이 필요한 화면을 밀어냈는지 확인한다. 위 실험은 사용자가 스크롤한 시간이나 선행 그리기의 효과를 측정하지 않았다.
두 경로의 재현 코드는 부록 B에 있다.

## 4. Windows Write에서 가져올 설계 원칙

원전 경로는 Windows 3.1 소스 트리의 `win31/win31/apps/write/` 기준이다.
여기서 `pn`은 128바이트 단위의 **파일 블록 번호**다. 인쇄용 쪽 번호와 구분한다.

| 원전과 함수 | 확인한 동작 | rhwp에서 검토할 점 |
|---|---|---|
| `FILE.C:5–9, 653–680` · `OsfnEnsureValid` | 상위 계층은 논리 파일 번호 `fn`을 사용한다. 실제 핸들이 닫히면 파일 계층이 다시 연다. | 문서의 원본 데이터와 개별 리더의 탐색 위치·수명을 분리한다. |
| `MACHDEFS.H:26–30`, `HEAPDATA.H:64–65`, `INITMMW.C:913–958` | PC용 파일 버퍼는 30칸 또는 60칸이다. 데이터만 3,840 B 또는 7,680 B이며 큰 버퍼 할당 실패 시 작은 버퍼로 재시도한다. | 캐시 예산을 항목 수와 바이트로 함께 관리한다. rhwp의 [페이지 캐시](../../src/document_core/page_cache.rs#L122)에도 이 기능이 있다. |
| `FILEDEFS.H:38–47`, `FILERES.C:88–110, 144–182` · `PchFromFc`, `IbpEnsureValid` | `(fn, pn)`을 해시로 찾고 사용 시각을 갱신한다. 호출자에게 버퍼 내부 주소와 유효 길이를 돌려준다. | 적중 후 복사량을 계측하고, 공유 데이터가 유효한 동안만 참조한다. |
| `FILE.C:178–206, 245–318` · `IbpLru`, `IbpMakeValid` | 16비트 카운터 순환을 고려해 가장 오래된 슬롯을 고른다. 그 슬롯부터 본문은 최대 4블록, 서식 정보는 1블록을 읽는다. | 요청에 꼭 필요한 데이터와 추측해서 읽는 데이터의 교체 우선순위를 구분한다. |
| `FILE.C:725–831` · `FFlushFn` | 수정된 블록부터 연속된 블록을 모아 쓴 뒤 성공한 경우에만 수정 표시를 해제한다. | 편집 원본과 재생성 가능한 화면 캐시의 수명을 분리한다. 캐시 축출과 저장 완료를 독립적으로 처리한다. |

### 원전 실험 — 78번 블록이 다시 읽힌 이유

`FILESPEC.WRI`의 길이는 17,792바이트다. `FOOTNOTES & SECTIONS` 제목은 파일 오프셋
10,012에서 시작한다. 128로 나눈 몫은 78, 나머지는 28이므로 해당 블록에서 바로 읽을 수 있는 길이는
100바이트다. 오프셋 `10,012 → 10,112 → 10,012`를 순서대로 요청했다.

| 버퍼 30칸의 시작 상태 | 78번 요청 | 79번 요청 | 78번 재요청 | 추가 읽기 합계 |
|---|---|---|---|---:|
| 빈 버퍼 | 76~79번, 512 B | 적중 | 적중 | 1회, 512 B |
| 0~29번 적재 직후 | 78번, 128 B | 79~80번, 256 B | 76~78번, 384 B | 3회, 768 B |

두 번째 조건에서는 `TRANSFER.C:72–184`의 `ReadFilePages`가 첫 블록을 가장 최근에 쓴 것으로
표시한다. 첫 교체는 끝 슬롯 29에서 시작해 한 칸만 채운다. 다음 교체는 슬롯 28에서 시작해
두 칸을 채우면서 슬롯 29의 **방금 읽은 78번을 80번으로 덮는다.** 이 때문에 세 번째 요청이 빗나간다.

원본 C의 캐시 조회·교체·초기 적재 함수를 WSL에서 GCC로 분리 실행했다. 블록 번호와 사용 시각은
16비트로 두고 DOS 읽기 호출은 실제 WRI 바이트를 복사하는 함수로 대체했다. 표는 초기 적재
3,840바이트를 제외한 추가 읽기 요청이다. 실제 DOS 디스크 지연이나 모든 접근 순서의 성능을 뜻하지 않는다.

## 5. 후속 실험 두 가지

### A. HWP·HWPX 원본 버퍼 공유

- HWP의 일반 CFB 경로에서 [본문용 리더](../../src/parser/mod.rs#L418)와
  [BinData 리졸버용 리더](../../src/parser/mod.rs#L2383)가 각각
  [`CfbReader::open`](../../src/parser/cfb_reader.rs#L50)을 호출한다. 이 함수는 `data.to_vec()`으로 입력을 복사한다.
- HWPX도 [본문용 리더](../../src/parser/hwpx/mod.rs#L603)와
  [BinData 리졸버용 리더](../../src/parser/hwpx/mod.rs#L975)가
  [`HwpxReader::open_with_reservation`](../../src/parser/hwpx/reader.rs#L152)을 사용한다.
  ZIP 입력을 복사할 때 메모리 예약을 확인하는 경로가 있다.

입력 한 벌을 공유하고 독립적인 `Cursor`를 두는 방안과, 수명이 짧은 파서만 입력을 빌리는 방안을 비교한다.
`&[u8]`에서 `Arc<[u8]>`로 최초 변환할 때의 복사도 집계한다. 현재의 압축 해제 상한, XML 읽기 예산,
예약·취소 검사와 지연 읽기 동작을 보존한다. 파싱이 끝난 뒤에도 마지막 그림을 읽고 저장할 수 있어야 한다.

### B. 앞뒤 쪽을 오갈 때 필요한 결과만 다시 그리기

[일반 편집기](../../rhwp-studio/src/view/canvas-view.ts#L837)는 페이지 화면 캐시를 사용한다.
[부분 조판 설정](../../rhwp-studio/src/core/user-settings.ts#L200)의 기본값은 `false`다.
부분 조판에서는 [명시적 이동 요청](../../rhwp-studio/src/core/viewport-document-client.ts#L91)이
[워커의 `publish`](../../rhwp-studio/src/core/viewport-document.worker.ts#L150)에 현재 쪽과 다음 쪽을 요청한다.
[`canReuse`와 `frame`](../../rhwp-studio/src/core/viewport-document-owner.ts#L104)은 전달된 쪽 목록 전체와
문서·조판 버전이 일치하는지 확인한다.

기존 WASM 0.9.3과 Studio의 `ViewportDocumentOwner`로 편람 앞 4쪽을 준비한 뒤
`frame(index, true, undefined)`를 쪽 번호 1, 2, 1 순으로 호출했다. SVG 그리기 콜백이
`[1, 2] → [2, 3] → [1, 2]`로 총 6회 실행됐고, 중복 쪽의 SVG 문자열은 같았다.
이 수치는 SVG 콜백에 한정한다. Canvas2D 워커의 비트맵 전송 횟수와 Native 재생 횟수는 따로 센다.

첫 실험에서는 동일한 문서·편집 버전·조판 버전·배율·렌더러·글꼴 조건에서 이미 표시 가능한 쪽을
개별적으로 재사용한다. 이동 방향이 바뀌면 불필요한 선행 작업을 취소한다. 변경된 문서의 이전 화면,
총 쪽 수 확정 전 필드, 확대 전 이미지가 잘못 재사용되지 않는지 확인한다. 아직 조판하지 않은 먼 쪽에
도달하는 비용과 이미 조판된 쪽을 다시 그리는 비용을 따로 잰다.

## 6. 검증 및 인계 체크리스트

| 대상 | 시나리오 | 기록할 값 |
|---|---|---|
| [반복 그림 HWPX](../../samples/test-image.hwpx) | 첫 표시, 렌더 트리 재생성, 그림 교체·실행 취소, 닫기 | 원본 읽기 수, 캐시 적중 수, 노드별 복사 바이트, 동시에 살아 있는 고유 버퍼 수 |
| [383쪽 편람](../../samples/2025%20행정업무운영%20편람%28최종%29.hwp) | 첫 쪽 표시, `1 → 2 → 1`, `1 → 383 → 1`, 이동 도중 목적지 변경 | 원본 파싱·글꼴 준비·조판·첫 표시 시간, 이동 요청부터 화면 표시까지의 시간, 재조판·그리기 횟수 |
| [중첩 표 HWP](../../samples/issue1949_giant_cell_nested_tables_perf.hwp)와 [HWPX](../../samples/issue1949_giant_cell_nested_tables_perf.hwpx) | 첫 쪽, 표가 이어지는 중간 쪽, 마지막 쪽, 저장 후 재열기 | 쪽 수, 표 분할 위치, 글줄과 그림 위치, 저장한 원본 데이터의 보존 여부 |

- [ ] 기준과 후보의 커밋, 빌드 옵션, 실제 사용한 WASM 또는 Native 바이너리, 글꼴·배율·DPR을 기록한다.
      같은 조건으로 예비 실행을 분리하고 반복별 원자료와 중앙값을 남긴다. 첫 방문과 재방문은 별도로 보고한다.
- [ ] 공통 코드 변경은 같은 문서로 두 경로에서 검증한다. 원본 읽기, 쪽 트리 생성, 레이어 트리 생성, 화면 재생을 나눠
      각 단계의 호출 수·복사량·최대 보유량을 기록한다. 그림의 위치·자르기·효과는 각 경로의 변경 전 출력과 비교한다.
- [ ] Canvas는 Studio 화면 복원과 WASM 직접 그리기를 구분한다. Native는 전체 쪽과 타일 실험을 독립 세션으로 돌린다.
      양쪽 모두 글꼴 변경·확대·편집 직후 이전 화면이 남지 않는지 확인한다.
- [ ] Native 최대 RSS, WASM 선형 메모리 크기, 실제 보유 중인 그림 바이트를 구분한다.
      캐시가 가득 찬 경우와 단일 그림이 캐시 상한을 넘는 경우도 관찰한다.
- [ ] [기존 조판 검증](../report/task_m100_10041_report.md)과
      [네이티브 쪽별 비교](../report/task_m100_10346_report.md)를 참고해 전후 쪽 수와 쪽별 출력 차이를 확인한다.
      차이가 난 쪽은 기준 이미지와 겹쳐 보고 원인을 기록한다. 읽기 제한과 저장·재열기 검증도 통과해야 한다.
- [ ] 제안별로 실제 개선량, 회귀, 적용 범위와 채택·보류 사유를 남긴다. 실제 문서에서 메모리와 응답성이
      어떻게 달라졌는지로 판단한다. 분리 실험의 감소율을 제품 성능 목표로 쓰지 않는다.

## 부록 A. 반복 그림 캐시 실험 재현

저장소 루트에서 Python 3과 저장소의 Rust 도구 체인으로 실행한다. 표준 라이브러리만 사용한다.
검증한 `samples/test-image.hwpx`의 SHA-256은
`4405f89db156da688d1a10ae0c0829f0159ad24ad4ad5e083902577a8304338a`다.
캐시 구현이 변경되면 추출 범위와 반환 타입을 먼저 확인한다. 임시 실행 파일은 `output/` 아래에만 만든다.

```bash
python3 -B - <<'PY'
from pathlib import Path
from subprocess import run
from shutil import which
from tempfile import TemporaryDirectory
from xml.etree import ElementTree as ET
from zipfile import ZipFile

with ZipFile('samples/test-image.hwpx') as z:
    data = z.read('BinData/image1.bmp')
    section = ET.fromstring(z.read('Contents/section0.xml'))
    n = sum(e.get('binaryItemIDRef') == 'image1' for e in section.iter())
assert (n, len(data)) == (5, 128526)

src = Path('src/model/bin_data.rs').read_text(encoding='utf-8')
start = src.index('#[derive(Default)]\npub(crate) struct BinDataReadCache')
end = src.index('\n}', src.index('impl BinDataReadCache {', start)) + 2
imports = 'use std::{cell::Cell, collections::{HashSet, VecDeque}, io::Read, sync::{Arc, Mutex}};\n'
probe = r'''
fn main() {
    let mut data = Vec::new();
    std::io::stdin().read_to_end(&mut data).unwrap();
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    for shared in [false, true] {
        let cache = BinDataReadCache::default();
        let calls = Cell::new(0usize);
        let read = || { calls.set(calls.get() + 1); Some(data.clone()) };
        let mut pointers = HashSet::new();
        let (mut owned, mut refs) = (Vec::new(), Vec::new());
        for _ in 0..n {
            if shared {
                let b = cache.load_limited_shared("image1", data.len(), read).unwrap();
                assert_eq!(b.as_ref(), data.as_slice());
                pointers.insert(b.as_ptr());
                refs.push(b);
            } else {
                let b = cache.load_limited("image1", data.len(), read).unwrap();
                assert_eq!(b, data);
                pointers.insert(b.as_ptr());
                owned.push(b);
            }
        }
        let callers = pointers.len() * data.len();
        let cached = cache.lookup("image1", data.len(), None).unwrap();
        let same = !pointers.insert(cached.as_ptr());
        assert_eq!((calls.get(), same), (1, shared));
        let total = pointers.len() * data.len();
        println!("shared={shared} reads={} callers={callers} total={total}", calls.get());
        assert!(cache.load_limited_shared("image1", data.len() - 1, read).is_none());
        assert_eq!(calls.get(), 2);
        std::hint::black_box((owned, refs, cached));
    }
}
'''
Path('output').mkdir(exist_ok=True)
with TemporaryDirectory(prefix='write-cache-', dir='output') as work:
    exe = Path(work) / 'probe'
    rustc = which('rustc') or Path.home() / '.cargo/bin/rustc'
    run([rustc, '--edition=2021', '-', '-o', exe],
        input=(imports + src[start:end] + probe).encode(), check=True)
    run([exe, str(n)], input=data, check=True)
PY
```

예상 출력은 아래와 같다. 마지막의 작은 상한 검사는 이 출력 후에 별도로 실행된다.

```text
shared=false reads=1 callers=642630 total=771156
shared=true reads=1 callers=128526 total=128526
```

## 부록 B. 화면 실험 재현

아래 코드는 같은 문서 안에서 첫 방문과 재방문의 픽셀이 달라지면 중단한다. 기준과 후보를 비교할 때는
각 빌드의 쪽별 해시와 다른 쪽의 이미지도 별도로 남긴다. 두 로컬 바이너리의 빌드 커밋은 확인하지 못했다.
현재 작업 트리에서 새로 빌드할 때는 바이너리의 SHA-256과 실제 출력 크기를 함께 기록한다.

### Canvas2D

브라우저의 독립된 로컬 테스트 페이지에서 `pkg/rhwp.js`의 기본 초기화 함수를 실행한다.
모듈의 `HwpDocument`와 시험 파일의 `Uint8Array`를 `await checkCanvas(HwpDocument, bytes)`로 넘긴다.
관측값은 `calls = 10`, `sources = [[212, 202]]`였다. 두 프레임 대기는 이 BMP 시험에만 사용했다.
다른 그림과 글꼴은 해당 로딩 완료 신호를 확인한다.

```javascript
async function checkCanvas(HwpDocument, bytes) {
  const doc = new HwpDocument(bytes)
  const proto = CanvasRenderingContext2D.prototype
  const original = proto.drawImage
  const sources = new Set(), hashes = new Map()
  let output, calls = 0
  proto.drawImage = function (source, ...args) {
    if (this.canvas === output) {
      calls++
      sources.add(source)
    }
    return original.call(this, source, ...args)
  }
  try {
    for (const page of [0, 1, 2, 3, 4, 0, 1, 2, 3, 4]) {
      output = document.createElement('canvas')
      doc.renderPageToCanvas(page, output, 1)
      await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))
      const rgba = output.getContext('2d').getImageData(0, 0, output.width, output.height)
      const digest = await crypto.subtle.digest('SHA-256', rgba.data)
      const hash = new Uint8Array(digest).join(',')
      if (hashes.has(page) && hashes.get(page) !== hash) throw Error('page ' + (page + 1))
      hashes.set(page, hash)
    }
    return { calls, sources: [...sources].map(s => [s.width, s.height]) }
  } finally {
    proto.drawImage = original
    doc.free()
  }
}
```

### Native Skia

WSL 저장소 루트에서 실행한다. [기존 측정 도구](../../bindings/Native/examples/native_long_document_probe.py#L60)의
`NativeWorker`를 사용하며, `lib`에는 시험할 빌드의 경로를 지정한다. 출력 순서는 예산(MiB), 역순 여부,
API, 두 번째 순회의 `[hits, replays, tileHits, tileReplays, tileTreeReplays]` 증가량이다.

```bash
PYTHONPATH=bindings/Native/examples python3 -B - <<'PY'
from pathlib import Path
from hashlib import sha256
from native_worker import NativeWorker

lib = Path('target/pr-review/release-test/librhwp_native_ffi.so').resolve()
data = Path('samples/test-image.hwpx').read_bytes()
for mib, reverse in [(8, False), (8, True), (16, False), (16, True), (24, False)]:
    for op in ['renderRegion', 'renderTiledRegion']:
        with NativeWorker(lib) as worker:
            def wait(task):
                result = worker.wait(task, timeout=120)
                assert result['ok'], result
                return result
            info = wait(worker.open_bytes(data))['info']
            target = {k: info[k] for k in ('documentId', 'revision')}
            def call(name, **args):
                return wait(worker.submit(dict(op=name, target=target, **args)))
            call('setRasterCacheLimit', maxBytes=mib * 1024 * 1024)
            hashes, stats = {}, []
            for order in [range(5), range(4, -1, -1) if reverse else range(5)]:
                for page in order:
                    size = call('pageSize', page=page)['size']
                    region = dict(x=0, y=0, width=size['width'], height=size['height'])
                    frame = call(op, page=page, scale=1, region=region,
                                 fontGeneration=info['fontGeneration'])
                    digest = sha256(worker.copy_buffer(frame)).digest()
                    assert hashes.setdefault(page, digest) == digest
                stats.append(call('rasterCacheStats')['stats'])
            keys = ['hits', 'replays', 'tileHits', 'tileReplays', 'tileTreeReplays']
            print(mib, reverse, op, [stats[1][k] - stats[0][k] for k in keys])
PY
```
