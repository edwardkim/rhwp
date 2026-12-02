# RHWP Linux GTK 4 편집기

HWP/HWPX의 여러 쪽을 세로로 이어서 표시합니다. 터치패드, 휠 또는 스크롤 막대로 이동하면
화면 맨 위에 보이는 쪽 번호가 즉시 바뀝니다. 문서 맨 아래에서는 마지막 쪽을 표시합니다.
아래로 스크롤하면 문서 도구 막대가 접힙니다. 위로 스크롤하거나 오른쪽 위 쪽 번호를 누르거나
F6을 누르면 다시 펼쳐집니다. 창 제목과 파일 메뉴는 계속 사용할 수 있습니다.
Ctrl과 휠, 두 손가락 확대 제스처 또는 확대 버튼으로 50%에서 400%까지 배율을 바꿀 수 있습니다.
툴바의 버튼이나 Page Up·Page Down으로 쪽을 이동합니다. Ctrl+O로 열기, Ctrl+W로 문서 닫기,
Ctrl+Q로 종료, Ctrl++·Ctrl+-·Ctrl+0으로 확대·축소·배율 초기화를 할 수 있습니다.

시작 화면에서 최근 문서 다섯 개를 바로 열 수 있습니다. 파일 메뉴의 **최근 문서…**에서 열거나 저장한 문서 최대 10개의 경로를 최근 순으로 확인하고 다시 열 수 있습니다.
**목록에서 제거**는 선택한 경로의 기록만 지웁니다. 저장하지 않은 새 문서와 자동 복구 사본은
직접 저장한 뒤에 목록에 추가됩니다. 시스템 설정에서 최근 파일 기록을 끄면 목록을 숨기고 새 경로를 추가하지 않습니다.
이 앱의 목록은 사용자 데이터 디렉터리의 `rhwp-gtk/recent-documents.json`에 따로 저장합니다.

**설정…**(Ctrl+,)에서 시스템·밝은·어두운 테마, 문서를 열 때의 배율, 스크롤 시 도구 막대 자동 숨김과
최근 문서 기록 여부를 변경할 수 있습니다. 문서를 열면 설정에서 사용 중인 Skia 렌더러도 확인할 수 있습니다.
설정은 사용자 구성 디렉터리의 `rhwp-gtk/settings.json`에 저장합니다.

파일 메뉴의 **RHWP 정보**를 선택하면 앱 버전, MIT 라이선스, 프로젝트 웹사이트를 확인할 수 있습니다.

문서의 그림을 마우스 오른쪽 버튼으로 누르거나 터치로 길게 누르고 **그림 속성…**을
선택합니다. **가로세로 비율 유지**를 켜면 너비나 높이 중 하나를 바꿀 때 다른 값도
따라 바뀝니다. 비율을 해제하면 두 값을 따로 설정할 수 있습니다. **원본 크기로**는 원본의
두 치수를 복원합니다. **적용**한 뒤 문서를 저장합니다. 잠금 또는 크기 보호가 적용된 그림은 읽기 전용으로 표시합니다.
같은 메뉴의 **그림 원본 저장…**은 문서에 포함된 원본 형식과 바이트를 보존합니다.
**그림 삭제** 또는 본문 표 셀에서 **표 → 표 삭제**를 사용하면 해당 개체를 삭제합니다.
삭제는 **실행 취소**로 되돌릴 수 있습니다. 이 메뉴에는 해당 기능을 제공하는 Native 라이브러리가 필요합니다.

같은 메뉴에서 본문의 사각형·타원·선을 선택하면 **도형 속성…**에서 너비와 높이를 mm로
바꿀 수 있습니다. **수식 속성…**에서는 기존 한글 수식 스크립트와 글자 크기(pt)를 고칩니다.
개체가 잠겨 있거나 크기가 보호되면 속성만 확인할 수 있습니다. 두 메뉴는 `editableObjectAt`을
지원하는 Native 라이브러리에서 해당 개체를 오른쪽 클릭하거나 길게 누르면 표시됩니다.

