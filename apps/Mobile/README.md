# RHWP 모바일 편집기

Android와 iOS에서 HWP·HWPX 문서를 열고 편집합니다. **문서 열기**를 누르거나 기기의
파일 앱에서 RHWP로 문서를 엽니다. 한 손가락으로 쪽을 스크롤하고 두 손가락을 오므리거나
벌려 화면 크기를 조절합니다. 드래그와 확대 중에는 렌더링된 이미지가 손가락을 따라
움직입니다. 화면에 보이는 쪽의 크기를 먼저 읽고 이웃 쪽의 이미지를 준비합니다. 화면 이동이
멈추면 현재 위치를 더 선명하게 표시합니다.

256쪽이 넘는 문서도 연속으로 스크롤합니다. 손가락으로 움직이거나 관성으로 이동하는 동안
현재 쪽 번호가 바뀝니다. 문서를 아래로 스크롤하면 상단 메뉴와 도구 모음이 접히고,
위쪽으로 스크롤하면 다시 열립니다. 접힌 상태에서는 오른쪽 위의 쪽 번호와 **상단 도구 표시**
버튼을 사용할 수 있습니다. 접근성 탐색이 활성화되면 도구를 계속 표시합니다.
현재 쪽 번호를 누르면 문서가 같은 자리에
표시된 채로 쪽 번호 입력창이 열립니다. 번호를 입력하고 **적용**을 누르면 그 쪽으로 이동합니다.
**보기** 메뉴에서 쪽 너비 맞춤, 한 쪽 맞춤과 100% 배율을 선택하거나 현재 쪽의 본문과
표 셀을 화면 읽기용 텍스트로 엽니다.
화면의 짧은 변이 600dp 이상이면 문서 위에 도구 모음이 나옵니다. 열기·저장, 실행 취소,
클립보드, 찾기, 글자·문단 서식, 확대와 쪽 맞춤을 바로 사용할 수 있습니다.

- 본문이나 편집 가능한 표 셀을 눌러 커서를 놓고, 길게 누른 뒤 끌어서 텍스트를
  선택합니다. 편집 메뉴에서 실행 취소, 다시 실행, 글자 서식, 문단 양식 및 쪽 설정을
  사용합니다. 본문은 일반 텍스트와 지원되는 HTML을 클립보드로 주고받고, 표 셀은
  한 문단의 일반 텍스트를 붙여넣습니다.
- 지원되는 위치에 표, 도형, 수식과 PNG·JPEG 그림을 넣을 수 있습니다. 표의 셀을
  누르고 **표 속성**을 열어 크기, 셀 여백·간격과 쪽 나눔을 편집합니다. 그림을
  누르고 **그림 크기**를 열면 크기를 바꿀 수 있습니다.
- 찾기 및 바꾸기는 Native 검색 결과로 이동하고 편집 가능한 일치 항목을 바꿉니다.
- **저장**은 **내 문서**에 HWP·HWPX 편집본을 만들고, 이후 같은 파일에 저장합니다.
  기존 파일과 이름이 겹치는 새 문서에는 번호를 붙입니다. 시작 화면이나 파일 메뉴의
  **내 문서**에서 저장한 파일을 다시 열 수 있습니다. **다른 이름으로 저장**은 새
  파일을 만들고 그 파일에서 편집을 계속합니다.
- **사본 내보내기**는 가져온 원본을 보존하면서 공유 위치에 별도 HWP·HWPX 파일을 씁니다.
  내 문서에 남은 편집 변경 사항은 원래 저장 상태를 유지합니다. PDF 내보내기와 인쇄는
  지정한 쪽 범위를 사용합니다. 미저장 변경 사항은 앱의 비공개 저장 공간에 복구본으로
  기록하며, 첫 화면에서 최근 복구 문서를 열 수 있습니다. 새 복구본이 저장된 뒤 이전 복구본을
  정리하고 기존 앱이 작성한 복구본도 열 수 있습니다.

