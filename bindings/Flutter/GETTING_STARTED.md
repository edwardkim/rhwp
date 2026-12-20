# Flutter 바인딩으로 첫 표 만들기

[첫 표 예제](example/bin/first_table.dart)는 새 문서에 2×2 표를 만들고 왼쪽 위와 오른쪽 아래 셀을 연보라색으로 칠합니다.
파일을 저장한 뒤 다시 열어 네 셀을 모두 확인합니다. 첫 실행에는 화면이나 샘플 문서가 필요하지 않습니다.

## 1. Native와 Flutter 연결하기

아래 명령은 Linux용입니다. [개발 환경 가이드](../../mydocs/manual/dev_environment_guide.md)에 따라 Rust 빌드 환경을 준비하고
Flutter 3.47 이상과 Dart 3.13 이상, Python 3, C11 컴파일러를 설치하세요. Linux에서 실행한 조합은 Flutter 3.47.9와 Dart 3.13.7입니다.
저장소 루트에서 시작해 같은 Bash 셸로 진행하세요.

```bash
root="$(git rev-parse --show-toplevel)"
cd "$root"
mkdir -p "$root/output"
demo="$(mktemp -d "$root/output/flutter-table.XXXXXX")"
native="$root/target/pr-review/release/librhwp_native_ffi.so"
owner="$demo/librhwp_flutter_owner.so"

cargo build --locked --release --target-dir "$root/target/pr-review" \
  -p rhwp-native-ffi --features native-skia

cd "$root/bindings/Flutter"
flutter pub get
python3 tool/build_dispatcher.py --output "$owner"
```

`native`는 문서를 처리하는 Rust 라이브러리입니다. `owner`는 Native 호출과 버퍼 해제를 같은 OS 스레드에서 수행합니다.
두 파일은 같은 체크아웃에서 빌드하세요. 바인딩은 실행 중에 엔진을 내려받지 않습니다.

## 2. 저장하고 다시 열기

```bash
dart run example/bin/first_table.dart "$owner" "$native" "$demo/first.hwpx"
dart run example/bin/first_table.dart "$owner" "$native" "$demo/first.hwp"
```

두 명령 모두 `Reopened`와 파일 경로 뒤에 아래 네 색을 출력하면 성공입니다.
왼쪽 위부터 한 행씩 읽은 결과입니다.

```text
[#bbaacc, #ffffff, #ffffff, #bbaacc]
```

| | 왼쪽 열 | 오른쪽 열 |
| --- | --- | --- |
| 첫째 행 | 0 · 연보라 | 1 · 흰색 |
| 둘째 행 | 2 · 흰색 | 3 · 연보라 |

출력 파일이 이미 있으면 예제는 저장을 거부합니다. 다른 파일 이름으로 다시 실행하세요.
같은 파일의 실제 열기와 첫 페이지 일부의 CPU 렌더링도 확인할 수 있습니다.

```bash
dart run tool/native_ffi_smoke.dart "$owner" "$native" "$demo/first.hwpx"
```

결과에서 `"inputOpened":true`와 `"ownedPixelsSurviveClose":true`를 확인하세요.

## 3. 내 앱에 연결하기

개발 중에는 Flutter 앱의 `pubspec.yaml`에 로컬 패키지 경로를 추가하고 앱 폴더에서 `flutter pub get`을 실행하세요.
아래는 앱과 rhwp 저장소가 같은 상위 디렉터리에 있을 때의 예입니다.

```yaml
dependencies:
  flutter:
    sdk: flutter
  rhwp_native_reference:
    path: ../rhwp/bindings/Flutter
```

Dart에서 문서를 다룰 때는 `package:rhwp_native_reference/rhwp_native.dart`를 가져옵니다.
위젯까지 사용할 때는 `package:rhwp_native_reference/rhwp_native_flutter.dart` 하나로 두 API를 사용할 수 있습니다.

| 구현할 동작 | 코드를 읽는 순서 |
| --- | --- |
| 문서를 만들거나 열기 | [첫 표 예제](example/bin/first_table.dart)의 `NativeOwnerTransport.connect` → `NativeDocument.connect` → `newDocument()`. 기존 파일은 [NativeFileStore](lib/src/native_file_store.dart)의 `openPath()`로 엽니다. |
| 표에 서식 적용 | `insertTable()`에서 기준 셀 주소를 얻고 `shadeDiagonal()`에서 [selectTableCells](lib/src/native_table_cells.dart)로 대상 셀을 지정합니다. `appearance()`로 편집 가능 여부를 확인한 후 `format()`을 호출합니다. |
| 화면과 키보드 연결 | [참조 편집기](example/lib/main.dart)에서 `onControllerChanged`로 현재 컨트롤러를 받습니다. Native 명령이 캐럿을 옮긴 뒤 입력을 시작하려면 [focusTextInput()](lib/src/native_editor_controller.dart)을 기다립니다. [위젯 검사](test/native_editor_view_test.dart)에서 포커스와 커서 위치를 확인할 수 있습니다. |
| 저장과 종료 | 예제는 `saveCheckpoint(requireNew: true, …)`로 새 파일을 만들고 `finally`에서 `document.dispose()`를 기다립니다. 실제 앱에서는 [문서 수명 관리](DOCUMENT_LIFECYCLE.md)에 따라 조합 입력을 마무리하고, 저장되지 않은 변경과 손실 보고를 사용자에게 확인하세요. |

