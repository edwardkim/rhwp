# PR #9599 검토 — 모바일 참조 앱과 Flutter 공용 바인딩

## 최종 판정

**머지 보류.** [원 PR #9599](https://github.com/edwardkim/rhwp/pull/9599)의 모바일 앱 전체에는 이 판정을 유지한다. 공용 Flutter 기능은 [#10469](https://github.com/edwardkim/rhwp/pull/10469)에서 부분 수용했다. 2026-12-19에 메인테이너가 기여자에게 반영 범위를 안내하고 원 PR을 추가 병합 없이 종료하기로 결정했다.

## 2026-12-19 종료 결정

- [12월 17일 리뷰](https://github.com/edwardkim/rhwp/pull/9599#pullrequestreview-6390300980) 이후 원 커밋 `76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4`에 변경이 없었다. 대기 중인 개인·팀 리뷰 요청과 미해결 리뷰 대화는 없었다.
- [병합 커밋](https://github.com/edwardkim/rhwp/commit/9385ce95d7c846e8fe751e0957dfdab6d1cda93d)과 `devel` `1ce902cd26`의 `bindings/Flutter` 트리는 `958e7a596c7a4e198a6e88ea4b23da60a15ef2fd`로 일치했다. 비연속 셀 서식, 선택 보호, 키보드 연결과 첫 입력 보완, [시작 안내](../../../bindings/Flutter/GETTING_STARTED.md)와 [첫 표 예제](../../../bindings/Flutter/example/bin/first_table.dart)가 유지됐다. 아래 검사 수치는 12월 17일 검증 결과다.
- [로드맵](../../../ROADMAP.md#업스트림과-다운스트림의-경계)에 따라 `apps/Mobile`의 Android·iOS 앱과 빌드·서명·배포는 다운스트림에서 맡는다. 표 구조 편집과 문서 내보내기 등 새 공용 기능은 Native의 지원 여부, 실제 명령과 Flutter 연동 검사를 갖춘 별도 제안으로 검토한다.
- 원 PR을 그대로 합치는 시뮬레이션에서 `native_table_cells.dart`, `native_editor_view_test.dart`, `native_table_cells_test.dart`가 충돌했다. 이미 반영한 기능의 재제출이나 원 PR의 충돌 해소를 기여자에게 요청하지 않는다. [부모 이슈 #8701](https://github.com/edwardkim/rhwp/issues/8701)과 [AppKit PR #9598](https://github.com/edwardkim/rhwp/pull/9598)은 별도로 유지한다.
- [실행 시간 자료](https://github.com/edwardkim/rhwp/actions/runs/50042630496/job/154268956408)의 게시 결과를 다시 확인했다. 종료 기록 반영 직전 `devel`의 `1ce902cd26`은 `mydocs/orders`와 `mydocs/pr`만 바꿔 [자동 갱신 제외 조건](../../../.github/workflows/refresh-nextest-duration.yml#L39-L41)에 해당했다.

## 2026-12-17 병합 및 회신

**공용 바인딩 부분 수용 완료.** [#10469](https://github.com/edwardkim/rhwp/pull/10469)를 [`9385ce95d7`](https://github.com/edwardkim/rhwp/commit/9385ce95d7c846e8fe751e0957dfdab6d1cda93d)로 일반 병합했다. 실제 부모는 `ed4073b2cd`와 `2b66012850`이고 실제 트리는 최신 기준에서 모의 병합한 `376060e77b`와 같다. `seo-rii` 명의의 원 기여 분리 커밋도 이력에 포함됐다.

[원 PR의 리뷰 댓글](https://github.com/edwardkim/rhwp/pull/9599#pullrequestreview-6390300980)은 `76edfa0cf6`에 연결해 게시했고 다시 조회해 본문과 원 커밋이 일치함을 확인했다. 공용 기능의 출처, 첫 입력 보완, [시작 안내](https://github.com/edwardkim/rhwp/blob/9385ce95d7c846e8fe751e0957dfdab6d1cda93d/bindings/Flutter/GETTING_STARTED.md), 모바일 검사 13건의 재현 방법과 후속 제안을 담았다. 회신 당시 원 PR #9599와 부모 이슈 #8701은 열어 두었다. 원 기여자 브랜치를 수정하지 않았다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/50042630496/job/154268956408)에서 `published=true`, `sourceMergeSha=9385ce95d7c846e8fe751e0957dfdab6d1cda93d`, `commitSha=2b711eed4abe56622f5a092a013fe63f30a089d6`을 확인했다.

## 2026-12-17 수용 PR #10469 셀프 리뷰

[Flutter 바인딩 온보딩 수용 PR](https://github.com/edwardkim/rhwp/pull/10469)의 제출 범위는 개발자 안내, 실제 실행 예제, 공용 바인딩과 검사다. #9599 원본 전체를 병합하거나 #8701을 닫는 작업은 포함하지 않았다.

### 제출 기준과 원 기여

- #10464 병합 뒤 `devel`이 `33a27b227f7ef09c0f1fc8d4f860d5320bef4718`로 전진했다. 기존 후보 커밋 4개는 `git range-diff`에서 모두 같은 패치다. GitHub에서도 분리한 커밋의 작성자가 `seo-rii`로 연결됨을 확인했다.
- 원본 `76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4` 중 `bf274cd60c`, `aa2d2617b3`, `d1c3969ea1`, `0b06901b30`의 일부를 [`d32c9fa48a`](https://github.com/edwardkim/rhwp/commit/d32c9fa48a59c1f885c1bbe478605667833818c9)로 반영했다. `48009c5c35`는 예제와 저장 검사, [`e61de3c635`](https://github.com/edwardkim/rhwp/commit/e61de3c635fa45b86561fd157208d7061f012cdb)는 첫 입력 보완이다.
- `1fd481041a`에서 Linux 앱 및 전체 Flutter 검사를 실행했다. [제출 커밋](https://github.com/edwardkim/rhwp/commit/2b660128507bd9dc73c4e47c9ee97688dbcf4316)은 시작 안내에 종료 절차만 추가했다. 정적 분석, 집중 검사 18건 및 문서 링크 4개를 제출본에서 재검증했다. GitHub와 로컬의 병합 예상 트리는 `741592de51298ee8635b970d518ccf3d3f1dc13b`로 같다.

### 새 기준에서 확인한 동작

- Native 릴리스의 SHA-256은 `51738e24c44898c7fb46cfaf0fca8ef0a38262fbe9742b651bf892042de42e81`이다. #10464가 갱신한 대기 방식을 포함해 `workerWait`와 `nonContiguousTableCells`가 모두 활성화됐다. 새 owner 계약 검사 16건과 참조 앱 및 번들 검사 각 13건, Linux 플러그인 검사가 통과했다.
- 물리 인덱스를 요청 전에 복사하고 응답의 문서·리비전·선택 집합을 확인한다. 외접 범위 사이의 선택하지 않은 셀은 건드리지 않는다. Flutter 전체 검사 566건이 통과했다. 실제 HWP·HWPX 각 두 번의 저장·재열기, 기존 파일 덮어쓰기 거부, CPU 픽셀 버퍼 보존과 별도 프로젝트의 패키지 연결도 확인했다.
- `_readIme`에서 포인터 해제 대기가 새 캐럿 반영을 막지 않게 했다. 선행 IME 입력이 있으면 해당 값을 보존한다. 기존 코드와 새 검사를 결합하면 포인터 및 외부 캐럿 두 경로에서 모두 위치 1 대신 0으로 실패했다. 보완 뒤 두 검사 모두 통과했다. Xvfb에서 두 형식의 첫 셀에 `rhwp`를 입력해 HWPX로 저장하면 기준은 `hwp`, 보완본은 `rhwp`였다. 재열기 화면과 본문 XML로 대조했다.
- Linux Xvfb에서 재열기 후 창을 바로 닫을 때 Flutter의 `check(fUnicode)` 오류가 기준과 후보 모두에서 재현됐다. 문서를 먼저 닫으면 후보의 두 형식 모두 정상 종료했다. 기존 오류의 원인은 확정하지 않았고, 시작 안내에 재현 환경과 정상 종료 순서를 명시했다.
- 원 PR 전체와 최신 기준의 합성 트리 `057bf17963cd5429a7d24253e349209223ebbdd6`에서 모바일 위젯 검사 45건 통과, 18건 건너뜀, 13건 실패를 다시 확인했다. 아래의 여섯 검사 파일과 일치한다. 공용 바인딩의 검사 수와 구분하며 모바일 실기기 결과로 해석하지 않는다.

### CI와 최종 병합 전 판정

[전체 CI](https://github.com/edwardkim/rhwp/actions/runs/50037319212)와 필수 `Build & Test`, [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50037319077) 4개 언어 및 GitHub 보안 검사, [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50037319074), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50037319073)가 통과했다. [초기 권고용 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/50037318829)은 `startup_failure`로 작업을 생성하지 못했다. 제출 커밋의 [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50042259651)는 Full 모드에서 성공했다. 초기 실행은 재실행하지 않았다.

검사 중 #10468이 병합됐다. PR에 표시된 검사 기준은 `33a27b227f`였다. 최신 원격 `ed4073b2cd188abaa9ef87edeceb61fdfe2e246d`와 제출본의 로컬 병합 트리는 `376060e77b861f983d1cc95e7a85c69b69c735ec`이다. 양쪽에서 각각 비교한 전체 바이너리 패치의 SHA-256은 병합 전후 동일하다. 두 트리에서 Flutter 하위 트리는 `958e7a596c7a4e198a6e88ea4b23da60a15ef2fd`로 일치한다. 새 기준에 원 기여와 보완을 바꾸지 않고 병합할 수 있다. 이 비교를 새 기준의 CI 재실행으로 집계하지 않는다.

**판정** · #10469는 공용 바인딩과 온보딩 범위로 수용한다. 기여자와 메인테이너 커밋을 보존하는 일반 병합을 사용한다. #9599의 나머지 모바일 구현은 별도로 유지한다.

## 2026-12-17 공용 바인딩 온보딩 보완 결과

보정 후 수용 가능하다고 판단했다. 이 판정은 [분리 계획](pr_9599_review_impl.md)에 따른 Flutter 공용 바인딩과 개발자용 예제에 한정한다. 원 PR은 열린 상태로 유지했다. Android·iOS 앱의 미지원 기능, 기기별 검증, 서명과 배포는 이번 작업에 포함하지 않았다.

- 기준은 `upstream/devel`의 `f585f7f4fae0d212b25858671fc8475d0bb698b9`이다. 로컬 `review/pr-9599-flutter-onboarding`의 `9c26f9f8b0ddbf52cf066c390a7ccdfa9ee19a50`을 이 기준과 병합 시뮬레이션했다. 결과 트리 `25eebbdedebb16af4ecf505c0b12a3355d83d5bf`는 검증한 후보와 같다.
- `bc600e4833`은 원 기여자의 비연속 셀 서식, 선택 보호와 키보드 연결을 분리했다. `3fab20bb81`은 실행 예제와 실제 파일 검사를 추가했다. `3ebc64a032`는 클릭 뒤 첫 글자 누락을 수정했고 `9c26f9f8b0`은 시작 안내를 연결했다. Rust 엔진, 조판, Native ABI 및 배포 워크플로 변경은 없다.
- 후보의 `bindings/Flutter/GETTING_STARTED.md`에서 `example/bin/first_table.dart` 실행을 안내한다. HWP·HWPX 각각에서 대각선 두 셀은 연보라색, 나머지 두 셀은 흰색으로 다시 열렸다. 같은 이름에 저장을 시도하면 예제가 거부하고 기존 파일의 SHA-256이 유지됐다. 실행 취소·다시 실행과 형식별 두 차례 저장 검사는 입력에 쓴 셀 인덱스와 별개로 행·열 좌표에서 색상을 확인했다.
- Linux에서 Flutter 3.47.9와 Dart 3.13.7, 실제 Native와 owner 라이브러리를 사용했다. `flutter analyze --no-pub`에 지적 사항이 없고, Flutter 전체 검사 566건이 통과했다. 안내서의 집중 검사 18건은 이 합계에 포함한다. 한글 입력은 Native 연동 자동 검사에서 확인했다.
- Linux CPU 릴리스 참조 앱에서 두 형식을 각각 열고 첫 셀을 클릭해 `rhwp`를 입력했다. 두 결과를 서로 다른 HWPX로 저장해 화면에서 다시 열고, 각각의 `Contents/section0.xml`에서도 네 글자를 확인했다. Xvfb 환경에서 키 입력을 재현했으며 모바일 실기기와 운영체제 한글 IME의 직접 입력은 미검증이다.

### 시작 안내 재실행

- 기준 커밋에서 `native-skia`로 다시 빌드한 `librhwp_native_ffi.so`의 SHA-256은 `0d55b4bde60c487511f40c606232232ace3b8b51e8aee09c7e39f7e24e52a06c`로 위 참조 앱에 공급한 파일과 일치했다. 새 owner와 연결해 두 형식의 저장과 재열기, HWPX 열기 및 렌더링 버퍼 보존, 안내서의 집중 검사 18건을 다시 확인했다.
- 별도 Flutter 프로젝트의 `pubspec.yaml`에 안내서의 `path: ../rhwp/bindings/Flutter`를 사용했다. 앱의 정적 분석과 공개 API로 두 파일을 다시 여는 검사가 통과했다. 이 검사는 바인딩의 566건과 별개다.
- Flutter 테스트 도구는 이 호스트에서 쓰기 권한이 없는 `/var/cache/fontconfig`를 캐시 디렉터리로 지정해 경고가 발생했다. 시스템 권한은 변경하지 않았다. 참조 앱에서 같은 경고는 없었다.

## 2026-12-17 재검토

| 항목 | 확인 결과 |
| --- | --- |
| 원 PR | [#9599](https://github.com/edwardkim/rhwp/pull/9599) · seo-rii → `devel` · Open, Ready, 리뷰 요청 `edwardkim` · [#8701](https://github.com/edwardkim/rhwp/issues/8701) 참조 |
| 원 head | `76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4` · 12월 11일 검토 이후 동일 |
| 비교 기준 | `upstream/devel` `f585f7f4fae0d212b25858671fc8475d0bb698b9` |
| 병합 시뮬레이션 | `git merge-tree --write-tree` 결과 `ac84fb9517a9c4a2b945c1361377abcba0245b04` · 충돌 없음 · `git diff --check` 통과 |
| 변경 | `apps/Mobile` 96개, `bindings/Flutter` 8개 · Native·ABI·배포 workflow 변경 없음 |
| 원 head 상태 | GitHub에서 병합 가능으로 표시. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48211449448/job/148003307639) 포함 check run 31개 성공, 7개 건너뜀. 별도 [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/48211448043)는 `startup_failure` 유지 |

### 검증 방법과 결과

Linux에서 Flutter 3.47.9와 Dart 3.13.7을 사용했다. 바인딩과 모바일 앱에 같은 Flutter owner와 `devel`의 Native Skia 라이브러리를 연결했다. Native 라이브러리의 SHA-256은 `0d55b4bde60c487511f40c606232232ace3b8b51e8aee09c7e39f7e24e52a06c`다. 각 패키지에서 `flutter analyze --no-pub`과 아래 명령을 실행했다. `OWNER`와 `NATIVE`에는 두 라이브러리의 절대 경로를 지정한다.

```sh
flutter test --no-pub --concurrency=1 --reporter expanded \
  --dart-define=RHWP_OWNER_LIBRARY="$OWNER" \
  --dart-define=RHWP_NATIVE_LIBRARY="$NATIVE"
```

| 대상 | 정적 분석 | Flutter 검사 |
| --- | --- | --- |
| 기준 Flutter 바인딩 | 통과 | 557건 통과 |
| 원 PR 병합 트리의 바인딩 | 통과 | 563건 통과 |
| 원 PR의 모바일 앱 | 통과 | 45건 통과, 18건 건너뜀, 13건 실패 |
| 공용 6개 파일 분리 실험 | 통과 | 562건 통과, 6개 파일 서식 변경 없음 |

모바일 앱은 `flutter pub get --enforce-lockfile`로 의존성을 고정했다. 앱과 공용 코드 345개 파일을 병합 트리의 Git 객체와 대조했다. Android와 iOS는 Flutter의 화면 환경 설정으로만 구분했다. APK, XCFramework, Quick Look 빌드와 기기 실측은 하지 않았다. PR의 변경에 엔진 조판·직렬화·렌더러 수정이 없어 이번 판정에는 Native·WASM 전쪽 인쇄 대조를 사용하지 않았다.

### 모바일 검사 실패 13건

[Android 빌드의 고정 엔진](https://github.com/edwardkim/rhwp/blob/8af67c109409f2af3f4c0f096ad878fdfcfa4722/bindings/Native/src/session.rs#L1236-L1294)은 아래 기능을 선언한다. [iOS 빌드](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/apps/Mobile/tool/build-ios-native.sh#L23-L37)는 현재 체크아웃을 사용한다. 병합 트리와 동일한 Native의 `rhwp_session_capabilities` 응답에서는 아래 키를 찾지 못했다. 고정 엔진은 소스에서 기능 선언을 확인했다.

| 앱 검사 파일 | 건수 | 현재 Native에 연결한 결과 |
| --- | ---: | --- |
| `mobile_page_setup_test.dart` | 4 | 단 설정과 쪽·단 나누기에 필요한 `pageLayoutCommands`가 없다. |
| `mobile_character_slots_test.dart` | 2 | `characterFontLanguageSlots` 검사에서 중단된다. `characterMetricsFormatting`도 없다. |
| `mobile_references_test.dart` | 2 | `insertDocumentReferences` 검사가 실패한다. |
| `mobile_header_footer_test.dart` | 2 | `headerFooterEdit` 검사가 실패한다. |
| `mobile_markup_test.dart` | 2 | `maxDocumentMarkupBytes`와 `documentDocxExport`가 없어 형식 선택 항목을 찾지 못한다. |
| `mobile_insert_palette_test.dart` | 1 | `equationColor`가 없어 수식 색 입력란이 나타나지 않는다. |

모바일 앱에서는 두 플랫폼에서 쓸 엔진의 출처와 지원 기능을 명시하고, 지원 시 실제 동작과 미지원 시 메뉴 숨김을 구분해 검사해야 한다. 현재 결과만으로 기기에서의 성공이나 실패를 단정할 수 없다.

추가로 개체·셀 편집 기능을 켜고 `mobile_object_properties_test.dart`와 `mobile_equation_reedit_integration_test.dart`를 실행했다. 16건이 통과하고 4건을 건너뛰었으며 기존 도형·수식 재편집 4건이 실패했다. 이 선택 검사는 기본 실행과 일부가 겹치므로 집계에 합산하지 않았다.

### 공용 변경 분리 실험

- [비연속 셀 선택](https://github.com/seo-rii/rhwp/commit/bf274cd60c90ede3f5c006bd38ea54cf4c052cb2)과 [요청 인덱스 복사](https://github.com/seo-rii/rhwp/commit/aa2d2617b3f21098609b11b6179693195f5afe71)를 `native_table_cells.dart`와 그 검사에서 분리했다. [현재 Native](https://github.com/edwardkim/rhwp/blob/f585f7f4fae0d212b25858671fc8475d0bb698b9/bindings/Native/src/session.rs#L1147)가 제공하는 `nonContiguousTableCells`를 사용한다. 표 구조 편집은 제외했다.
- `native_editor_controller.dart`와 `native_editor_view.dart`의 키보드 포커스 연결, `native_editor_view_test.dart`의 캐럿 위치 확인, `native_document_test.dart`의 선택 없음 및 조합 중 명령 거부 검사를 포함했다. 기존 선택 보호 구현은 `034b28c026`에서 이미 반영됐다.
- 앱 상대 경로가 있는 안내문과 `native_document.dart`의 내보내기·머리말·꼬리말·도형·그림 명령 추가는 제외했다. 이 파일은 [#10444](https://github.com/edwardkim/rhwp/pull/10444)도 수정한다. 분리 실험의 변경은 6개 파일, 추가 310줄·삭제 23줄이다.
- 원 앱에서 `RHWP_TEST_EXPLICIT_CELLS=true`로 `mobile_object_properties_test.dart`의 개별 셀 서식 검사를 별도 실행해 두 화면 설정 모두 통과했다. 분리본에서는 실제 Native로 2×2 표를 만들고 물리 셀 목록 `[3, 0, 3]`을 전달한 직후 호출자 목록을 `[2]`로 바꿨다. 선택된 두 셀에만 배경색을 적용했고 실행 취소와 다시 실행을 확인했다. HWP·HWPX 각각 두 번 저장하고 다시 연 네 결과 모두 행 순서로 `[#bbaacc, #ffffff, #ffffff, #bbaacc]`였다. 이 두 형식의 별도 검사는 562건에 포함하지 않았다.

### 분리 실험 당시의 보류 해제 조건과 회신 계획

공용 변경을 독립적으로 제출하면 원 기여의 출처와 제외 범위를 명시하고, 실제 제출 커밋에서 현행 엔진과 바인딩의 검사 및 필수 CI를 다시 확인한다. 앱과 새 Native 계약은 각각 지원 환경과 실제 연동 근거를 갖춘 뒤 검토한다. 기여자에게는 분리 가능한 기능과 위의 미지원 경로, 재검증 방법을 안내한다. 부모 이슈 #8701의 종료를 요청하지 않는다.

## 2026-12-11 선행 검토

### 검토 대상

| 항목 | 2026-12-11 KST 조회 |
| --- | --- |
| 원 PR | [#9599](https://github.com/edwardkim/rhwp/pull/9599) · seo-rii · Open · 리뷰 요청 `edwardkim` |
| 검토 head | `76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4` |
| 최신 devel | `eff4f9b5ee5b58f423649dd866a2682d7ddcf11f` |
| 병합 시뮬레이션 | 충돌 0건 · 병합 예상 트리 `3bdd6f037d08f1a6e1add8d610a6d6310ef756c9` |
| devel 대비 변경 | `apps/Mobile` 96개, `bindings/Flutter` 8개 · 추가 19,202줄·삭제 23줄 |

[선행 검토](#2026-12-04-최초-검토)는 `2193fa5bf9` 상태의 대조다. 이번에는 최신 head의 병합 트리에서 변경 범위를 다시 계산했다.

### 검토 결과

1. **앱을 이전할 때 바인딩 소비 경로도 바꿔야 한다.** 앱은 파일 연결과 Quick Look, APK 및 XCFramework 빌드를 포함하고, Dart 패키지는 `../../bindings/Flutter`를 참조한다. 다운스트림에서 검증한 바인딩 및 엔진 버전을 명시적으로 가져오도록 전환하고 스토어 게시·서명은 그 프로젝트에서 관리한다. 공용 Android 문서의 `apps/Mobile` 상대 링크도 해당 프로젝트 안내로 바꾼다. 이번 병합 예상 트리의 공식 배포 워크플로 변경은 0개였다. [앱 패키지](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/apps/Mobile/pubspec.yaml#L10-L15) · [Android·iOS 빌드](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/apps/Mobile/README.md#L124-L193) · [공용 Android 문서](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/bindings/Flutter/ANDROID_GPU_QUALIFICATION.md#L8-L18)
2. **기본 빌드의 엔진 선택에 따라 Android와 iOS 기능이 달라진다.** Android의 고정 엔진 `8af67c1094`에는 문서 HTML·Word 내보내기와 표 구조 편집을 광고하는 capability가 있다. iOS 스크립트는 현재 체크아웃의 `rhwp-native-ffi`를 빌드한다. 원 head와 최신 devel 병합 트리의 Native에는 `maxDocumentMarkupBytes`, `documentDocxExport`, `tableGridEditing`이 없어 해당 iOS 빌드에서는 앱의 조건 검사에 따라 내보내기 메뉴와 표 구조 편집 동작이 제공되지 않는다. 이는 소스 대조 결과다. 다운스트림에서 두 플랫폼의 엔진 버전과 지원 기능을 명시하고, 내보내기 및 표 행·열 편집을 실제 연결된 Native 라이브러리로 확인해야 한다. [Android 엔진 고정](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/apps/Mobile/tool/android-native-core.rev) · [고정 엔진 capability](https://github.com/edwardkim/rhwp/blob/8af67c109409f2af3f4c0f096ad878fdfcfa4722/bindings/Native/src/session.rs#L1236-L1264) · [iOS 빌드](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/apps/Mobile/tool/build-ios-native.sh#L23-L36) · [내보내기 메뉴](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/apps/Mobile/lib/main.dart#L1625-L1629) · [표 구조 편집 진입점](https://github.com/seo-rii/rhwp/blob/76edfa0cf679d9ea0642b81d5a33d6d66f1aecc4/apps/Mobile/lib/mobile_object_properties.dart#L129-L146)
3. **공용 바인딩에는 다시 검토할 변경이 있다.** #9597과 #9795의 공용 변경은 각각 #9780과 #9847을 통해 devel에 반영됐다. 최신 #9599에 남은 Flutter 8개 파일에는 문서 내보내기, 표 셀 선택·구조 편집, 공용 키보드 포커스, 머리말·꼬리말과 도형 명령 경로 및 단위 테스트가 포함된다. Native 소스 변경은 0개다. 이미 devel의 Native가 지원하는 비연속 표 셀 선택과, 새 Native 계약이 필요한 내보내기·표 구조 편집을 기능별로 검증하면 앱 코드 없이 각각의 동작을 확인할 수 있다. [#9597 반영](https://github.com/edwardkim/rhwp/pull/9780) · [#9795 반영](https://github.com/edwardkim/rhwp/pull/9847) · [devel의 표 선택 capability](https://github.com/edwardkim/rhwp/blob/eff4f9b5ee5b58f423649dd866a2682d7ddcf11f/bindings/Native/src/session.rs#L1059-L1071)

GTK 참조 앱은 [#10104 검토](pr_10104_review.md)에서 별도로 수용했다. 이번 모바일 범위의 근거는 #9599에 게시된 메인테이너 결정이다.

### 확인 범위

- 최신 devel에서 `git merge-tree --write-tree` 및 병합 트리의 `git diff --check`를 통과했다. Android·iOS 빌드 셸 스크립트와 엔진 준비 Python 스크립트의 문법을 확인했다.
- Android 고정 엔진 SHA를 `edwardkim/rhwp`와 `seo-rii/rhwp`에서 각각 빈 Git 저장소로 가져와 커밋 객체와 capability 소스를 확인했다. 이 결과는 원격 소스 접근까지의 확인이다.
- 원 head의 필수 `Build & Test`를 포함해 Rust·Native Skia·Frontend·CodeQL·Adapter·Proptest와 Print receipt index가 성공했다. 동일 head에 연결된 별도 정책 컨트롤러 실행은 작업이 시작되기 전에 실패한 상태이며 원인은 미확인이다. [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/48211449448) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/48211449146) · [정책 컨트롤러](https://github.com/edwardkim/rhwp/actions/runs/48211448043)
- 필수 CI의 Frontend 작업은 WASM·Studio·확장을 검사한다. Android APK, iOS XCFramework·Quick Look 빌드 및 기기 실행은 미검증이다. 이번 판정은 변경 범위와 소스 계약 대조에 근거하므로 별도 Native·fresh WASM 시각 증적을 생성하지 않았다. [Frontend 작업 단계](https://github.com/edwardkim/rhwp/actions/runs/48211449448/job/147988607193)

## 2026-12-04 최초 검토

**머지 보류.** Android·iOS 앱 구현의 관리 및 배포는 원 PR에 남긴다. 저장소 메인터너는 모바일 앱을 다운스트림 프로젝트에서 관리하고 업스트림에서 공용 엔진·API·ABI·바인딩을 검토하기로 했다. [메인터너 답변](https://github.com/edwardkim/rhwp/pull/9599#issuecomment-7304544644)

### 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9599](https://github.com/edwardkim/rhwp/pull/9599) · seo-rii |
| 검토 head | `2193fa5bf9f2b9ea77c66f3b8662d6ab9052b287` |
| 통합 기준 devel | `bf6a2bea11d27b4758e54f4da51176312b469fca` |
| 접수 상태 | Open · reviewer `jangster77` |

### 공용 변경 대조

같은 devel에서 #9599와 #9795의 각각의 병합 트리를 생성했다. #9599의 병합 트리와 #9795의 병합 트리 사이에 차이가 있는 경로는 `apps/`의 76개 파일이다. 공용 변경은 #9795를 통해 통합 후보에서 검증한다. [#9795 검토](pr_9795_review.md)

| 대상 | 병합 예상 트리 |
| --- | --- |
| #9599 | `013958e468e2aea30ecf07eda2dd089ea1089881` |
| #9795 | `3d9254ba7d4583f3562acd409c52a8e120dc52c9` |

### 후속 논의

Android NDK 패키징, iOS 파일 앱과 Quick Look 연계, 기기별 GPU 프로파일링은 다운스트림 앱에서 이어서 검증한다. 앱 범위의 변경을 승계했다고 댓글에 기록하거나 원 PR을 종료할 근거는 현재 없다.