Flutter 화면은 [Flutter Native 바인딩](../../bindings/Flutter/README.md)을 사용합니다.
Android에서는 앱에 포함된 Rust·Skia 라이브러리를 NDK로 빌드합니다. Android는 `native-skia-gl` 기능이
준비되면 Skia Ganesh로 문서 스냅샷을 GPU에 그려 EGL Surface로 게시합니다. 픽셀을 Dart로
복사하거나 `ui.Image`로 디코딩하지 않습니다. 조판·셰이핑과 스냅샷 생성은 Native owner에
남고, GPU 문맥·재생·swap은 별도 스레드에서 수행합니다. Flutter의 GPU 문맥은 공유하지 않습니다.
입력 중 다음 프레임을 기다릴 때는 완료된 프레임을 유지합니다. 손가락으로 스크롤하면 이미 그린 문서가 손가락을 따라 움직이고, 새로 보이는 영역은 페이지 캐시로 채웁니다. 긴 이동과 스크롤 종료 후에는 새 위치의 GPU 프레임을 표시합니다. 글꼴·문서·기기·화면 크기가 바뀌면 이전 픽셀을 숨깁니다.
GPU가 지원되지 않거나 장치 오류가 발생하면 네이티브 Bitmap·Surface 출력으로 돌아가고,
그 경로도 지원되지 않으면 Flutter 이미지 출력을 사용합니다. Bitmap·이미지 경로에서는
문서를 CPU에서 래스터화합니다. iOS에서는 Metal 기기와 연결된 UIKit 뷰가 문서 스냅샷을 직접 표시합니다.
게시된 프레임을 앱 정보의 **문서 렌더링**에서 확인할 수 있습니다. Metal을 사용할 수 없을 때는 Flutter 타일을 사용합니다.
CPU 출력에서 편집이 반영되면 입력한 줄을 실제 문서 글꼴로 먼저 그립니다. 그동안 주변 타일은 유지하고,
입력이 잠시 멈추면 화면 해상도로 갱신합니다.
커서나 선택 영역만 움직일 때는 본문의 기존 이미지를 재사용합니다.
손으로 문서를 스크롤하면 그 위치를 유지합니다. 관성 스크롤 도중 화면을 누르면 스크롤만
멈춥니다.
본문을 다시 누르면 닫았던 키보드를 열 수 있습니다. 입력 위치가 이미 보이면 화면을
그대로 유지하고, 키보드가 가리는 경우에만 스크롤해 입력 위치를 보여 줍니다.
단어를 길게 누르거나 두 번 눌러 선택합니다. 손을 뗀 뒤 양쪽 선택 손잡이를
드래그해 범위를 조절할 수 있습니다.
화면 위·아래 가장자리에서 손잡이를 잡고 있으면 문서가 따라 스크롤됩니다.
선택을 마치고 손을 떼면 **잘라내기**, **복사**, **붙여넣기**, **전체 선택** 메뉴가 표시됩니다.
스크린리더에서도 같은 선택 범위를 읽고 조절합니다. 태블릿에서 마우스 기본 버튼으로
드래그하면 텍스트를 선택하고, 휠이나 손가락으로 문서를 스크롤합니다. 두 번 클릭하면
단어를 선택합니다.

태블릿에서는 한 줄 도구 모음의 **편집**, **서식**, **삽입**, **보기** 탭에서 명령을 고릅니다.
편집은 실행 취소·클립보드·찾기·저장, 서식은 글꼴·강조·문단 정렬과 양식, 삽입은 표·수식·도형·그림,
보기는 배율·쪽 설정·읽기를 제공합니다. 한 줄에 들어가지 않는 명령은 **도구 더 보기**에 있고,
현재 쪽 표시를 누르면 이동할 쪽을 입력할 수 있습니다.

홈과 문서 화면의 **파일 → 앱 정보**에서 설치된 앱의 버전과 빌드 번호, 오픈 소스 라이선스를 확인합니다.
Android에서 문서를 연 뒤 **파일 → 앱 정보 → 문서 렌더링**을 보면 앱 정보를 열었던 시점에 문서를 그리던 출력 경로가 표시됩니다. GPU 프레임이 게시된 적이 있으면 GL 드라이버 이름을, CPU 출력으로 전환됐으면 확인 가능한 사유를 함께 표시합니다. **렌더링 정보 복사**로 뷰포트의 실제 픽셀 크기와 배율, 마지막 GPU 프레임의 리비전·재생 시간도 확인할 수 있습니다.