`cells: [0, 3]`은 이 표의 물리 셀 두 개를 지정합니다. 병합 셀이 있는 문서에서 행과 열을 곱해 인덱스를 추정하면 다른 셀이 선택될 수 있습니다.
직사각형은 `range`를 사용하고, 개별 셀을 지정할 때는 `supportsExplicitCellSelection`을 확인하세요.
해당 기능이 없으면 개별 선택을 비활성화하세요. 두 셀을 포함하는 직사각형을 대신 넘기면 중간 셀까지 칠해집니다.

## 4. 참조 편집기에서 확인하기

Linux 데스크톱 빌드에 필요한 GTK 개발 패키지와 컴파일러를 갖춘 환경에서 실행하세요.
아래 명령은 [기존 참조 앱 빌드 도구](RUNTIME_BUNDLE.md#기존-참조앱-빌드와-실행)로 CPU 표시 경로를 선택합니다.
이 도구는 작업 트리의 빌드 입력이 커밋된 상태에서만 동작하며, 체크아웃 외부에 새 runner와 실행 번들을 만듭니다.

```bash
cd "$root/bindings/Flutter"
sdk="$(dirname "$(dirname "$(readlink -f "$(command -v flutter)")")")"
desktop="$(mktemp -d)"
python3 -B tool/reference_app.py build --cpu \
  --flutter-sdk "$sdk" --native "$native" \
  --native-source "$(git rev-parse HEAD)" --output "$desktop/reference"
echo "$demo/first.hwpx"
python3 -B tool/reference_app.py run --bundle "$desktop/reference/bundle"
```

위 명령은 Flutter SDK의 `bin/flutter`가 PATH에 있고 1단계부터 Git 커밋이 같은 경우에 사용합니다.
Flutter 실행용 래퍼를 쓴다면 `sdk`를 실제 SDK 루트로 지정하세요.
다른 커밋에서 만든 라이브러리를 사용할 때는 `--native-source`에 그 커밋의 전체 SHA를 넣어야 합니다.

앱 상단의 **HWP/HWPX 파일 경로**에 `echo "$demo/first.hwpx"`로 확인한 경로를 붙여 넣고 **열기**를 누르세요.
처음 표시된 빈 문서에 입력한 내용이 없다면 저장 여부를 묻는 창에서 **폐기**를 선택합니다.
대각선 두 셀의 배경색을 확인하고 `first.hwp`도 같은 방법으로 열어 보세요.
첫 셀을 클릭해 `rhwp`를 입력한 뒤 **다른 이름으로 저장**으로 새 경로에 저장하고 다시 열면 첫 글자부터 확인할 수 있습니다.

확인을 마치면 **문서 닫기**를 누르고 **문서 연결**이 표시된 뒤 창을 닫으세요.
Linux 가상 화면(Xvfb)에서 저장한 문서를 다시 연 채 창을 바로 닫으면
Flutter가 `check(fUnicode)` 오류로 종료되는 경우가 있었습니다.

## 5. 변경 뒤 확인하기

`bindings/Flutter`에서 실제 라이브러리를 지정해 실행합니다. 두 경로를 생략하면 실제 파일 입출력 검사가 건너뛰어집니다.

```bash
flutter test --no-pub --concurrency=1 \
  --dart-define=RHWP_OWNER_LIBRARY="$owner" \
  --dart-define=RHWP_NATIVE_LIBRARY="$native" \
  test/native_table_cells_integration_test.dart \
  test/native_table_cells_test.dart test/native_editor_view_test.dart
```

[파일 입출력 검사](test/native_table_cells_integration_test.dart)는 실행 취소와 다시 실행을 거친 후 각 형식으로 두 번 저장하고 다시 엽니다.
셀을 쓸 때는 물리 인덱스, 읽어서 대조할 때는 행·열 좌표를 사용합니다.

이 경로의 예제와 참조 편집기는 개발자가 바인딩을 익히기 위한 소스입니다.
Android·iOS 앱의 기기별 지원 확인, 설치 파일 빌드·서명과 스토어 배포는 각 앱 프로젝트에서 관리합니다.
