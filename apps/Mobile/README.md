# RHWP 모바일 미리보기

Android와 iOS에서 HWP·HWPX 샘플의 첫 페이지를 표시합니다. Flutter 화면은
[Flutter Native 바인딩](../../bindings/Flutter/README.md)의 CPU 뷰를 사용합니다. 앱에 포함된
Rust·Skia 라이브러리는 C dispatcher의 전용 스레드에서 호출합니다.

## 공통 준비

Flutter 3.47 이상, Dart 3.13 이상, 저장소에 지정된 Rust 도구 체인과 Python 3이 필요합니다.
저장소 루트에서 기존 HWP·HWPX 샘플을 앱 자산으로 복사합니다.

```sh
python3 apps/Mobile/tool/prepare_smoke_fixtures.py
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

앱에서 **HWP 샘플**, **HWPX 샘플**을 차례로 눌러 각 문서의 첫 쪽이 화면에 나타나는지 봅니다.
다음 테스트는 두 형식의 쪽수와 서로 다른 렌더링 프레임이 실제 위젯에 표시되는지 확인합니다.

```sh
flutter analyze
flutter test integration_test/mobile_smoke_test.dart -d <device>
```
