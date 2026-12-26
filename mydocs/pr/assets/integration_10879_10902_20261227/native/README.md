# #10897·#10898 Native 소비 경로 검증

[호출 결과와 입력·라이브러리 해시](observations.json) · [PDF 획 폭 46건 대조](boundary.tsv)

2026-12-27에 Ubuntu 26.04.1 LTS x86_64, Rust 1.93.1, Python 3.14.4, PySide6 Essentials 6.12.1, Flutter 3.50.4와 Dart 3.14.4에서 확인했다. 기준은 `ca070aaf74a2d591e860f52517308f9d2e35627d`다. 원안은 원 PR 12건을 누적한 트리 `326e51a88c253b5544036a99a9d68b826b18bb73`다. 보정판은 코드 커밋 `62bc65ffcfeef0965bd48e7e816a91d8a6da5834`을 따로 내보내 빌드했다. 세 버전의 소스 폴더를 분리했다. 내보낸 보정판 소스와 원안 대비 변경 파일의 SHA-256, 기능 활성·비활성 라이브러리의 SHA-256은 결과 JSON에 기록했다. 동일한 네 입력은 실행 호스트의 저장소에 있던 파일과 Git에 등록된 파일의 SHA-256을 대조하고 저장소 안에서 같은 상대 경로로 읽었다. 본문·획 경계 대조에 추가한 문서는 메모리에서 생성했다.

[최종 후보와 실행 코드의 비교](impact.json)에서 통합 후보 `6096e6082f93aadc783a1d126e02be64b4176329`와 Ubuntu에서 실행한 `62bc65ffcfeef0965bd48e7e816a91d8a6da5834`의 차이를 확인했다. Native·Flutter 바인딩과 PDF 가져오기 경로, 접근성 조회, 의존성, 실물 입력은 같았다. 이후의 제품 변경은 HWP5 중첩 표, HWPX에서 세로 오프셋이 양수인 표의 첫 조각, WMF 고정폭 기록·인쇄에 국한된다. 신청서 표 네 개의 저장 세로 오프셋은 모두 0이다. 빈 문서·긴 문단에는 중첩 표가 없고 신청서 HWPX는 표 네 개를 모두 글자처럼 취급하며 그림 데이터가 없다. PDF 열기 시험은 WMF 인쇄를 호출하지 않는다. 이 범위에만 Ubuntu 결과를 재사용했다.

## #10897 · PDF 열기

- 기준에서 `의견제출서(양식)-hwp-2020.pdf`는 `PDF_TEXT_UNSUPPORTED`로 거절됐고 표 PDF는 3쪽이었다. 첫 기준 실행에서 표 열기 대기가 60초를 넘어, 동일 라이브러리로 대기 한도만 300초로 늘리고 두 파일의 결과를 재확인했다. 파일명의 연도와 무관하게 두 파일은 조회한 제작 정보가 Hwp 2022인 기존 가져오기 입력이다. HWP 시각 점수의 기준으로 쓰지 않았다.
- 원안과 보정판에서 Python이 C API `workerOpen`을 호출했다. 두 파일 모두 방법을 생략하거나 `fidelity`·`editable`을 지정했을 때 각 1쪽·3쪽으로 열리고 열자마자 수정된 것으로 표시되지 않았다. 메모리에서 두 쪽에 각각 `Draft`로 시작하는 12줄을 넣었다. 본문 검색은 위치 보존에서 0건, 본문 편집에서 24건이었고 24건 모두 편집 가능한 결과였다.
- 열린 신청서 HWPX를 교체할 때 HWPX에 PDF 처리 명시, 깨진 PDF, 없는 방법 `reflow`, 빈 입력은 모두 거절되고 `info` 응답이 유지됐다. 표 PDF로 정상 교체한 경우 문서 ID가 바뀌었다. `--no-default-features`에서는 지원 방식 목록이 비고 명시한 두 PDF 요청은 `unsupported`로 끝났으며 HWPX는 열렸다.
- 합성 PDF는 `2 Tr`, 한 번의 직교 좌표 변환과 한 줄의 `Stroke`만 사용했다. [비교표](boundary.tsv)의 기대값은 ASCII로 입력한 두 배율 차이의 절댓값에 사용자 공간의 선 폭을 곱한 결과가 0.001pt 이하인지 십진수로 계산했다. 23쌍 각각 두 방식으로 열었다. 원안은 42건이 기대와 일치했다. 1·1.001을 양 방향으로 배치한 4건만 거절됐으며, 같은 간격의 0.999·1은 열렸다. 보정판은 수용 26건, 초과 거절 20건이 모두 기대와 일치했다. 잘못된 입력을 허용하도록 바뀐 경우는 이 검증 집합에서 없었다.