본문 표의 셀을 클릭하거나 셀 안의 글을 선택하고 **메뉴 → 표 → 표 속성…**을 엽니다.
셀 간격, 셀 안쪽과 표 바깥쪽의 네 방향 여백을 mm로 지정하고, 쪽 경계에서 나누는 방식과
제목 줄 반복을 변경할 수 있습니다. **메뉴 → 표 → 표 크기…**에서 너비와 높이를 mm로
확인합니다. 고정 크기의 규칙적인 격자는 크기를 변경할 수 있고, 보호된 표는 읽기 전용입니다.
변경 사항은 Ctrl+Z로 되돌리거나 Ctrl+S로 HWP·HWPX 문서에 저장할 수 있습니다.

## 문서 편집

Ctrl+N으로 새 문서를 만듭니다. 본문이나 편집할 수 있는 표 셀을 클릭한 뒤 바로 입력합니다.
두 번 클릭하면 단어를 선택합니다. 터치 화면에서 길게 누르면 단어를 선택하고 편집 메뉴를 엽니다.
마우스를 끌거나 Shift와 방향키를 함께 눌러 범위를 선택합니다. Tab과 Shift+Tab은 표 안에서
셀을 이동합니다. GTK 입력기로 한글을 조합하고 Esc로 진행 중인 조합을 취소할 수 있습니다. Ctrl+Z로 실행을 취소하고
Ctrl+Shift+Z 또는 Ctrl+Y로 다시 실행합니다. Ctrl+C·Ctrl+X·Ctrl+V는 일반 텍스트 클립보드를
사용합니다. 본문을 오른쪽 버튼으로 누르거나 메뉴 키 또는 Shift+F10을 누르면 편집 메뉴가 열립니다.
같은 쪽에서 입력하면 입력기에 새 커서 위치를 전달하고 해당 줄의 렌더링을 바로 시작합니다.
기존 화면을 유지하다가 줄 픽셀이 준비되면 글자와 커서를 함께 그리고, 이어서 보이는 영역 전체를 갱신합니다.

Ctrl+S로 열었던 HWP 또는 HWPX에 저장하고 Ctrl+Shift+S로 새 경로와 형식을 고릅니다.
원본이 다른 프로그램에서 바뀌었으면 편집 내용을 유지합니다. 다른 이름으로 저장할 때는
새 이름을 사용하세요. 직렬화에서 콘텐츠 손실이 감지되면 파일을 게시하지 않습니다.
저장 전에는 진행 중인 한글 조합을 확정합니다.

Ctrl+F로 찾기와 결과 이동, Ctrl+H로 바꾸기를 열 수 있습니다. 서식 메뉴에서 굵게, 크기,
문단 정렬을 변경합니다. Native 엔진이 제공하는 기능에 따라 글꼴·글자색·형광펜,
기울임·밑줄·취소선, 표 삽입과 행·열 편집, PNG·JPEG 그림 및 수식 삽입도 사용할 수 있습니다.
PDF 내보내기 메뉴는 현재 쪽이나 전체 문서를 저장합니다. Ctrl+P는 시스템 인쇄 창에서
전체 쪽이나 현재 쪽을 프린터로 보냅니다.

수정한 문서는 한글 조합이 끝난 상태에서 15초마다 필요할 때 자동 복구 사본을 갱신합니다.
빈 창으로 시작할 때 지난 실행의 사본이 있으면 복구 창을 엽니다. 파일 메뉴의 복구 문서 열기
또는 Ctrl+Shift+R로 직접 확인할 수 있습니다. 복구한 문서는 새 경로에 저장합니다.

GTK 접근성 트리에서는 현재 페이지의 본문과 표 셀 텍스트를 읽을 수 있습니다. 문서가 표시된 뒤
해당 페이지의 텍스트를 갱신합니다.

## 빌드와 실행

시스템에 GTK 4 개발 패키지, `pkg-config`, GLib의 `glib-compile-resources`가 필요합니다. Debian 및 Ubuntu에서 GTK 개발 패키지
이름은 `libgtk-4-dev`입니다. 편집기는 별도 Cargo 워크스페이스에서 빌드하므로 다른 rhwp 구성 요소의
빌드에 GTK가 필요하지 않습니다.

