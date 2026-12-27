# Flutter Native 참조 호스트

**처음 사용한다면 [Flutter 바인딩으로 첫 표 만들기](GETTING_STARTED.md)부터 시작하세요.**
창을 띄우지 않고 2×2 표의 대각선 두 셀을 칠한 뒤 HWP·HWPX로 저장하고 다시 열어 봅니다.
완성한 파일은 같은 바인딩을 사용하는 데스크톱 편집기에서 확인할 수 있습니다.

Flutter UI에서 기존 rhwp Native worker C ABI를 호출하는 범위가 제한된 참조 편집기다.
HWP/HWPX 열기·편집·저장, IME·선택·caret·undo/redo, 다중 페이지 탐색과 CPU 표시를 연결한다.
Android 터치 뷰는 사용 가능한 Skia GPU 렌더러를 자동 선택하고, 네이티브 Bitmap·이미지 출력으로 대체할 수 있다. 데스크톱은 선택적으로 Native GPU viewport를 사용한다. 브라우저·WASM·platform channel의 대형 픽셀 JSON을
사용하지 않는다. 각 경로의 상한과 실행 절차는 아래 입력·다중 페이지·GPU 및 실행 번들 문서를 따른다.
제품용 전체 UI와 실물 OS IME·접근성·GPU/hardware qualification은 별도 범위다.

## 스레드와 메모리 계약

- Dart isolate는 OS thread를 고정하지 않는다. 기존 Native C ABI의 worker/buffer registry는 thread-local이므로
  `src/owner_dispatcher.c`의 전용 native thread가 `host_request`, capabilities, buffer copy/release와 string free를
  모두 소유한다. UI isolate는 dispatcher의 비차단 submit/poll만 호출한다. 실제 문서 파싱·조판·Skia는 기존 Rust
  `NativeRuntime` worker에서 실행한다. `Isolate.run`만으로 native 소유권이 해결된다고 가정하지 않는다.
- 현재 dispatcher ABI는 2이며 Dart 바인딩은 ABI 1도 지원한다. `rhwp_flutter_owner_set_wake`를 제공하면
  owner가 응답을 큐에 넣거나 종료할 때 Dart isolate에 알린다. 이전 dispatcher는 타이머로 응답을 확인한다.
  문서 worker는 처리 중인 명령이 있을 때만 완료 여부를 확인한다. 프로세스마다 하나의 Native library 경로를 사용하며, 해당 library는 Rust TLS와 작업 코드의
  수명을 위해 프로세스 종료까지 pin한다. dispatcher owner와 worker·버퍼·reply는 명시적으로 종료·해제한다.
  `close()`는 즉시 종료 완료를 주장하지 않고, 접수한 RPC와 실행 중 Native 작업·worker release가 끝날 때 완료된다.
- dispatcher는 완료됐지만 읽지 않은 응답을 포함해 최대 64 RPC, 입력·소유 출력·출력 예약 합계 최대 64 MiB다.
  참조 문서와 단일 RGBA frame은 각각 16 MiB, Dart FIFO는 최대 64개·열기 입력 32 MiB다. Native worker는
  outstanding 4개·pending buffer reservation 32 MiB다. 이 수치는 Core 모델·글꼴·Skia 임시 메모리나 전체 RSS 상한이 아니다.
- 일반 Native 작업은 FIFO로 실행한다. 새 viewport는 실행 중 render에 취소를 요청하지만, 실제 completion 이전에
  다음 작업을 실행하지 않는다. 취소/skipped와 실패를 구분한다. 문서 epoch·ID·revision·font generation·view generation이
  맞지 않는 frame은 native buffer를 복사하지 않고 해제한다.
- 기존 CPU 이미지 경로에서는 Native RGBA를 owner thread에서 shim 소유 메모리로 복사한 뒤 native buffer를 해제한다. Dart는 독립적인 `Uint8List`로
  복사하고 shim reply를 해제한다. native/FFI 메모리를 가리키는 `asTypedList` view가 이 경계 밖으로 나가지 않는다.
  이 경로에는 픽셀 복사와 Flutter 이미지 생성 비용이 있다.
- Android Surface 경로에서는 선택적 ABI2 연산 7이 owner thread에서 RGBA를 Native Bitmap으로 복사하고 원본 buffer를
  해제한다. Dart에는 타일 ID와 배치 정보만 전달한다. 전달받지 않은 타일은 reply 해제 시 정리하며, 전달된 타일은
  화면 게시 중인 참조와 캐시 참조가 모두 끝난 뒤 해제한다. 구형 dispatcher의 기존 이미지 경로도 지원한다.
- `CpuFramePresenter`는 decode 중 한 frame과 최신 대기 frame 하나만 보유한다. Flutter의 비동기 `ImmutableBuffer`/
  `ImageDescriptor`/codec 작업 중 Dart 픽셀을 유지하고 codec·descriptor·buffer를 finally에서 해제한다.
  stale/dispose 뒤 완료된 image는 표시하지 않고 해제하며, 표시됐던 image는 해당 RawImage를 제거한 frame 뒤 해제한다.

## 실행

Flutter 3.47 이상·Dart 3.13 이상과 C11 compiler가 필요하다. Native shared library는 기존 Native 빌드에서 준비한다.
이 패키지는 rhwp 자체를 자동 빌드하거나 다운로드하지 않는다.