**파일 → 설정**에서 시스템·밝게·어둡게 중 앱 테마를 고릅니다. 문서의 종이와 글자 색은
원본을 따릅니다. 편집 후 복구 사본을 만들지와 대기 시간을 바꾸거나, 최근 사용한 글꼴을
글자 서식 목록 맨 위에 표시할 수 있습니다. 설정은 앱을 다시 열어도 유지됩니다. 외장
키보드의 편집 단축키도 이 화면에서 확인합니다.

## 공통 준비

Flutter 3.47 이상, Dart 3.13 이상과 저장소에 지정된 Rust 도구 체인이 필요합니다.
시작 화면에서 기기의 문서를 열거나 **내 문서**에 저장한 파일을 엽니다.
**최근 문서**에는 성공적으로 열거나 저장한 문서 최대 10개가 표시됩니다. 가져온
문서는 앱 전용 저장 공간에 보관된 사본으로 다시 열립니다. 최근 목록에서 항목을
제거하면 앱이 보관한 가져오기 사본도 지워집니다. 내 문서의 저장 파일은 보존됩니다.

기기의 파일 앱에서도 HWP·HWPX 파일을 선택해 RHWP로 열 수 있습니다. Android는
파일 앱이 전달하는 한글 문서 MIME을 사용합니다. 일반 이진 파일이나 ZIP으로
전달될 때는 URI 경로에 HWP·HWPX 확장자가 있는 경우에도 열 수 있습니다.
파일 앱이 일반 MIME과 불투명한 URI만 전달하면 RHWP의 **문서 열기**에서
선택하세요. iOS 파일 앱에는 HWP·HWPX 확장자와 문서 MIME을 모두 등록합니다.
검증용 HWP·HWPX 문서는 테스트를 실행할 때 준비합니다.

```sh
cd apps/Mobile
flutter pub get
```

## Android

JDK 17, Flutter에서 요구하는 Android SDK, NDK `28.2.13676358`을 준비합니다. `apps/Mobile`에서
기기용 arm64와 에뮬레이터용 x86_64 라이브러리를 빌드합니다. 스크립트는 각 라이브러리의
16 KiB 정렬을 확인하고, owner 라이브러리에 Android Bitmap/JNI 및 EGL/GLES 브리지를 함께 빌드합니다.
Native는 Skia Ganesh·GL을 포함하며 최종 cdylib만 생성합니다. Native release의
최적화 수준을 유지하고 thin LTO·Rust codegen 16개로 빌드해 컴파일의 순간 메모리를 줄입니다.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
tool/build-android-native.sh
flutter build apk --debug --target-platform android-arm64,android-x64
flutter run -d <device>
```

기기 한 대만 검증하려면 `tool/build-android-native.sh arm64-v8a` 또는
`tool/build-android-native.sh x86_64`를 사용합니다. 결과는 기본적으로 `build/android-native/jniLibs`에
생깁니다. 같은 소스에서 미리 빌드한 라이브러리를 사용하려면 `RHWP_ANDROID_JNI_LIBS`에
`arm64-v8a`·`x86_64` 하위 디렉터리가 있는 절대 경로를 지정합니다.

실제 arm64 기기에서 스크롤 성능을 확인할 때는 릴리스 모드로 빌드된 Native 라이브러리와
Flutter 프로파일 APK를 사용합니다. Native 빌드 스크립트는 기본으로 `--release`를 사용합니다.

```sh
tool/build-android-native.sh arm64-v8a
flutter build apk --profile --target-platform android-arm64
```

## iOS

Xcode가 설치된 Mac에서 빌드합니다. 앱의 최소 배포 대상은 iOS 15입니다.
Apple Silicon Mac의 `apps/Mobile`에서 기기·시뮬레이터 타깃을 설치합니다.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
tool/build-ios-native.sh
flutter build ios --simulator --debug
flutter build ios --release --no-codesign
```