저장소 루트에서 OpenGL을 포함하는 Native 라이브러리와 GTK 편집기를 빌드합니다.
이미 `native-skia-gl`로 빌드한 라이브러리가 있으면 첫 명령은 생략할 수 있습니다.

```sh
cargo build --locked --release -p rhwp-native-ffi --features native-skia-gl
cargo build --locked --release --manifest-path apps/Gtk/Cargo.toml
```

CPU 전용 빌드는 첫 명령의 기능을 `--features native-skia`로 지정합니다. 편집기는 이 라이브러리에서도
실행됩니다. OpenGL 지원 빌드에서 GTK의 GL 렌더러를 사용할 수 없거나 Native GL 초기화·그리기가 실패하면
CPU 렌더링으로 이어집니다. 문서를 열고 **설정…**의 **문서 렌더러**에서 현재 경로와 장치명을 확인할 수 있습니다.

Rust 빌드 산출물 경로는 `CARGO_TARGET_DIR` 또는 Cargo 설정을 따릅니다. 아래는 Native 빌드가
`target`에, GTK 앱 빌드가 `apps/Gtk/target`에 있는 기본 경로를 사용한 예입니다.

```sh
RHWP_NATIVE_LIBRARY="$PWD/target/release/librhwp_native_ffi.so" \
  apps/Gtk/target/release/rhwp-gtk samples/issue5599_oracle/3191107_leave_request_form.hwpx
```

문서 인수를 생략하면 빈 창에서 시작합니다. Native 라이브러리는 `RHWP_NATIVE_LIBRARY`로
지정하거나 앱 실행 파일 옆에 둘 수 있습니다. 그 외에는 시스템의 공유 라이브러리 검색
경로에서 `librhwp_native_ffi.so`를 찾습니다.

## 파일 관리자에서 열기

`rhwp-gtk`와 `librhwp_native_ffi.so`를 같은 디렉터리에 두고, `rhwp-gtk` 실행 파일 또는
그 심볼릭 링크를 데스크톱 세션의 `PATH`에 둡니다. 함께 제공하는 `kr.rhwp.GtkViewer.desktop`을
`${XDG_DATA_HOME:-$HOME/.local/share}/applications/`에, `kr.rhwp.GtkViewer.xml`을 그 데이터
경로 아래의 `mime/packages/`에 복사합니다. `update-mime-database`를 데이터 경로의 `mime/`에
실행한 다음 파일 관리자의 **다른 앱으로 열기**에 RHWP가 표시되는지 확인합니다.
시스템에 `update-desktop-database`가 있다면 같은 데이터 경로의 `applications/`에도 실행합니다.

파일 관리자에서 문서 첫 쪽을 썸네일로 보려면 다음 등록 파일도 설치합니다. 썸네일을
만드는 프로세스는 창을 띄우지 않고 문서를 읽습니다. GNOME처럼 썸네일 프로세스를
격리하는 데스크톱에서는 실행 파일과 Native 라이브러리가 샌드박스의 시스템 경로에도
설치되어 있어야 합니다.

```sh
install -Dm644 apps/Gtk/kr.rhwp.GtkViewer.thumbnailer \
  "${XDG_DATA_HOME:-$HOME/.local/share}/thumbnailers/kr.rhwp.GtkViewer.thumbnailer"
```

GNOME 파일에서 문서를 선택하고 **Space**를 눌러 전체 문서를 미리 볼 수 있습니다. GNOME Sushi와
위 MIME 등록이 필요합니다. 저장소 루트에서 다음 파일을 설치하고, 실행 중인 Sushi를 닫은 뒤 다시 엽니다.

```sh
data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
for plugin in rhwp/preview.mjs viewers/rhwp.js plugins-1/rhwp.js; do
  install -Dm644 "apps/Gtk/sushi/$plugin" "$data_home/sushi/$plugin"
done
```