기존 참조앱의 OS runner 빌드와 이동 가능한 실행 패키지는
[실행 번들 가이드](RUNTIME_BUNDLE.md#기존-참조앱-빌드와-실행)의 `reference_app.py build/run`을
사용한다. 생성된 앱은 이동 후에도 실행 파일을 기준으로 자신의 Native·owner 번들을 찾는다.

```bash
python3 tool/build_dispatcher.py --output /absolute/path/librhwp_flutter_owner.so
flutter pub get
dart run tool/native_ffi_smoke.dart /absolute/path/librhwp_flutter_owner.so /absolute/path/librhwp_native_ffi.so sample.hwpx
flutter analyze
flutter test --concurrency=1
```

Linux의 dispatcher 파일은 `.so`, macOS는 `.dylib`, Windows는 `.dll`이다. Windows 빌드는 C11을 지원하는
Visual Studio 개발 셸에서 실행한다. 실제 검증한 OS·SDK와 source SHA는 PR 검증 기록을 따른다.

`example/lib/main.dart`는 HWP/HWPX 파일 열기·편집·저장과 bounded 다중 페이지 viewport를 연결한다.
기본 CPU 경로와 선택적 GPU 경로의 실행·fallback 절차는 [실행 번들 가이드](RUNTIME_BUNDLE.md)를 따른다.
페이지 metadata는 최대 256개, 한 번에 보이는 영역은 최대 4쪽이며 큰 요청은 명시적으로 거절한다.
서식 도구 등 제품용 전체 데스크톱 UI는 별도 범위다.
아래 명령은 개발용 runner를 직접 만들어 디버깅하는 경우에만 별도 작업 사본에서 사용한다.
기본 실행 경로인 [참조 앱 빌드](RUNTIME_BUNDLE.md#기존-참조앱-빌드와-실행)는 원본 디렉터리에 runner를 생성하지 않는다.

```bash
cd example
flutter create --platforms=linux .
flutter pub get
flutter run -d linux \
  --dart-define=RHWP_OWNER_LIBRARY=/absolute/path/librhwp_flutter_owner.so \
  --dart-define=RHWP_NATIVE_LIBRARY=/absolute/path/librhwp_native_ffi.so
```

## 검증과 후속 GPU 연결

`test/native_owner_contract.py`는 `test/support/mock_native.c`로 owner thread·실패 시 버퍼 해제·큐/바이트 상한·
close 지연 완료를 검사한다. `tool/native_ffi_smoke.dart`는 실제 Native library를 열어 문서를 다시 열고,
정보·CPU render·buffer release·close 이후 Dart 픽셀 소유권을 확인한다. Dart/Flutter 테스트는 FIFO·stale 결과·
dispose와 decode 수명을 검사한다. 실제 OS 배포·서명·IME·screen reader·GPU 성능 검증과 구분한다.

Linux에서 SDK 없이 dispatcher 계약을 검사할 수 있다.

```bash
cc -std=c11 -O2 -fPIC -Wall -Wextra -Werror -shared test/support/mock_native.c -o /tmp/librhwp_mock_native.so
python3 test/native_owner_contract.py --dispatcher /absolute/path/librhwp_flutter_owner.so --mock /tmp/librhwp_mock_native.so
```

P89 presentation/snapshot/frame ABI는 별도의 capability다. 그 ABI가 cross-thread frame을 제공해도 legacy
workerCreate/submit/open/poll/string/buffer 소유권은 바뀌지 않는다. 이 dispatcher는 별도의 cross-thread actor ABI가
명시적으로 공개되기 전까지 필요하다. 향후 GPU plugin은 capability를 확인한 뒤 presentation snapshot/frame만
raster thread로 전달해야 하며, Flutter 내부 `SkCanvas*`나 렌더러 구현·버전·GPU context를 공유한다고 가정하지 않는다.

관련 API: [Flutter native FFI](https://docs.flutter.dev/interop/bind-native-code),
[Flutter raw image decode](https://api.flutter.dev/flutter/dart-ui/decodeImageFromPixels.html).

## 입력·선택·IME 참조 연결 (P102)

`NativeEditorView`는 `NativeDocumentView` 또는 외부 GPU viewport 위에 Native caret/selection
geometry를 표시한다. `NativeEditorController`가 편집을 직렬화하고, NativeDocument의 각 편집은
최신 info를 받기까지 FIFO slot을 유지한다. 이후 입력은 실제 완료 revision을 사용하며,
이미 받은 입력이 다른 문서나 새 editor owner로 옮겨 가지 않는다.

Flutter DeltaTextInputClient의 UTF-16 문맥은 Native `imeEditContext`/`applyImeEdit`와 연결한다.
전체 bounded context와 revision/font/selection/composition을 검증하며 surrogate 중간,
16 KiB·4096 scalar 초과, 오래된 oldText, 근거 없는 조합 범위 이동은 거절하고 Native 상태로
다시 동기화한다. 한글 preview 갱신은 같은 composition을 유지하고, 확정+새 조합은 취소 baseline을
분리한다. 입력기가 기존 조합 범위를 유지한 채 선택을 범위 밖으로 옮기면, 글자와 선택을 함께
반영하면서 조합을 확정한다. 일반 focus loss와 저장 전 입력 정리도 현재 Native 조합을 확정하고 완료를 기다린다.
참조앱은 저장 전에 focus 변경을 적용해 플랫폼 입력 연결부터 닫고, 이미 수락한 입력의 확정을 기다린다.
닫힌 입력 연결에서 늦게 전달된 editing value·delta·action은 새 편집으로 수락하지 않는다.

`imeParagraphBreaks`를 지원하는 엔진에서는 탭과 줄바꿈(LF, CRLF, CR, U+2028, U+2029)을 입력할 수 있다.
줄바꿈 직후 플랫폼 입력이 연달아 오면, 직전에 적용한 입력과 새 Native 문단 문맥이 일치하는 범위에서 UTF-16 위치를 환산한다.
여러 줄 입력의 줄바꿈 action은 이미 전달된 줄바꿈을 중복 삽입하지 않는다. 새 입력에 섞인 다른 C0·C1 제어 문자는 건너뛰고 나머지 글자와 선택 위치를 유지한다.
Escape는 현재 조합을 취소한다. 조합 중 Undo도 조합만 취소한다.

같은 완료 info의 직전 IME 문맥을 재사용하고, delta마다 변경 후 문맥을 한 번 읽는다.
Native는 각 편집 직전에 revision, 글꼴 세대, 선택과 조합을 포함한 전체 문맥을 다시 확인한다.
선택 범위가 비어 있으면 caret 좌표만 조회한다. 입력과 그에 딸린 info는 요청을 제출한 직후
완료를 확인한다. 본문 접근성 스냅샷은 caret이 갱신된 뒤 입력이 잠시 멈추면 한 번 갱신한다.

키 이동·grapheme 삭제·문단 분리·undo/redo·plain-text clipboard는 Native 명령을 사용한다.
표·그림·머리말·스타일처럼 화면이 따로 없는 편집은 `NativeDocument.request('executeCommand', …)`로 보내고,
창에 채울 값은 `documentQuery`와 `textShape`로 읽는다. 명령과 조회의 목록은
[바인딩 안내](../README.md)에 있다. 표와 그림이 든 글은 `copyFragment`와 `pasteFragment`로 옮기고, 다른 앱에서
복사한 HTML은 `pasteHtmlObjects`로 넣는다. 시스템 클립보드에서 HTML을 읽는 일은 앱이 맡는다.
AltGr를 Ctrl 단축키로 취급하지 않는다. 드래그 hit-test는 하나만 진행하고 다음 위치를 합친다.
본문 편집 위치가 없는 개체·글상자를 누르면 원래 선택과 IME를 유지한다. 좌표는 그림 속성처럼
개체를 처리하는 앱 기능에 전달한다. 텍스트를 누르거나 유효한 범위를 드래그하면 Native 선택을 갱신한다.
IME candidate rect와 선택 overlay는 Native geometry에 동일한 page/viewport transform을 적용한다.
DPR은 raster/texture 해상도에만 적용하고 pointer/candidate rect의 logical 단위를 두 번 확대하지 않는다.

터치 뷰에서 길게 누르거나 두 번 눌러 단어를 선택한 뒤 양쪽 손잡이로 범위를 조절할 수 있다.
끝점은 Native 캐럿 위치를 사용하므로 확대하거나 같은 표 셀의 다른 문단으로 이동해도
현재 선택과 일치한다. 드래그 중에는 반대쪽 끝을 고정하고, 손을 떼기 직전의 마지막 위치까지
Native에 전달한다. 모바일 연속 페이지에서는 화면 위·아래 가장자리에서 손잡이를 계속
잡고 있으면 문서가 따라 스크롤된다. 다음 페이지가 화면에 들어오면 같은 포인터 위치를 다시
검사하고, 쪽 사이 여백이나 지원하지 않는 개체 위에서는 현재 범위를 유지한다.

길게 눌러 선택한 단어와 드래그한 범위는 플랫폼 접근성 텍스트 필드에도 표시한다. 스크린리더의
글자·단어 단위 이동과 선택 확장, 범위 지정, 복사·잘라내기·붙여넣기는 같은 Native 선택을 사용한다.
스크린리더에서 길게 누르면 캐럿의 단어를 선택하고, ‘문장 선택’ 동작은 같은 위치의 문장 전체를 선택한다.
글자 단위 이동은 결합된 이모지 하나를 한 번에 건너뛴다. 플랫폼의 UTF-16 범위를 Native의 문단별
Unicode scalar 위치로 변환하며 역방향 선택도 유지한다.

`NativePagedDocumentView`는 `editable` 값과 관계없이 화면에 보이는 쪽의 문단과 표 셀을 Semantics 트리에
제공한다. `NativePageSemantics`가 `accessibilityPageTextRanges`를 지원하는 Native에서 쪽별로 128개 노드,
64 KiB씩 최대 16번 이어 읽는다. 한도에 걸려 남은 글이 있거나 한 노드가 잘리면 일부만 제공됐음을 알린다. 보조 기술이 켜진 동안에만 조회하고 편집이 잠시 멈추면 갱신한다. 세로 스크롤
동작으로 다음 화면에 갈 수 있다. `accessibilitySemantics`를 지원하는 Native에서는 제목·번호, 머리말·각주·글상자·캡션·그림도
읽는 순서에 넣고, 글줄 안의 수식과 각주 번호는 문장 속 제자리에서 읽는다. 편집 뷰에서 문단을 활성화하면 그 위치에 caret을 두고 입력을 연다.
`formControls`를 지원하는 Native에서는 양식의 선택 상자·라디오·목록·입력란도 이름·상태와 함께 읽고, 편집 뷰에서는
스크린리더의 동작으로 값을 바꾼다.
실기기의 TalkBack·VoiceOver 발화는 별도로 확인해야 한다.

본문이나 같은 표 셀의 여러 문단에 걸친 선택은 Native 접근성 조회(최대 64개 노드, 32 KiB)에서
현재 범위의 양 끝을 확인한 뒤 표시한다. 범위가 이 한도를 넘거나 객체를 가로지르면 이전 문단의
텍스트를 지우고 Native에서 가능한 복사 등만 제공한다. 기본 본문 조회는 표 4단계까지 읽고, 선택
조회는 현재 셀 깊이를 사용한다. 생략한 머리말·각주·도형은 Native가 보고한 범위를 따른다.

`NativeEditorView`는 [다중 페이지 viewport](#다중-페이지-참조-viewport-p105p111)의 배치와 연결해
페이지 탐색·scroll 및 선택/caret follow를 제공한다. 최대 256쪽 metadata·4쪽 visible 영역의
bounded 참조 연결이며, 서식 도구 등 전체 제품 UI와 OS별 실물 IME/AT qualification은 별도 범위다.

## 스냅샷 전송과 종료 경계

owner dispatcher ABI2는 immutable snapshot을 포함한 reply에 별도 소유권을 둔다. Dart에 정상
전달할 때만 `rhwp_flutter_reply_claim_snapshot`을 호출하고, 디코딩 실패·종료·미수령 reply는
`reply_free`가 thread-safe presentation API로 해제한다. 기존 ABI1 shim은 CPU 경로로 사용하며
snapshot capture는 `ownerPresentationCleanup` capability가 있어야 활성화한다.

`capturePresentation`은 owner thread에서 source stamp를 설정한 뒤 worker snapshot을 내보낸다.
반환 handle은 호출자가 해제하거나 platform adapter에 한 번만 넘긴다. dispose 이후 이미 시작한
poll이 결과를 받는 경우에도 release callback을 실행하므로 이 callback은 source/widget 종료 후에도
유효해야 한다. `NativeOwnerTransport.nativeLibraryPath`와 metadata adapter의 정규화한 module
경로가 일치해야 같은 registry를 사용한다.

`rasterInvalidations`는 문서 열기/교체와 텍스트·history·composition 작업의 FIFO 수락 후 즉시
발생한다. GPU 뷰는 이전 Texture를 숨기고 그 편집 뒤에 새 capture를 넣는다. CPU fallback의
`viewGeneration`과 GPU의 `presentationGeneration`을 분리하며, 다른 viewport가 presentation을
획득하면 이전 뷰는 재획득 경쟁 없이 중단한다. snapshotInfo.current만으로 view/device 유효성을
추정하지 않고 전체 stamp를 확인해야 한다.

## Texture 종료와 등록 해제

`NativeTextureController.close()`는 같은 Future를 반환한다. 종료를 시작하면 `closing` 상태로
전환하고 이전 문서 픽셀을 불투명 cover로 가린다. **`NativeTextureView`를 mount한 상태로
close를 기다린 뒤 제거한다.** cover 아래 Texture는 계속 paint된다. Linux의 자기 Texture
populate callback이 native GL 정리를 수행하고, 그 뒤 GTK에서 등록을 해제하기 때문이다.
`Offstage`, `Opacity(0)`, widget 제거를 먼저 적용하면 이 정상 정리 경로를 사용할 수 없다.

Linux는 `cleanupComplete:true`와 `registered:false`를 모두 확인한 뒤 `closed`가 된다.
macOS는 `ownerFinished`와 `textureUnregisteredNotification`, Windows는 `ownerFinished`와
`unregistered`를 확인한다. 명시적인 `registered:false`도 등록 해제 증거로 소비한다.
이 완료는 producer/등록 수명의 종료다. macOS/Windows의 immutable·quarantined GPU 프레임은
계속 보유될 수 있으며, consumer GPU 완료나 프레임 credit 환급을 뜻하지 않는다.

close/status 확인은 기존 controller별 3개·isolate 전체 8개 RPC 한도와 `operationTimeout`의
단일 deadline을 지킨다. 시간 초과나 먼저 unmount한 경우에는 `retirePending` 상태,
`retirementPending`, `retirementDiagnostic`으로 미확정 정리를 알린다. close Future는 bounded
대기를 마치지만 정리 완료를 보증하지 않는다. 자동 무한 status polling이나 수동 native retire는
수행하지 않으며 native의 bounded retire/quarantine 정책을 유지한다. 늦은 원래 RPC는 실제 응답까지
credit을 보유한다. 늦게 도착한 create ID는 기존 소유권 observer에서 bounded close를 진행할 수 있다.
등록 해제가 확인되지 않은 Texture는 여전히 cover 아래 paint할 수 있으며, 이미 등록이 해제된 것은
제거한다. snapshot 전달·미수령 reply의 별도 해제 observer도 계속 유효하다.

## Dart 저장·복구 연결 (P103)

`NativeFileStore(document)`는 기존 worker의 prepareSave → Native buffer 복사/해제 →
파일 게시 → acknowledgeSave/cancelSave를 사용한다. Rust serializer나 worker를 새로 만들지 않는다.
`openPath`, `openRecovery`, `save`, `writeRecovery`, `sourcePath`, `isBusy`, `whenIdle`를 제공한다.

```dart
final files = NativeFileStore(document);
await files.openPath('/absolute/input.hwpx');
final saved = await files.save(
  destination: '/absolute/output.hwpx',
  approveLoss: (report) async => await confirmLoss(report),
  approveOverwrite: (observedStamp) async => await confirmOverwrite(observedStamp),
);
// saved.cancelled면 게시하지 않았다. 이후 편집이 있으면 saved.info.isDirty는 true다.
final recovery = await files.writeRecovery('/absolute/dedicated-recovery');
// 복구 파일 선택은 명시적이며 원본 경로를 자동으로 덮어쓰지 않는다.
if (recovery != null) await files.openRecovery(recovery);
```

같은 prepare의 bytes/report/token을 승인 대기 동안 유지한다. loss 승인 거절은 token을 취소하며,
승인 도중 새 편집이 생겨도 준비했던 revision만 저장하고 이후 편집의 dirty 상태를 유지한다.
Native serialization은 실행 전에 최대 문서 크기를 예약하므로 owner worker는 capability의
`maxDocumentBytes`(최대 128 MiB)를 예약 한도로 사용한다. Dart/shim의 요청·복사·문서·저장 payload
한도는 계속 16 MiB다. 128 MiB 예약이 같은 크기의 선할당이나 전송 허용을 뜻하지 않는다.

저장 파일은 같은 파일시스템의 임시 파일에 쓰고 flush한 뒤 게시한다. 새 파일은 hard link의
exclusive 이름 생성으로 완성된 bytes만 공개하며, 기존 파일은 읽을 때 함께 얻은 SHA-256·크기·
수정/변경 시각·mode stamp를 staging 전후에 검사하고 rename한다. POSIX는 별도 isolate에서
디렉터리 fsync까지 수행한 뒤 ack하며 Windows는 기존 Native 참조 호스트처럼 디렉터리 fsync를
제공하지 않는다. hard link를 지원하지 않는 파일시스템에서는 새 파일 게시를 거절한다.
기존 파일 교체의 두 stamp 검사는 임의의 외부 writer에 대한 파일시스템 compare-and-swap은 아니다.

Android의 모바일 앱 내부 **내 문서**는 디렉터리별 잠금을 잡고 저장 대상의 stamp 또는 새 이름을
확인한 뒤 rename한다. 같은 잠금을 쓰는 앱 writer가 동시에 저장하면 한 writer씩 게시한다.
모바일 자동 복구의 `privatePublication`은 독점적으로 만든 하위 디렉터리에 완성된 RHWP-R1
파일을 rename한다. `recoveryFiles`는 기존 단일 파일과 하위 디렉터리의 완성된 파일을 모두 찾는다.
[Android 앱 파일 정책](https://android.googlesource.com/platform/system/sepolicy/+/android16-release/private/app_neverallows.te)

파일 게시 뒤 Native ack·최종 검증이 실패하면 `NativePublicationError.path`의 완성된 파일을 보존한다.
재시도 전에 경로를 확인한다. cleanup은 일반 입력 FIFO가 가득 차도 한 개의 예약 slot을 쓰며,
동시 cancel 호출은 같은 Future를 공유한다. cleanup 실패나 출처를 확인할 수 없는 prepared reply는
같은 문서의 새 prepare를 차단한다. worker 종료/명시적인 문서 교체 후에만 그 상태가 해제된다.
파일 작업 중 문서를 교체하거나 닫는 호스트는 먼저 `files.whenIdle`을 기다린다.

`newDocument`, `openBytes`, `openRecoveryBytes`, `files.openPath/openRecovery`의 선택적인
`replacing`에는 사용자 확인 직후의 `NativeDocumentInfo`를 전달할 수 있다. 문서 ID·revision·font
세대가 enqueue 또는 실제 실행 전에 달라지면 교체를 거절한다. 파일 읽기 때문에 늦어진 open도
읽기 전 snapshot을 유지한다.

복구는 Python/Qt 참조 호스트와 같은 `RHWP-R1\n` + little-endian header 길이 + JSON + HWPX
envelope이며, header 64 KiB·payload 16 MiB·전용 디렉터리 32개/256 MiB와 256-entry 조회 한도를
적용한다. source path/stamp는 provenance이고 원본 저장 목적지로 채택하지 않는다. 같은 dirty
revision의 중복 artifact는 생략하며 타이머·목록 선택·정리 정책은 호출 호스트가 소유한다.

저장·복구 검사와 실제 Native opt-in을 실행한다. Python envelope 상호 운용 검사는 `python3`와
`../Native/examples/native_file_store.py`를 사용하며 별도 package 사본에서는
`--dart-define=RHWP_NATIVE_EXAMPLES=/absolute/native/examples`로 지정한다.

```bash
flutter test --no-pub test/native_file_store_test.dart test/native_file_store_integration_test.dart \
  --dart-define=RHWP_OWNER_LIBRARY=/absolute/owner.so \
  --dart-define=RHWP_NATIVE_LIBRARY=/absolute/native.so
```

## 참조 문서 수명 (P104)

`NativeDocumentLifecycle`는 기존 `NativeFileStore` 위에서 편집 입력·파일 작업이 끝난 뒤
저장/폐기/취소와 문서 교체·복구 열기·종료를 조정한다. 경로/승인 대기 중 문서 교체를 거절하고,
GPU 종료 Future가 반환되어도 `retirePending`이면 view와 owner를 유지한다.
예제의 작은 경로·결정 UI와 실제 Native 저장/복구/종료 검사는
[문서 수명 계약](DOCUMENT_LIFECYCLE.md)을 따른다. OS 창 닫기 hook과 제품 앱은 범위에 포함하지 않는다.

## 다중 페이지 참조 viewport (P105·P111)

`NativePagedDocumentView(document: document, controller: controller)`는 문서당 하나의
view generation으로 보이는 페이지 영역만 순서대로 요청한다. `NativePagedViewportController`의
`scrollTo`, `jumpToPage`, `setZoom`과 휠/수평 휠, Ctrl/Cmd+휠을 지원한다. `editable:false`는
읽기 전용이며 기본값은 기존 단일 `NativeEditorController`를 통한 입력이다. `onViewportReady`는
현재 viewport의 CPU 이미지 디코딩 또는 Android Surface 게시가 완료되면 호출한다.
GPU 소비와 실제 디스플레이 표시 완료는 플랫폼별 검증에서 별도로 확인한다.

페이지 크기는 Native가 반환한 값을 사용하고 조판하지 않는다. 기존 CPU 이미지 경로의 페이지 metadata는 최대 256개,
보이는 영역은 최대 4쪽이며, 보이는 raster 계획과 게시할 decoded batch는 각각 16 MiB로 제한한다.
디코딩 중 입력 RGBA와 codec의 임시 복사본도 존재하며 이 수치는 process RSS나 전체 GPU 메모리 한도가 아니다.
현재 batch를 제거한 paint frame에서 이미지를 해제한 뒤 다음 decode를 시작하므로 스크롤로
미해제 image batch가 쌓이지 않는다. 렌더링은 한 번에 하나이며 새 탐색은 진행 중인 tiled
렌더를 기존 Native 취소 경로로 취소하고 가장 최근 viewport만 남긴다. 제한을 넘는 요청은
본문 일부를 조용히 생략하지 않고 진단으로 거부한다.

페이지 배치·포인터 hit-test·선택/caret overlay·IME candidate는 같은 `NativePageViewport`
변환을 사용한다. DPR은 raster 해상도에만 적용한다. Native caret가 화면 밖으로 이동하면
같은 배치 결과로 스크롤하고, 새 문서 ID는 이전 문서의 탐색 위치를 초기화한다.
`onCurrentPageChanged`는 스크롤 중 보이는 첫 쪽이 바뀌면 레이아웃 직후에 0부터 시작하는 쪽 번호를 전달한다.
스크롤이 가능한 문서의 맨 아래에서는 이전 쪽이 일부 보여도 마지막 쪽을 가리킨다. `onViewportReady`는 그릴 픽셀이 준비된 시점을 전달한다.
`onUserScroll`은 손가락·관성·휠에 의한 실제 세로 이동량을 논리 픽셀로 전달한다.
터치 화면에서 키보드가 열려도 caret가 계속 보이면 현재 위치를 유지한다.
Android GPU에서 커서가 스크롤 가능한 가장자리 한 줄 이내에 있을 때 입력하면,
Native가 갱신한 커서 위치로 이동한 뒤 그 위치의 프레임을 요청한다. 그동안 기존 문서
텍스처를 유지하며 커서 응답이 늦으면 150ms 후 현재 위치의 렌더링을 재개한다.
화면 안쪽의 입력은 즉시 렌더링한다. 같은 개정에서 커서만 이동하면 ImageReader가 지원하는
기기에서 기존 프레임을 실제 이동량만큼 옮겨 표시하고, 준비된 프레임으로 교체한다.
터치로 선택한 뒤 손을 떼면 선택 위치에 잘라내기·복사·붙여넣기·전체 선택 메뉴가 표시된다.
편집 동작은 현재 Native 선택 범위에서 실행한다.
편집 가능한 단일 단계 표 셀에서 단어를 선택하면 호스트가 등록한
`onTableSelectionProperties(page, position)`으로 ‘표 속성’을 열 수 있다.
길게 누르거나 두 번 누른 점이 해당 쪽의 실제 표 경계 안에 있는지 확인하고, 선택한 셀의
Native 위치를 전달한다. 호스트가 `onPageContextMenu(page, x, y, globalPosition)`를
등록하면 마우스 오른쪽 클릭이나 그림·도형·수식을 길게 누른 위치에서 개체 메뉴를 열 수 있다. `editableObjectAt`을 제공하는 Native에서 먼저 해당 좌표의 최상위 도형·수식을 조회한다. 단순 탭과 텍스트 드래그에서는 이 조회를 하지 않는다.
`x`, `y`는 해당 쪽의 문서 좌표이고 `globalPosition`은 Flutter 팝업의 화면 기준점이다.
터치 뷰에서 마우스 기본 버튼으로 드래그하면 화면 키보드를 열거나 페이지를 이동하지 않고
텍스트를 선택한다. 마우스 휠은 문서를 스크롤한다.
`gpuController`가 없으면 Android 터치 뷰는 아래 Skia GLES 경로를, iOS 터치 뷰는 UIKit Metal 경로를 협상한다. 기기가 지원하지 않으면 기존 CPU 래스터를 사용한다. 선택적인
`gpuController: textureController`를 주면 같은 `NativeDocumentViewport`의 보이는 최대 4쪽을
동일한 document/revision/font/view/device stamp로 capture하고 한 GPU target의 placements로
게시한다. 단일 페이지 `NativeTextureView` API도 유지한다. 여러 페이지의 GPU consumer 완료나
target 재사용을 추가한 계약은 아니다. [GPU 다중 페이지 계약](GPU_MULTIPAGE_VIEWPORT.md)을 따른다.

CPU 터치 뷰의 이웃 쪽이나 세부 영역은 `renderRegion(interruptible: true, ...)`로 요청할 수
있다. 편집 요청이 들어오면 이 렌더링은 작업 순서를 양보하며, 해당 요청이 반환한 Native
버퍼는 픽셀을 Dart로 복사하기 전에 해제할 수 있다. 이미 표시한 이미지는 그대로 사용한다.
입력 중에는 마지막 Native 화면을 유지한다. IME 텍스트와 커서 높이만으로는 문서의 실제
글꼴, 기준선, 셀 안의 줄바꿈을 재현하기 어렵다. Native가 편집을 확인하면 보이는 입력 줄의 Skia
픽셀을 우선 표시한다. `renderPatch`를 지원하고 렌더러가 비어 있으면 커서 위치 조회 전에
해당 줄을 요청한다. 렌더러가 사용 중이었던 경우에도 쪽 수와 측정된 좌표가 유지되면 줄의
Native 픽셀부터 표시하고 일반 타일 갱신 전에 쪽 크기를 다시 확인한다. 입력 대기·확인만으로
부모 화면을 다시 만들지 않는다. 문서·리비전·글꼴·뷰와 최신 입력 토큰이 모두 일치한 결과를 표시한다.
연속 입력 중에는 갱신한 줄을 유지하고 마지막 편집 뒤 150ms가 지나면 보이는 타일을 교체한다.
기존 이미지는 다음 화면을 그린 뒤 해제한다. 타일이 준비되는 동안 해제 대기 이미지가
4 MiB에 이르거나 전체 캐시의 44 MiB를 소진하면 다음 프레임까지 기다린다.
이전 엔진에서는 기존 영역 렌더링으로 입력한 줄을 갱신한다.
Native가 래스터 캐시 설정을 지원하면 편집 중인 쪽의 전체 RGBA 이미지가 32 MiB 안에
들어갈 때 그 이미지를 같은 배율의 타일에도 재사용한다. 메모리 부족 알림을 받으면
Native 캐시 한도를 8 MiB로 되돌리고 해당 문서에서는 타일 렌더링을 사용한다.
터치 스크롤 이후에는 새 편집이나 커서 이동이 있을 때만 커서를 따라간다.
편집 후에는 기존 쪽 크기와 타일 위치를 새 크기를 확인할 때까지 유지한다. 화면 맞춤 배율은
처음 확인한 쪽 너비를 사용하므로 이웃의 넓은 쪽을 불러와도 현재 쪽이 작아지지 않는다.
두 번 탭·더블클릭과 길게 누르기는 Native의 `selectTextUnit`으로 단어를 선택한다.

```bash
flutter test --no-pub test/native_multipage_view_test.dart
flutter test --no-pub test/native_multipage_integration_test.dart \
  --dart-define=RHWP_OWNER_LIBRARY=/absolute/path/librhwp_flutter_owner.so \
  --dart-define=RHWP_NATIVE_LIBRARY=/absolute/path/librhwp_native_ffi.so \
  --dart-define=RHWP_MULTIPAGE_DOCUMENT=/absolute/path/radial-corner-print-contract.hwpx
```

실제 integration 검사는 기존 공개 6쪽 입력의 두 번째 페이지를 Flutter에서 표시한 pixels와
동일한 Native CPU 영역 출력으로 대조한다. 편집 요청이 들어올 때 선택적 760×1000 영역의
RGBA 복사를 건너뛰는지도 확인한다. 합성 geometry/worker 검사와 구분하며 한컴 독립 전쪽
비교·실물 OS IME/AT 및 GPU qualification은 별도 범위다.

기본 example은 CPU 다중 페이지 뷰와 최소 이전/다음·확대/축소 조작을 사용한다.
`RHWP_GPU=true`로 GPU controller가 연결되면 같은 다중 페이지 뷰·탐색·입력 owner를 유지하며
GPU 출력을 선택한다. 정상 GPU 경로에서는 CPU raster/decode를 실행하지 않고, 확정된 GPU
fallback 뒤에만 기존 CPU batch를 만든다. 문서/resource 오류는 실패 진단으로 남는다.
GPU example은 지원 capability가 있는 Linux·Windows에서 기존 두 producer slot을 사용하는
P112 tile group을 선택한다. `RHWP_GPU_TILES=false`로 기존 단일 target을 선택할 수 있다.
macOS의 CV Metal·AppKit Metal은 기존 단일 target 계약을 유지한다. AppKit Metal 선택은 아래
continuous opt-in이 필요하다.
`RHWP_GPU_CONTINUOUS=true`는 기존 Windows immutable ownership transfer 또는 macOS AppKit
Metal opt-in 선택을 유지한다. `onControllerChanged`로 같은 view-owned editor를 전달하므로
P104 lifecycle은 문서 교체 전에 입력 큐를 기다릴 수 있다.

다른 `NativeDocument` owner에 viewport/controller를 다시 연결하면 이전 문서의 탐색 위치와
대기 중 page jump를 초기화한다. 같은 문서가 재조판되어 쪽수가 줄면 대기 jump를 새 쪽수에
맞춰 처리하며, 이전 page index 때문에 viewport 오류가 고정되지 않게 한다.

## iOS Metal 출력

iPhone·iPad의 문서 뷰는 번들에 링크된 Native 소유자의 `gpuMetal.available`을 확인하고,
같은 프로세스의 문서 스냅샷을 Metal/Ganesh로 재생한다. UIKit의 입력을 받지 않는
`CAMetalLayer`가 현재 프레임을 표시하고 Flutter의 편집기와 접근성 트리가 터치,
마우스 선택, 키보드와 문맥 메뉴를 처리한다. 트랙패드의 두 손가락 이동은 스크롤로,
배율 변화는 확대·축소로 처리한다. 생산자 완료와 현재 스냅샷을 확인해야 프레임을 노출한다.
입력기나 도구 모음에 의한 높이 변화에는 같은 배율의 그리기 영역을 보유하고,
보이는 범위로 자른다. 비동기 교체 중에는 보관한 Flutter 타일이 스크롤을 따른다.

기기 화면이 4메가픽셀을 넘으면 최대 두 개의 Metal 레이어로 최대 8메가픽셀을 표시한다.
허용 범위를 벗어난 화면, Metal 미지원 또는 드라이버 실패에는 CPU 타일을 사용한다.
`NativePagedViewportController.rendererStatus`의 `output`은 게시된 UIKit 프레임에서
`metalView`이며, 마지막 프레임에는 Metal 기기 이름, 시뮬레이터 여부, 전체 화면 읽기 횟수가
포함된다. `RHWP_IOS_GPU=false`로 CPU 경로를 선택할 수 있다.

## Android Skia GPU 출력

Android 터치 뷰는 Native의 `gpuGl.available`과 snapshot 기능이 준비되면
`NativeTexturePlatform.android`를 자동 선택한다. NDK의 `native-skia-gl` 빌드에 포함된
Skia Ganesh가 GPU에서 문서 스냅샷을 재생하고, 전용 EGL context/window surface를 통해
`SurfaceProducer`에 게시한다. 조판·셰이핑·스냅샷 생성은 기존 Native owner에서 수행한다.
GPU 스레드는 immutable snapshot만 소비하며 Flutter의 GPU 문맥이나 SkCanvas를 공유하지 않는다.
정상 재생은 `openGlGanesh`, `wholeFrameReadbacks=0`, `wholeFrameCpuUploads=0`인 실제 Native
응답을 확인한 뒤 swap한다. 픽셀을 Dart로 복사하거나 `ui.Image`로 만드는 단계가 없다.

터치의 sparse 쪽 크기 조회·관성·핀치·키보드 위치·마우스 선택을 유지한다. 아직 크기를 모르는
쪽으로 이동하면 먼저 metadata를 읽고 완전한 viewport를 제출한다. 다음 입력·탐색 프레임을
기다리는 동안 완료된 Surface를 유지한다. 손가락 스크롤은 게시된 텍스처를 문서 좌표에 맞춰 이동한다.
두 손가락으로 확대하거나 축소하면 각 쪽이 손가락의 중심을 따라 변하고 쪽 사이 간격은 유지된다.
툴바의 확대·축소와 화면 맞춤, Ctrl·⌘+휠도 현재 프레임에 새 배율을 먼저 적용한다. 연속 명령이
멈추면 마지막 배율에서 다시 그린다. Android ImageReader에서는 손을 뗀 위치에 이전 프레임을
고정하고 새 프레임이 게시되면 같은 위치에서 원래 해상도로 교체한다.
다른 문서·글꼴·기기·크기·DPR의 이전 프레임은 가린다. 실제 게시 이벤트는 status/full stamp와
snapshot을 다시 검사하는 힌트로 사용한다. Android가 제출을 수락한 뒤 250ms 안에 게시하지
못하면 현재 리비전의 CPU 타일을 준비한다. 이전 Surface가 있으면 보이는 모든 쪽의 영역을
현재 리비전의 픽셀이 덮을 때까지 유지하고, 그 뒤 현재 스크롤·확대 좌표로 CPU 타일을 표시한다. 같은
등록에서 현재 문서·리비전·글꼴·뷰·기기·DPR이 일치하는 프레임이 도착하면 GPU 표시를
재개한다. 수락 후 60초 동안 게시되지 않거나 장치 오류가 오면 기존 CPU 대체 경로를 사용한다.
Surface 손실과 비동기 장치 오류도 조회를 깨운다.

단일 target은 축당 4096px, 전체 8M pixels·32 MiB, 최대 네 쪽이다. DPR은 유지한다.
한도·GPU 기능·드라이버·장치 자원 오류에는 아래 CPU Surface 경로를 사용한다. Android 번들
Native는 `librhwp_native_ffi.so`라는 동일 linker namespace/모듈을 사용한다. Android texture ID는
0도 유효하며, close는 EGL owner 종료와 Surface 등록 해제를 확인한다. 미해결 snapshot 퇴역은
Native credit을 계속 보유한다. 자세한 실행·증거 구분은 [Android GPU 검증](ANDROID_GPU_QUALIFICATION.md)을 따른다.

## Android CPU Surface 대체 경로

Android의 `NativePagedDocumentView(touchNavigation: true)`는 owner dispatcher가 Native 타일 전송을
지원하고 Android 플러그인이 준비되면, GPU를 사용할 수 없을 때 `SurfaceProducer` 텍스처 하나에 연속 페이지를 표시한다.
읽기 전용 뷰도 같은 경로를 사용한다. 문서 파싱·조판·Skia CPU 래스터는 기존 Rust·NDK 라이브러리에서 실행하고,
owner는 Native RGBA를 Android Bitmap에 복사한다. 정상 Surface 출력에서는 큰 픽셀 배열이 Dart로 전달되지 않고
`ImmutableBuffer`·`ImageDescriptor`·codec을 통한 `ui.Image` 생성도 건너뛴다.

Android 플러그인의 별도 `HandlerThread`가 페이지·타일의 물리 픽셀 배치를 받아 `lockHardwareCanvas`와
`Canvas.drawBitmap`으로 합성한다. 하드웨어 Canvas를 사용할 수 없는 Surface는 소프트웨어 Canvas로 합성한다.
owner의 문서 입력·버퍼 해제 스레드는 Surface의 버퍼 잠금을 기다리지 않는다. Native Bitmap은 등록한 뒤 수정하지
않으며, 대기 중인 최신 장면 하나와 그리는 장면 하나만 유지한다. 새 장면이 들어오면 이전 대기 장면은 건너뛴다.

게시 ACK는 장면 ID와 Surface 세대가 일치하고 `unlockCanvasAndPost`가 끝났을 때 반환한다. Dart는 이 ACK 이후에
게시된 배치를 갱신하고 게시 중이던 타일 참조를 해제한다. 선택·커서·입력기 후보 좌표는 같은 페이지 배치를 사용한다.
크기 변경과 백그라운드 복귀로 Surface가 교체되면 세대를 갱신하고 현재 배치를 다시 게시한다. 문서 교체·종료는
이전 Surface를 분리하고 렌더 스레드의 대기 작업이 끝난 뒤 producer를 해제한다. ACK 시점과 디스플레이의 실제 표시
시점은 별도로 측정한다.

화면의 실제 DPR을 적용하며 Surface 한 개의 너비·높이는 각각 최대 8192 물리 픽셀, 전체는 최대 8 Mi pixels·32 MiB다.
Native Bitmap registry는 프로세스당 최대 128개·64 MiB이며, 타일 전송 한 개는 최대 16 MiB다. 기존 Dart 터치 캐시의
44 MiB 한도도 적용한다. 이 예산은 Android Surface 버퍼·GPU 캐시·Core·글꼴·Skia 임시 메모리를 포함한 전체 RSS
상한과 구분한다. Surface가 지원되지 않거나 출력·메모리 한도를 넘으면 같은 DPR의 기존 CPU 타일 이미지 경로로
전환한다.

전송은 dispatcher ABI2의 선택적 연산 7과 `rhwp_flutter_owner_has_android_raster`,
`rhwp_flutter_reply_claim_raster_tile`, `rhwp_flutter_owner_release_raster_tile` 심볼을 확인해 사용한다.
구형 라이브러리에는 기존 픽셀 복사 경로를 적용한다. Android 앱 빌드에서 JNI 타일 브리지가 포함된 owner 라이브러리와
Rust Native 라이브러리를 함께 패키징한다. 빌드는 [모바일 앱 PR의 빌드·실행 안내](https://github.com/edwardkim/rhwp/pull/9599)를 따른다.

다음 검사는 타일 픽셀의 Native 소유권, 채널·Surface 세대, 문서 교체·fallback과 대기 장면 병합을 검사한다.
호스트 JNI 검사에는 C 컴파일러와 JDK가 필요하다. 실제 Android에서의 Surface 픽셀 출력과 입력 지연·스크롤 성능은
장비별로 측정하며, 이 경로의 도입만으로 특정 속도 개선 수치를 가정하지 않는다.

```bash
python3 test/native_android_raster_contract.py
python3 android/tests/test_surface_lifecycle.py
flutter test --no-pub test/native_raster_tile_transport_test.dart test/native_raster_surface_test.dart test/native_android_surface_view_test.dart
```

관련 플랫폼 API는 [Flutter SurfaceProducer](https://api.flutter.dev/javadoc/io/flutter/view/TextureRegistry.SurfaceProducer.html)와
[Android Bitmap NDK](https://developer.android.com/ndk/reference/group/bitmap)를 따른다.

## 최대 두 GPU 타일 (P112)

현재 native tile group 구현은 Linux·Windows에 제공한다. macOS native plugin은 검증된 기존
단일 target 소스를 유지한다. 새 Mac tile group은 Apple SDK compile/link·실행 증거 확보 후
[#8701](https://github.com/edwardkim/rhwp/issues/8701)의 후속으로 검토한다. 공통 Dart client는
capability가 없는 plugin에 그룹을 요청하지 않으며, example도 Mac의 타일 모드를 켜지 않는다.

`NativeTextureController(useTileGroups: true, ...)`는 문서·입력·presentation owner 하나로
viewport를 두 물리 직사각형으로 나눈다. 각 축 8192·합계 8 Mi pixels 이하에서 타일별 4096축·
4 Mi pixels·16 MiB 한도를 만족해야 한다. Windows는 256-byte row pitch와 power-of-two surface
두 장의 실제 charge도 검사한다. 기존 두 producer/close record, 네 frame·64 MiB 예산은 늘리지 않는다.
다른 GPU view나 불확정 종료가 slot을 보유하면 그룹을 거부하거나 bounded CPU로 전환한다.

`createGroup/submitGroup/statusGroup/closeGroup/retireGroupAck`는 하나의 device generation을
공유한다. Windows의 registrar import owner는 타일마다 고유하다. 최대 네 쪽의 snapshot은 각각
한 번 capture하며 두 타일의 page job은 같은 destructive lease를 공유한다. 그룹 전체를 검증·준비한
뒤에만 인수하고, 두 publication의 전체 stamp와 page receipt 확인 뒤 같은 opaque cover를 벗긴다.
늦은 응답·불확정 release는 기존 credit을 유지한다.

기본 `NativeDocumentViewport`의 CPU 계획은 여전히 16 MiB다. 큰 GPU 계획은 명시적인
`NativeViewportRasterPolicy.gpuTiled`를 사용한다. `NativePagedDocumentView`는 tiled controller에
이 정책을 적용하며 GPU 실패 시 모든 page placement를 유지한 채 DPR을 내려 전체 CPU batch를
16 MiB에 맞춘다. 화면에 낮은 해상도 표시를 알리고 이전 batch를 paint 후 해제한 다음 교체한다.
본문 일부만 누락하여 한도를 맞추지 않는다. GPU 한도를 넘으면 전체 viewport 진단을 표시한다.

실제 Linux 두 target 실행은 clean source에서 다음과 같이 준비한다. X11 화면은 4200×700 이상이어야 한다.

```sh
python3 tool/build_linux_probe.py --tile-group --flutter-sdk /absolute/flutter \
  --native /absolute/librhwp_native_ffi.so --native-source-head NATIVE_SHA \
  --output /absolute/tile-build
python3 tool/qualify_linux_tile_group.py \
  --runner /absolute/tile-build/runner/build/linux/x64/debug/bundle/rhwp_texture_qualification \
  --native /absolute/librhwp_native_ffi.so --dispatcher /absolute/tile-build/librhwp_flutter_owner.so \
  --fixture /absolute/tile-build/source/bindings/Flutter/test/fixtures/desktop-consumer.hwpx \
  --build-receipt /absolute/tile-build/build-receipt.json --output /absolute/tile-capture
```

4098px viewport의 초기·편집·4097px resize를 실제 compositor에서 capture하고, 같은 immutable
snapshot의 별도 CPU strip·2배 source replay로 양쪽과 seam을 검사한다. 각 CPU 요청은 기존 한도
안에 남는다. 실제 두 registration 종료와 Native 아홉 자원 counter의 0을 확인한다. Xvfb/Mesa 결과는
소프트웨어 실행 증거이며 Windows/macOS SDK·실물 GPU·한컴 독립 출력 qualification을 대신하지 않는다.

기존 32..64회 연속 desktop probe의 선택적 메모리 압박·idle·종료 검증은
[GPU memory acceptance 가이드](GPU_MEMORY_ACCEPTANCE.md)를 따른다.
실제 binding→Native trim 영수증·process RSS·후속 compositor 표시를 함께 기록하며,
회수량 0은 observedNoop으로 남기고 physical VRAM과 consumer GPU 완료는 추정하지 않는다.
