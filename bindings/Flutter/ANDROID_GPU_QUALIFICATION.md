# Android Skia GPU 검증

Android는 별도 EGL ES3 context를 소유하는 render HandlerThread에서 기존 Native GL presenter를
호출한다. Legacy worker·문서·저장·IME는 C owner 스레드에 남고, GPU에는 process-wide immutable
presentation snapshot만 전달한다. SurfaceProducer의 Surface를 EGLWindowSurface로 사용한다.
Core Ganesh replay → GPU scratch → FBO 0 → eglSwapBuffers 순서이며, 공통 Scene 재생을 사용한다.

## 빌드와 선택

[모바일 빌드 안내](https://github.com/edwardkim/rhwp/pull/9599)의 Android NDK 스크립트는
`native-skia-gl`을 사용하고 owner에 `android_gpu.c`, EGL·ANativeWindow·Bitmap JNI를 링크한다.
Android ABI별 Native cdylib와 owner가 모두 필요하다. 이미 빌드한 라이브러리를 쓸 때는
`RHWP_ANDROID_JNI_LIBS`에 ABI 디렉터리가 있는 경로를 지정한다. Native·Flutter·앱 source SHA와
실제 라이브러리·APK 해시를 함께 기록한다.

[Android 빌드 안내](../../apps/Mobile/README.md#android)에 따라 빌드하면 지정된 Native 엔진을 자동으로
준비한다. 기존 엔진 작업 사본은 `RHWP_ANDROID_CORE_SOURCE`로 지정할 수 있다. 미리 빌드한 JNI를 재사용할 때는
라이브러리와 해당 ABI의 `.core.sha256` 파일을 함께 둔다.

```sh
cd apps/Mobile
tool/build-android-native.sh arm64-v8a
flutter build apk --profile --target-platform android-arm64
flutter drive --profile --driver test_driver/native_gpu.dart \
  --target integration_test/native_gpu_smoke_test.dart -d <device>
```

Core의 일반 release 빌드는 높은 LTO 메모리를 요구할 수 있다. 제한된 검증 환경에서 thin LTO·
여러 codegen unit을 사용했다면 opt-level·LTO·codegen 값과 compiler/NDK 버전을 증거에 남긴다.
사용한 최적화 구성을 같은 조건의 성능 대조에 적용한다. 엔진 소스와 binary 옵션의 출처를 구분한다.

## 출력·소유권 계약

- GPU target은 축당 4096px, 8M pixels·32 MiB, 한 viewport 최대 네 쪽이다. 한도를 넘는 요청은
  snapshot을 만들기 전에 CPU 출력으로 전환한다. 다시 한도에 맞는 화면이 들어오면 같은 엔진에서 GPU 출력을 재개한다. 페이지 일부를 생략하거나 GPU용 DPR을 낮추지 않는다.
- create는 실제 texture ID(0 포함)와 양수 device generation을 반환한다. ES3 context/Native presenter가
  준비된 뒤 ready가 된다. owner와 GPU metadata loader는 같은 앱 linker namespace의 Native 모듈을 사용한다.
- submit은 full stamp와 모든 snapshot ID의 소유권을 batch로 이전한다. acceptance·실제 render/swap은
  별도 상태다. 성공한 Native frame의 stamp, backend, whole-frame readback/upload 지표를 검사한다.
- `producerReady`는 실제 swap의 serial/stamp를 전달한다. `producerUnavailable`은 Surface 손실과
  비동기 오류를 알리며 마지막 serial을 재사용할 수 있다. 두 이벤트 모두 status와 snapshot의 재검사를
  요청한다. 이벤트 자체는 화면 소비 완료나 GPU fence가 아니다.
- 글자를 입력하는 동안에는 다음 게시까지 완료된 Surface를 유지한다. 손가락 스크롤 중에는 게시된 텍스처를 Flutter에서 이동시키고 새로 노출된 영역은 페이지 캐시로 그린다. 긴 이동과 스크롤 종료 후에는 새 위치의 Native 프레임으로 교체한다. ImageReader 출력은 교체가 확인될 때까지 Flutter가 이미 읽은 이미지를 손을 뗀 위치에 고정한다. 이전 SurfaceTexture 출력에서는 스크롤이 멈추면 현재 위치의 보이는 페이지를 타일로 준비한 뒤 교체한다. 타일은 기기의 픽셀 밀도를 기준으로 하며 기존 40MiB 예산을 넘으면 배율을 낮춘다. 문서·글꼴·기기·크기·DPR가 바뀌면 이전 프레임을 숨긴다.
- 292dpi 태블릿과 같은 분수 DPR에서는 Native JSON 왕복으로 배율의 마지막 비트가 달라질 수 있다. Android는 문서·개정·글꼴·화면·장치 식별자가 모두 같고 두 배율이 이웃한 binary64 값일 때 Native에서 각 스냅샷을 다시 확인한다. 확인된 프레임은 Flutter가 제출한 원래 배율로 보고한다.
- Android가 수락 전에 오래된 스냅샷을 거부하면 Flutter가 해당 스냅샷을 해제하고 같은 GPU 장치에서 현재 화면을 다시 캡처한다. 잠시 Surface를 쓸 수 없는 경우와 같은 화면당 네 번의 재시도 한도를 적용한다. 한도에 도달하면 `staleFrame` 오류를 보존해 CPU 출력으로 전환한다.
- 편집 키보드가 열리면 같은 창·너비·DPR에서 게시한 문서를 원래 픽셀 배율로 잘라 표시한다. 본문에 설정하는 `maxViewportHeight`는 상단 조작부를 숨겼을 때 확보할 수 있는 논리 높이다. Native 대상이 허용하는 범위에서 이 높이를 미리 확보하고, 커서·선택 및 스크롤 범위는 현재 보이는 영역을 사용한다.
- Android에서 입력으로 전체 쪽 수가 바뀌면 게시된 프레임을 표시하면서 새 캐럿 위치를 최대 150ms 기다린다. 캐럿이 화면 밖으로 이동하면 자동 스크롤된 위치를 새 프레임에 반영한다. 위젯 회귀 검사에서는 같은 리비전의 제출이 2회에서 1회로 줄고 CPU 타일 요청은 0회였다.
- GPU 텍스처는 화면만 그린다. 본문 뷰가 전체 영역의 포인터 입력을 받아 편집 모드에서는 탭으로 커서를 옮기고 마우스 드래그로 텍스트를 선택한다. 손가락 드래그는 읽기와 편집 모드에서 모두 문서를 스크롤한다.
- resize/background는 EGL context를 보존하고 window surface를 교체/park한다. window 세대와
  Native device generation을 분리한다. 실제 context loss는 기존 출력으로 복귀한다.
- close는 accepted snapshot과 in-flight replay의 참조를 정리한 뒤 EGL context/Surface를 퇴역시킨다.
  snapshot release가 실패해도 EGL은 정리하며, 미확정 snapshot은 최대 두 registration credit에 계속
  과금한다. Native/GLES DSO는 process lifetime에 pin해 Rust TLS destructor의 코드 수명을 보장한다.
  다른 renderer와 display를 공유할 수 있으므로 eglTerminate는 호출하지 않는다.

## 재현 가능한 검사

```sh
python3 bindings/Flutter/android/tests/test_gpu_jni.py
python3 bindings/Flutter/android/tests/test_gpu_lifecycle.py
python3 bindings/Flutter/android/tests/test_surface_lifecycle.py
```

위 호스트 검사는 fixture EGL·Android/JVM으로 프로토콜·thread·참조·close·손실 이벤트를 검사한다.
실제 GPU 실행으로 분류하지 않는다. Native의 `native_gles_contract.py`는 실제 GLES3 FBO에
스냅샷을 재생하고 픽셀·다시 재생·stale·wrong-thread·not-current·실패 픽셀 보존을 확인한다.
그때 쓰는 readPixels는 검증 도구의 별도 readback이다.

`native_gpu_smoke_test.dart`는 실제 앱 번들 로딩과 자동 GPU 선택, 문서 편집 뒤 새 revision의
Native GPU frame 게시, whole-frame readback/upload 0, 드라이버 정보를 확인하고 스크린샷을 만든다. 스크롤 중에는 문서 좌표와 실제 텍스처의 화면 변위, Native 프레임 제출 수를 함께 검사한다.
판정은 `nativeGpuActive=true`, backend `openGlGanesh`, 실제 GL driver 및 편집 revision에 근거한다.
성공한 프레임의 status에는 Native가 측정한 `replayMicros`와 `flushSubmitMicros`, Android가
`eglSwapBuffers` 호출에서 보낸 `eglSwapMicros`가 들어간다. 세 값은 렌더 스레드의 경과 시간이다.
GPU 명령 완료나 패널 표시 시점은 별도 기기 측정이 필요하다.

SwiftShader·llvmpipe 등의 결과는 소프트웨어 드라이버에서 GPU API 경로를 실행한 근거다.
실제 기기의 가속·속도는 해당 기기에서 별도로 확인한다. `glVendor`, `glRenderer`, `glVersion`,
화면 크기/DPR, Native·Flutter·앱 source, build mode, frame/input timing을 함께 기록한다.
드라이버 이름만으로 실물 GPU 성능 검증을 완료했다고 판정하지 않는다.