**이전 쪽**, **다음 쪽** 버튼으로 문서를 넘깁니다. Sushi 43–50은 GTK 3 뷰어를, 51의 플러그인
API v1은 GTK 4 뷰어를 사용합니다. 문서당 Native 프로세스 하나가 파일을 한 번 열고 요청한 쪽만
긴 변 1536픽셀로 그립니다. 로컬 파일과 설치된 GIO 공급자가 읽을 수 있는 URI를 지원하며 문서 크기
한도는 128 MiB입니다. 미리보기를 닫으면 진행 중인 요청을 취소하고 프로세스를 종료합니다.

앱 자체에는 공식 RHWP 로고가 포함되어 있습니다. 데스크톱 런처와 파일 관리자에도 같은 로고를
표시하려면 저장소 루트에서 아이콘을 설치합니다.

```sh
data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
for size in 16 32 128 256 512; do
  install -Dm644 "assets/logo/logo-$size.png" \
    "$data_home/icons/hicolor/${size}x${size}/apps/kr.rhwp.GtkViewer.png"
done
touch "$data_home/icons/hicolor"
```

## 렌더링과 확인

Native 라이브러리를 `native-skia-gl` 기능으로 빌드하고 GTK의 OpenGL 렌더러를 사용하면,
문서 worker가 준비한 페이지 스냅샷을 Skia가 OpenGL 프레임버퍼에 그립니다. GDK가 창에 맞춰
데스크톱 OpenGL 또는 OpenGL ES 3.0 이상을 선택하며, GTK는 완성된 텍스처를 공유해 표시합니다.
OpenGL ES 장치에서는 EGL과 GLES 드라이버를 사용합니다. 그래픽 문맥을 만들 수 없거나 Native OpenGL을 사용할 수 없으면
기존 CPU 렌더러가 같은 영역의 픽셀을 생성합니다. `G_MESSAGES_DEBUG=rhwp`로 실행하면
OpenGL 장치와 CPU 경로로 전환한 사유를 확인할 수 있습니다. 한 프레임의 최대 크기는 2048×2048 픽셀입니다. 창의 배율, 확대율, 스크롤이 바뀌면
새로 보이는 쪽과 영역을 요청하고, 새 픽셀이 준비될 때까지 같은 문서의 기존 픽셀을 유지합니다. 다른 파일을 여는 중에 문제가 생기면 이전 문서를 계속 표시합니다.

```sh
cargo test --locked --manifest-path apps/Gtk/Cargo.toml
```

Sushi 플러그인의 쪽 이동·취소와 실제 렌더 픽셀은 위와 같이 실행 파일 및 라이브러리를 설치한 후
GJS를 사용해 확인합니다.

```sh
gjs -m apps/Gtk/tests/sushi-preview.mjs samples/basic/issue2007_nested_cell_pagination_42065.hwp
```

실행 파일을 여러 쪽 HWP로 시작해 첫 쪽과 다음 쪽, 확대 후 스크롤을 확인합니다. Ctrl+O로
HWPX를 열고 같은 동작을 확인합니다. 형식이 잘못된 파일을 열면 기존 문서와 오류 안내가
표시되는지, Ctrl+W 후에는 열린 문서가 표시되지 않는지 확인합니다.

X11의 1×·2× 환경에서 문서를 열고 확대·축소하는 동작을 확인했습니다. X11의 실제 GTK 창에서
IBus 두벌식 조합 중 저장, 실행 취소·다시 실행, HWP·HWPX 재열기, 강제 종료 후 자동 복구,
AT-SPI를 통한 현재 쪽의 중첩 표 텍스트 노출을 검증했습니다. 시스템 인쇄 창에서 현재 쪽과
전체 문서를 각각 PDF 파일로 출력했습니다. Wayland, Orca 음성 출력 및 물리 프린터 검증은
해당 환경에서 별도로 진행합니다.

### 화면 낭독기로 텍스트 선택

파일 메뉴의 **본문 텍스트 읽기** 또는 **F7**로 현재 쪽의 문단과 표 셀을 엽니다. 문단을 고르면 Orca에서 글자를 읽고 범위를 선택할 수 있습니다. 문서에서 선택한 단어와 읽기 창의 선택이 서로 반영됩니다. 읽기 창에서는 원문을 수정하지 않습니다.