Intel Mac에서는 `aarch64-apple-ios-sim` 대신 `x86_64-apple-ios`를 사용합니다. 이미 준비한
`native-skia-metal` XCFramework가 있으면 `ios/Frameworks/RhwpNative.xcframework`에 배치합니다.
실기기에서 실행하려면 Xcode에서 서명 팀을 선택한 뒤 `flutter run --release -d <device>`를 실행합니다.

실제 iPhone·iPad에서 Metal 사용 여부, 키보드 전후 화면과 스크롤 중 페이지 갱신을 확인하려면
다음 검사를 실행하세요. `document-ui.json`에 네이티브 게시 프레임의 기기 이름, 시뮬레이터
여부, 문서 수정 전후 리비전과 전체 화면 읽기 횟수를 저장합니다. `--dart-define=RHWP_IOS_GPU=false`로
앱을 실행하면 같은 문서를 CPU 타일 경로로 비교할 수 있습니다.

```sh
RHWP_GPU_TEST_OUTPUT=build/ios-metal-proof flutter drive \
  --driver=test_driver/native_gpu.dart --target=integration_test/native_gpu_smoke_test.dart -d <device>
```

### 파일 앱 미리보기와 썸네일

iOS 15 이상에서는 파일 앱에서 HWP·HWPX를 길게 누른 뒤 **훑어보기**를 선택하면
최대 12쪽을 PDF로 미리 볼 수 있습니다. 폴더의 썸네일은 같은 문서 엔진이 첫 쪽을
그려서 제공합니다. 확장은 16 MiB 이하의 문서를 읽으며 원본은 수정하지 않습니다.

빌드 후 `python3 tool/check_ios_quicklook.py build/ios/iphonesimulator/Runner.app`으로
두 확장의 실행 파일과 문서 형식 등록을 확인합니다. 기기 빌드는 `build/ios/iphoneos/Runner.app`을
사용합니다. 설치 후 여러 쪽 HWP와 HWPX를 파일 앱에 저장하고 썸네일과 훑어보기를 확인합니다.

## 확인

기기 스모크는 앱의 임시 디렉터리에 HWP·HWPX를 생성하고 **문서 열기**를 통해 두 형식의
첫 쪽이 표시되는지 확인합니다. 실제 기기에서는 파일 앱에서 가져오기, 저장 위치 선택 취소,
저장 사본 다시 열기와 인쇄 화면도 확인합니다. 빠르게 드래그한 뒤 손을 뗐을 때 스크롤이
감속하며, 움직임이 멈춘 뒤 현재 화면의 글자와 표 선이 기기의 화면 배율에 맞게 표시되는지
확인합니다.
Android에서는 첫 쪽이 선명하게 표시된 뒤 본문을 탭해 커서를 옮기고, 빈 여백에서 손가락으로 끌어 읽기·편집 모드 모두에서 스크롤되는지 확인합니다.
앱을 배경으로 보냈다가 다시 열고,
화면 회전과 창 크기 변경 후에도 본문과 선택 영역이 맞는지 확인합니다. Surface를 만들 수
없거나 출력 오류가 발생하면 같은 화면 배율의 Flutter 이미지 출력으로 돌아갑니다.
GPU 출력은 물리 픽셀 기준 32 MiB 화면 버퍼와 최대 네 쪽의 스냅샷을 사용합니다.
이를 넘는 창이나 배율에서는 기존 출력으로 돌아가며, 화면 일부를 생략하지 않습니다. 픽셀 전송 경로를
바꾼 효과와 실제 입력 지연 시간은 프로파일 APK로 기기에서 측정합니다.
Android에서는 새 문서를 **내 문서**에 저장해 다시 열고, 같은 이름으로 두 번째 문서를
저장했을 때 번호가 붙는지 확인합니다. 미저장 문서를 수정한 뒤 복구본이 기록될 때까지 잠시
기다립니다. 앱을 강제로 종료한 뒤 다시 실행해 **최근 복구 문서 열기**에서 해당 변경을 확인합니다.

```sh
flutter analyze
flutter test integration_test/mobile_smoke_test.dart -d <device>
```