## #10898 · 읽기 범위와 사용자 입력

| 확인한 경로 | 실측 결과 |
| --- | --- |
| Native의 쪽별 읽기 | `가0000나다라 `부터 `가0599나다라 `까지 공백을 포함해 이어 붙인 문단이다. 기준의 세 쪽은 매번 5,400자를 돌려줘 합계 16,200자였다. 원안과 보정판의 범위는 [0, 2336), [2336, 4672), [4672, 5400)이었으며 이어 붙인 결과가 원문과 같다. 빈 머리말·꼬리말의 누락 경고도 사라졌다. |
| 짧은 요청과 재시도 | 5바이트 한도에서는 첫 3자만 받고 `textComplete=false`와 `textLimit`을 확인했다. `nextNodeOffset=1`은 잘린 문단의 남은 글자가 아니다. 같은 쪽의 요청 한도를 복원하면 첫 조각 전체를 읽는다. |
| Python과 C ABI | Python 계약 14건, 실제 라이브러리 전송 6건. 완료된 응답을 꺼내기 전까지 예약이 남고 수령 뒤 재요청되는 조건을 포함한다. 개별 벡터의 여유 용량 산정은 코드 대조로 확인했다. 프로세스 전체의 메모리 실측은 하지 않았다. |
| Qt 외부 AT-SPI | 같은 Qt 6.12.1에서 기준 어댑터는 외부 조회 중 libshiboken6에서 SIGSEGV가 발생했다. 기준 라이브러리와 새 어댑터 조합은 성공했다. 원안과 보정판도 별도 프로세스에서 UTF-16 668단위와 ‘생년월일’ 두 곳, 글자·문단 조회, 지원하지 않는 인터페이스의 미노출, 125% 확대 뒤 다시 그리기와 정상 종료를 확인했다. |
| Qt 별도 창 | 오프스크린 검사 78건과 실제 렌더·합성 한글 입력·저장·재열기·접근성 글자 위치를 확인했다. |
| Flutter 위젯 | 6건. `f1dd02a3e3` 직전의 읽기 층으로만 되돌린 대조본은 터치 대상에 `RenderCustomPaint`가 남아 실패했다. 원안과 보정판은 터치 통과, 다음 쪽 이동·복귀, 여러 번에 걸친 읽기, 이전 호스트 대응 등을 확인했다. |
| Flutter 실제 연동 | owner와 Native 라이브러리 경로를 모두 제공해 3건이 생략 없이 실행됐다. 읽기 전용 및 편집 보기에서 실제 신청서의 두 표 셀을 확인했다. 세 쪽 문단을 한 번씩 읽어 원문과 대조하고 편집 후 실행 취소도 확인했다. |

Qt에서 `GetApplicationBusAddress` 미구현 경고가 있었고 Flutter 테스트 중 Fontconfig가 기본 캐시에 쓸 수 없다고 보고했다. 외부 Text 응답과 위젯 검사 결과를 각각 확인했다. 이 기록은 글꼴 렌더링 일치율, 실물 OS 입력기, Orca·TalkBack·VoiceOver의 실제 발화, 다른 OS의 접근성 구현을 검증하지 않는다.

## 재현 명령

독립된 빌드 경로에 `LIB`와 `OWNER`를 절대 경로로 둔다. 기능 비활성 빌드는 활성 라이브러리를 덮어쓰지 않도록 다른 경로에 보관한다. 외부 조회에는 Xvfb, D-Bus와 AT-SPI를 읽는 Python 환경이 필요하다.

```sh
cargo build --locked -p rhwp-native-ffi --features native-skia
python3 -B bindings/Native/tests/native_accessibility_contract.py
python3 -B bindings/Native/tests/native_accessibility_smoke.py --library "$LIB"
QT_QPA_PLATFORM=xcb xvfb-run -a dbus-run-session -- python3 -B bindings/Native/tests/native_atspi_smoke.py --library "$LIB" --atspi-python /usr/bin/python3
QT_QPA_PLATFORM=offscreen python3 -B bindings/Native/tests/native_window_smoke.py --library "$LIB" --screenshot "$SCREENSHOT"
cd bindings/Flutter
python3 -B tool/build_dispatcher.py --output "$OWNER"
flutter pub get
flutter test --no-pub --concurrency=1 --reporter expanded test/native_page_semantics_test.dart
flutter test --no-pub --concurrency=1 --reporter expanded --dart-define="RHWP_OWNER_LIBRARY=$OWNER" --dart-define="RHWP_NATIVE_LIBRARY=$LIB" test/native_page_semantics_integration_test.dart
```
