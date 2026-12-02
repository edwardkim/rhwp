# RHWP macOS 문서 편집기

Swift 바인딩과 Native Skia를 macOS 창에서 사용하는 방법을 보여 주는 참조 앱입니다.
macOS 전용 앱의 패키징과 사용자 지원은 프로젝트의 [다운스트림 범위](../../ROADMAP.md#다운스트림에서-발전시키는-범위)를 따릅니다.

macOS에서 HWP/HWPX 파일을 열고 쪽을 이동하거나 50~400%로 확대할 수 있습니다.
**파일 → 열기…** 또는 ⌘O를 사용합니다. Finder의 연결 프로그램에서 RHWP를 선택해도 같은 창에서
문서를 엽니다. **문서 닫기**는 열린 문서를 닫습니다.
⌘N으로 빈 문서를 만들 수 있습니다.

트랙패드, 휠, 스크롤 막대로 인접한 쪽을 연속해서 볼 수 있습니다. 쪽 표시는 스크롤과
관성 이동 중에도 바뀝니다. 화면에 보이는 각 쪽을 Retina 배율의 타일로 나누어 그리고,
작은 스크롤에서는 이미 그린 타일을 다시 사용합니다. 편집을 시작하거나 확대할 때 다음
타일이 도착할 때까지 기존 글자와 도형을 같은 문서 좌표에 유지합니다. 트랙패드에서 손가락을
벌리거나 오므리면 손가락 사이 위치를 중심으로 확대·축소합니다.

본문을 입력하면 커서가 있는 줄을 현재 화면 해상도로 먼저 그립니다. 주변 내용은 그대로 보이고,
입력이 잠시 멈추면 새 문서 버전의 전체 타일이 준비되는 순서대로 바뀝니다.

문서를 아래로 스크롤하면 도구 막대가 접히고 오른쪽 위에 현재 쪽과 **도구 표시** 단추가
남습니다. 위로 스크롤하거나 단추 또는 **보기 → 문서 도구 막대 표시**(⌥⌘T)로 도구를
다시 펼칠 수 있습니다. VoiceOver 사용 중에는 도구 막대를 펼쳐 둡니다.

**RHWP → 설정…**(⌘,)에서 시스템 모양을 따르거나 밝은·어두운 테마를 선택합니다.
자동 복구의 사용 여부와 입력을 멈춘 뒤 복구 사본을 저장하는 시간도 변경할 수 있습니다.
설정은 앱을 다시 열 때 복원됩니다.

**파일 → 최근 문서**에는 열거나 저장하는 데 성공한 파일이 최근 순서로 표시됩니다. 앱을 다시
실행한 뒤에도 macOS의 최근 문서 목록에서 다시 열 수 있습니다. 같은 이름인 파일은 폴더로
구분합니다. **목록에서 제거**로 한 항목을 지우거나 **목록 비우기**로 전체 기록을 지울 수
있으며 원본 파일은 보존됩니다.

본문이나 표 셀의 편집 가능한 위치를 클릭하고 글을 입력합니다. 드래그하거나 Shift와 방향키로
선택합니다. 단어는 더블 클릭, 문장은 세 번 클릭으로 선택합니다. 선택한 글자 위에서
보조 클릭하면 **잘라내기·복사·붙여넣기·모두 선택** 메뉴가 열립니다. VoiceOver가 읽는
문단의 선택 범위는 한글과 이모지를 포함해 편집기와 같은 위치를 가리킵니다.
표에서는 Tab과 Shift+Tab으로 같은 표의 셀을 이동합니다. ⌘Z와 ⇧⌘Z는 실행 취소와
다시 실행에 사용합니다. 조합 중 Esc를 누르면 해당 한글 조합이 취소됩니다.

⌘S로 원래 형식의 파일에 저장할 수 있습니다. ⇧⌘S로 새 HWP 또는 HWPX 경로를 선택합니다.
열 때 읽은 원본과 디스크의 현재 파일이 다르면 원본 저장을 거절합니다. 형식을 바꾸는 과정에서
문서 항목 손실이 보고되면 저장 여부를 확인합니다.

⌘F로 본문이나 표 셀의 문자열을 찾고, 이전·다음 결과로 이동하거나 한 건 또는 모두 바꿉니다.
**삽입 → 문자표…**에서 기호나 한글 자모를 고르거나, 문자 하나 또는 `U+1F600` 같은 유니코드 코드로 검색합니다. 삽입하면 현재 본문의 선택 영역을 바꿉니다.
**삽입 → 수식 삽입…**에서는 수식 스크립트를 직접 입력하거나 이름·명령·유니코드 코드로 서식을 검색합니다. **스크립트에 서식 넣기**는 편집 중인 스크립트의 선택 영역에 서식을 넣습니다. 첫 번째 빈 `{}` 안에 커서가 놓입니다. 기존 수식의 **수식 속성**에서도 같은 서식을 사용할 수 있습니다. 마지막 **삽입**을 누르면 본문 커서 위치에 수식이 추가되며, 실행 취소 한 번으로 되돌릴 수 있습니다.

편집 메뉴에서 글자 서식과 문단 정렬을 바꿀 수 있습니다. 표 셀에 커서를 놓고
**편집 → 표 및 개체 → 표 속성…**을 열면 셀 간격, 셀의 안쪽 여백과 표의 바깥 여백(mm), 쪽 경계 나눔 방식과 제목 줄 반복을 바꿀 수 있습니다.
**셀 테두리와 배경…**에서는 시작·끝 행과 열을 1부터 입력합니다. **다음**을 누르면
현재 쪽에 해당하는 셀이 강조되고, 병합 셀까지 확장한 범위와 선택한 셀 수가 표시됩니다.
배경과 위·아래·왼쪽·오른쪽 테두리의 모양·굵기·색을 선택한 뒤 **적용**하면 한 번에 실행 취소할 수 있습니다.
기존 값을 유지할 항목은 그대로 둡니다. 보호된 범위는 읽기 전용입니다. 이 메뉴에는 셀 범위 선택과 서식을 지원하는 Native가 필요합니다.
**표 크기 조절…**에서 고정 격자 표의 너비와 높이를 mm로 지정합니다. 그림 위에서 보조 클릭(또는 Control-클릭)한 뒤 **그림 속성…**을
선택하면 가로세로 비율을 유지한 채 크기를 조절하거나 원본 크기로 복원할 수 있습니다.
가로세로 비율 유지를 끄면 너비와 높이(mm)를 각각 입력할 수 있습니다. 보호된 표는 읽기 전용이며, 변경은 실행 취소와 HWP·HWPX 저장을 지원합니다. **표 및 개체** 메뉴에는 표 삽입과
행·열 편집, 셀 나누기, 그림과 한글 수식 삽입이 있습니다. 표 구조 편집에는 편집 가능한
최상위 표의 셀을 선택합니다. 표·개체와 확장 서식은 해당 기능을 제공하는 Native 라이브러리를
사용합니다.

본문의 사각형, 타원, 선이나 수식 위에서 보조 클릭하면 해당 개체의 속성을 열 수 있습니다.
도형의 너비와 높이(mm), 수식 스크립트와 글자 크기(pt)를 편집합니다. 이 메뉴는 Native가
`editableObjectAt`을 제공할 때 나타납니다. 잠긴 개체와 상대 크기 개체의 값은 읽기 전용입니다.

파일 메뉴에서 현재 쪽이나 전체 문서를 PDF로 내보낼 수 있습니다. ⌘P는 같은 문서 버전에서
만든 PDF를 macOS 인쇄 대화 상자로 보냅니다.

입력이나 편집이 확정된 뒤 잠시 기다리면 자동 복구 사본을 사용자별 앱 데이터 폴더에
저장합니다. 앱이 비정상 종료되면 다음 실행에서 복구 사본의 이름과 저장 시각을 확인하고
열 수 있습니다. 복구한 문서를 처음 저장할 때는 새 경로를 선택합니다.

그림을 보조 클릭하여 **그림 원본 저장…**을 선택하면 문서에 포함된 원본 바이트를 저장할 수 있습니다.
같은 메뉴의 **그림 삭제** 또는 본문 표 셀에서 **편집 → 표 및 개체 → 표 삭제**를 선택하면
현재 위치에서 개체를 삭제합니다. 편집을 시작할 위치가 없는 구역에서도 그림 속성 확인과 원본 저장을 사용할 수 있습니다. 삭제는 실행 취소로 되돌릴 수 있습니다. 이 메뉴에는 해당 명령을 제공하는 Native 라이브러리가 필요합니다.

## 빌드

앱은 macOS 12 이상에서 실행됩니다. 빌드에는 Swift 5.9 이상을 제공하는 Apple 개발 도구가
필요합니다. 저장소 최상위에서 현재 Mac과 같은 아키텍처로 만든 Native Skia 라이브러리를
전달합니다.

```sh
cargo build --locked --release -p rhwp-native-ffi --features native-skia-metal
mkdir -p output
apps/AppKit/build-app.sh /path/to/release/librhwp_native_ffi.dylib output/RHWP.app
open output/RHWP.app
```

기본 문서 창은 Metal 기기와 위 빌드의 Metal/Ganesh presenter를 사용할 수 있을 때
문서 스냅샷을 GPU에서 타일로 그립니다. Native가 제출 완료와 문서 버전을 확인하면
IOSurface 기반 출력 버퍼를 Core Animation에 전달합니다. Native CPU 타일 복사 없이
표시하며, 편집 선택과 한글 조합은 그 위에 표시합니다. Metal 사용이 불가능하면 같은
해상도의 CPU 타일을 사용합니다. 쪽 표시 위에 포인터를 두면 마지막으로 표시된 타일의
기기·제출 번호 또는 CPU 전환 사유를 확인할 수 있습니다.

개발용 .app은 Native 라이브러리와 공식 RHWP 아이콘을 넣어 ad-hoc 서명합니다.
Dock과 Finder에서 RHWP 아이콘으로 표시되며, **RHWP → RHWP 정보**에서 앱 버전과 빌드
번호, 라이선스를 확인할 수 있습니다. 테스트할 두 형식의 파일을
직접 지정하려면 `open -a "$PWD/output/RHWP.app" /path/to/sample.hwpx`를 실행합니다.

## Finder 미리보기와 썸네일

`build-app.sh`는 앱 안에 **RHWP Preview**와 **RHWP Thumbnail** 확장을 함께 넣습니다.
설치한 앱을 한 번 연 뒤 Finder에서 HWP·HWPX 파일을 선택하고 Space를 누르면 PDF
미리보기를 표시합니다. 아이콘 보기와 갤러리에서는 실제 문서의 첫 쪽을 썸네일로 표시합니다.
macOS가 확장 사용 승인을 요청하면 시스템 설정의 확장 관리에서 두 RHWP 확장을 켭니다.

미리보기는 최대 16 MiB 파일에서 앞 12쪽, PDF 8 MiB까지 제공합니다. 썸네일은 첫 쪽의
최대 512×512 픽셀을 요청 크기와 Retina 배율에 맞춥니다. 미리보기 응답은 5초,
썸네일 응답은 2초 안에 준비되지 않으면 오류로 돌려주며, 작업자 정리가 끝날 때까지
같은 프로세스의 새 요청을 받지 않습니다. 원본 문서는 읽기 전용으로 열고 최근 문서나
편집·복구 데이터를 기록하지 않습니다.

기본 빌드는 개발용 ad-hoc 서명을 사용합니다. 배포용 Developer ID가 준비된 환경에서는
`RHWP_CODESIGN_IDENTITY`에 해당 서명 이름을 지정해 앱·라이브러리·두 확장에 같은 서명을
적용할 수 있습니다. 배포용 공증과 실제 Finder의 확장 승인은 Mac에서 확인합니다.

```sh
qlmanage -p /path/to/sample.hwp /path/to/sample.hwpx
qlmanage -t -s 512 -o /tmp /path/to/sample.hwp /path/to/sample.hwpx
```

확장 탐색과 실행 검증에는 macOS와 Apple SDK가 필요합니다. Linux에서 같은 Native 엔진으로
PDF 생성·첫 쪽 래스터·입력 파일 보존을 검사할 수 있습니다.

```sh
RHWP_QUICKLOOK_HWP=/path/to/sample.hwp \
RHWP_QUICKLOOK_HWPX=/path/to/sample.hwpx \
LD_LIBRARY_PATH=/path/to/native-library-dir \
  swift test --package-path apps/AppKit -Xlinker -L -Xlinker /path/to/native-library-dir
```

확장은 Apple의 [데이터 기반 Quick Look 미리보기](https://developer.apple.com/documentation/quicklookui/qlpreviewprovider)와
[썸네일 제공 API](https://developer.apple.com/documentation/quicklookthumbnailing/providing-thumbnails-of-your-custom-file-types)를 사용합니다.

## 확인

Metal을 사용할 수 있는 Mac에서 아래 명령은 앱의 renderer로 HWPX를 GPU에서 그리고,
테스트에서만 출력 버퍼를 읽어 CPU 기준 글자의 위치와 비교합니다. 이 검사에서
CPU 전환은 실패로 기록됩니다.

    RHWP_QUICKLOOK_HWPX="$PWD/samples/issue5599_oracle/3191107_leave_request_form.hwpx" \
    RHWP_REQUIRE_APPKIT_METAL=1 DYLD_LIBRARY_PATH=/path/to/metal-library-dir \
      swift test --package-path apps/AppKit --filter DocumentMetalTests \
        -Xlinker -L -Xlinker /path/to/metal-library-dir

공개 HWP와 HWPX를 열어 첫 쪽을 확인하고, 두 번째 쪽이 있는 문서에서 쪽을 이동합니다.
⌘=, ⌘-, ⌘0으로 배율을 바꾼 뒤 스크롤하여 Retina 배율과 쪽 방향을 확인합니다.
문서를 바꾸거나 닫으면 이전 문서의 픽셀은 제거됩니다. 파일 선택을 취소하거나 내용이 잘못된
파일을 열었을 때는 현재 문서를 다시 볼 수 있습니다.

서로 다른 폴더에 같은 이름의 파일을 열고 앱을 재시작하여 **최근 문서**에서 두 경로를
구별할 수 있는지 확인합니다. 편집 중 다른 최근 문서를 열고 **계속 편집**을 선택하면 현재
문서가 유지되어야 합니다. 한 항목을 제거한 뒤 나머지 문서의 순서를 확인하고, 목록을 비운
뒤에도 Finder에서 원본 파일을 다시 열 수 있는지 확인합니다.

공개 육아기 근로시간 단축 신청서의 본문과 신청인 성명 칸에서 실제 macOS 한국어 입력기를
확인합니다. 한글 조합과 후보창을 Retina 화면에서 확인한 뒤 Esc 취소, 확정, 실행 취소와
다시 실행을 재현합니다. 편집한 문서를 HWP와 HWPX로 각각 저장해 다시 열고 성명 칸과 이웃
칸을 확인합니다. 원본을 외부에서 수정한 뒤에는 저장이 거절되고 편집 중인 내용이 남아야 합니다.

앱을 실행할 수 있는 환경에서 아래 명령으로 Swift worker가 실제 Native 라이브러리를 호출하는
스모크를 실행할 수 있습니다.

```sh
output/RHWP.app/Contents/MacOS/RhwpAppKit --smoke sample.hwp sample.hwpx
output/RHWP.app/Contents/MacOS/RhwpAppKit --editor-smoke samples/issue5599_oracle/3191107_leave_request_form.hwpx
```

Linux에서는 Swift와 Skia 빌드를 사용해 같은 worker 경로를 검사합니다.

```sh
LD_LIBRARY_PATH=/path/to/native-library-dir \
  swift run --package-path apps/AppKit -Xlinker -L -Xlinker /path/to/native-library-dir \
  RhwpAppKit --smoke sample.hwp sample.hwpx

LD_LIBRARY_PATH=/path/to/native-library-dir \
  swift run --package-path apps/AppKit -Xlinker -L -Xlinker /path/to/native-library-dir \
  RhwpAppKit --editor-smoke samples/issue5599_oracle/3191107_leave_request_form.hwpx
```

Linux에서 Swift와 Skia로 HWP·HWPX를 열고 렌더링하는 스모크를 통과했습니다. 편집 스모크는
본문·중첩 표 셀 입력, 한글 조합에 해당하는 편집 명령, 실행 취소·다시 실행, HWP·HWPX 저장 후
재열기, 검색·서식, PDF, 복구 및 현재 쪽의 접근성 데이터를 확인했습니다. 표·그림·수식 삽입
검사는 해당 명령을 제공하는 Native 라이브러리를 로드할 때 실행됩니다. 개발용 `.app` 빌드와
Finder 파일 열기, 실제 한국어 입력기, Retina 화면, VoiceOver, 인쇄 대화 상자의 검증은 Apple
SDK가 있는 Mac에서 진행합니다.
