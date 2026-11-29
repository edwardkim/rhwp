# RHWP 모바일 편집기

Android와 iOS에서 HWP·HWPX 문서를 열고 편집합니다. **문서 열기**를 누르거나 기기의
파일 앱에서 RHWP로 문서를 엽니다. 한 손가락으로 쪽을 스크롤하고 두 손가락을 오므리거나
벌려 화면 크기를 조절합니다. 드래그와 확대 중에는 렌더링된 이미지가 손가락을 따라
움직입니다. 화면에 보이는 쪽의 크기를 먼저 읽고 이웃 쪽의 이미지를 준비합니다. 화면 이동이
멈추면 현재 위치를 더 선명하게 표시합니다.

256쪽이 넘는 문서도 연속으로 스크롤합니다. 현재 쪽 번호를 누르면 문서가 같은 자리에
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

Flutter 화면은 [Flutter Native 바인딩](../../bindings/Flutter/README.md)의 CPU 뷰를
사용합니다. 앱에 포함된 Rust·Skia 라이브러리는 C dispatcher의 전용 스레드에서 호출합니다.
문단 끝에 입력한 글자는 화면에 먼저 표시하고, 편집이 반영되면 입력한 줄부터 문서 글꼴로
다시 그립니다. 연달아 입력하면 편집한 줄을 기존 페이지 위에 표시합니다.
입력이 잠시 멈추면 주변 타일을 화면 해상도로 교체합니다.
커서나 선택 영역만 움직일 때는 본문의 기존 이미지를 재사용합니다.
손으로 문서를 스크롤하면 그 위치를 유지합니다. 관성 스크롤 도중 화면을 누르면 스크롤만
멈춥니다.
본문을 다시 누르면 닫았던 키보드를 열 수 있습니다. 키보드가 열릴 때 방금 누른 입력
위치가 키보드 위에 보이도록 화면을 맞춥니다. 단어를 길게 누르거나 두 번 눌러
선택합니다. 마우스로도 두 번 클릭해 단어를 선택할 수 있습니다.

홈과 문서 화면의 **파일 → 앱 정보**에서 설치된 앱의 버전과 빌드 번호, 오픈 소스 라이선스를 확인합니다.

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
16 KiB 정렬을 확인합니다.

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
`native-skia` XCFramework가 있으면 `ios/Frameworks/RhwpNative.xcframework`에 배치합니다.
실기기에서 실행하려면 Xcode에서 서명 팀을 선택한 뒤 `flutter run --release -d <device>`를 실행합니다.

## 확인

기기 스모크는 앱의 임시 디렉터리에 HWP·HWPX를 생성하고 **문서 열기**를 통해 두 형식의
첫 쪽이 표시되는지 확인합니다. 실제 기기에서는 파일 앱에서 가져오기, 저장 위치 선택 취소,
저장 사본 다시 열기와 인쇄 화면도 확인합니다. 빠르게 드래그한 뒤 손을 뗐을 때 스크롤이
감속하며, 움직임이 멈춘 뒤 현재 화면의 글자와 표 선이 기기의 화면 배율에 맞게 표시되는지
확인합니다.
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