호스트용 Native Skia 및 Flutter owner 라이브러리가 있으면 같은 경로에 다시 저장하기,
사본 내보내기 취소, 복구, PDF 생성, 선택기와 외부 파일 열기, 그림·표 속성 편집과 태블릿
도구 모음을 기기 없이 확인할 수 있습니다. Python 3으로 만든 383쪽 테스트 문서를 열어 첫 쪽을 표시하는 데 필요한
쪽 크기 조회 수와 마지막 쪽으로 이동한 뒤 이전 쪽으로 스크롤하는 동작도 검사합니다.

```sh
flutter test test \
  --dart-define=RHWP_OWNER_LIBRARY=/absolute/path/to/owner-library \
  --dart-define=RHWP_NATIVE_LIBRARY=/absolute/path/to/native-library
```

Android GPU 경로를 실제 기기에서 검사하려면 다음 통합 검사를 실행합니다. 결과는 번들
Native 로딩·자동 GPU 선택·문서 편집 뒤 게시 stamp·GPU 전용 재생 지표와 GL 드라이버를
포함합니다. 검증 도구가 만드는 스크린샷은 제품의 렌더 경로와 별도입니다. SwiftShader나
Mesa 소프트웨어 드라이버에서의 성공은 GPU API 경로의 실행 근거이며 실물 GPU 성능
측정을 대신하지 않습니다.

`viewport`에는 문서 영역의 논리 크기, Flutter 뷰의 물리 크기와 기기 픽셀 비율이 기록됩니다.
`firstPublication`과 `editedPublication`에는 각 대기 시작부터 단계별 첫 관측 시각과 전체 대기 시간이 마이크로초로 기록됩니다.
`firstCpuPreviewRequestedMicros`는 임시 CPU 미리보기 요청을 처음 관측한 시각이며, 관측되지 않으면 `null`입니다.
`drag`는 손가락을 떼기 전의 문서·텍스처 변위를, `release`는 손을 뗀 뒤 새 프레임이 게시될 때까지 기존 텍스처의 위치와 표시를 확인한 표본 수를 기록합니다. 프레임 고정을 지원하지 않는 Android 출력에서는 문서 전체를 덮는 현재 미리보기를 표시한 표본 수도 기록합니다. 같은 위치에서 손을 떼기 직전과 직후의 화면은 `android-skia-drag-held.png`와 `android-skia-drag-released.png`에 저장됩니다. 다음 프레임의 게시가 그 뒤에 시작되면 대기 중인 화면도 `android-skia-drag-pending.png`에 저장합니다.
`pinch`는 두 손가락을 댄 상태에서 확대·축소한 배율과 추가로 접수·게시된 Native 프레임 수를 기록합니다.
같은 Android 검사에서 열리는 4쪽 문서는 편집 전후의 첫 줄을 같은 좌표에서 캡처합니다.
`document-ui.json`에는 키보드 인셋 출처, 본문과 텍스처의 높이, 화면을 누른 채 읽은 쪽 번호가 기록됩니다.
`document-before-edit.png`, `document-edit-active.png`, `document-scroll-held.png`로 글자와 상단 도구의 실제 표시 상태를 비교할 수 있습니다.

검사가 실패했을 때 텍스처 ID가 있으면 종료 직전의 네이티브 상태도 `lastNativeStatus`에 기록합니다.

```sh
flutter drive --profile --driver test_driver/native_gpu.dart \
  --target integration_test/native_gpu_smoke_test.dart -d <device>
```

특정 실기기의 GPU를 검증할 때는 위 명령에 `RHWP_EXPECT_GL_RENDERER=Adreno`처럼
해당 기기의 렌더러 이름 일부를 환경 변수로 지정합니다. 편집 프레임의 드라이버가
일치하고 소프트웨어 렌더러 판정이 꺼져 있어야 통과합니다. `build/android-gpu-proof/`의
`gpu-integration.json`에는 Native 편집 요청의 소요 시간과 요청 시작부터 새 revision의
게시를 테스트에서 관측할 때까지의 시간이 마이크로초로 기록됩니다. 후자는 테스트의
폴링 간격을 포함합니다. 편집 화면 PNG도 같은 디렉터리에 저장합니다.
