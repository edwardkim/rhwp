# PR #9597 검토 — 공용 Native·Flutter 편집과 GPU 바인딩

## 최종 판정

**승인.** 체리픽 후보에서 HWP·HWPX의 개체 편집과 저장, 중첩 표 범위 변경, Flutter의 실제 Native 연결을 재검증했다. 제품 보정 없이 원 PR의 101개 커밋을 적용했다.

[검증 결과](../assets/seo-rii-20261203/validation.json) · [보호 문서 쪽별 비교](../assets/seo-rii-20261203/protected-comparison.tsv) · [원 PR](https://github.com/edwardkim/rhwp/pull/9597)

## 접수와 적용 범위

검토자는 `jangster77`이다. `seo-rii`는 [#9515](https://github.com/edwardkim/rhwp/pull/9515)에서 확인한 기존 기여자다. 원 head `4b6493833a3a57c40bbf903b9a9e70bfda063025`의 [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/46871048790)와 [Canvas Diff](https://github.com/edwardkim/rhwp/actions/runs/46871048967)는 성공했다. 로컬 기준은 `d54705fe79251a355cf583e95783db4f2c39011d`, 제품 후보는 `ec363a097ac3db93912ac9a3457e785c0c85f970`다. 체리픽 결과는 최신 devel과 원 head를 병합한 트리와 일치한다. [원 커밋 목록](../assets/seo-rii-20261203/source-commits.txt)

#9580·#9598·#9599의 공용 변경은 이 후보에 포함된다. GTK·AppKit·모바일 앱 편입은 업스트림 책임 범위와 별도로 판단하는 사안으로 보류한다. [메인테이너 의견](https://github.com/edwardkim/rhwp/pull/9599#issuecomment-7304544644)

## 실제 편집과 출력 검증

| 원 PR의 동작 | 통합 후보에서 확인한 경계 |
| --- | --- |
| 셀 범위 일괄 테두리·채우기 | 세 OS C ABI에서 병합 셀까지 범위를 확장하고 정규화한 양끝으로 갱신한다. 보호 셀과 공유 테두리, 이전 개정의 주소 거절, 취소·다시 실행 및 두 저장 형식의 재열기를 확인했다. |
| 그림 원본 저장과 개체 삭제 | PNG·JPEG 원본과 응답 바이트 상한, 표·그림 삭제와 되돌리기, 잠긴 하위 개체의 보존을 검사했다. |
| 도형·수식 편집 | 실제 ABI에서 화면상의 개체 주소, 축이 0인 선, 보호 조건, HWP·HWPX의 재열기 후 속성을 검사했다. |
| Flutter 입력과 뷰포트 | Flutter 검사 525건, 실제 Native 연결 20건이 통과했다. 제스처·IME·캐럿·쪽 표시의 위젯/Native 계약을 확인했다. |
| 공용 GLES·Metal 연결 | Ubuntu EGL GLES 3.0 실제 재생과 macOS Metal의 BGRA 읽기에서 프레임 계약을 확인했다. Android arm64 owner는 NDK 링크 및 JDK 21의 JNI·Surface 테스트 3건으로 확인했다. 원 PR의 Android 앱 실측은 참고 자료이며 이 검토의 iOS 실기기 성능은 미측정이다. |

전체 Rust 회귀 14,407건이 통과했다. 제외 45건은 기존 목록이다. 승인된 글꼴 fixture를 명시적으로 허용해 Mac의 추가 로컬 글꼴을 제한했다. 4232개의 Native Skia 라이브러리·통합 검사, Rust 포맷·매니페스트·테스트 분류, Ubuntu의 Native·WASM Clippy와 전체 타깃 Clippy 및 워크스페이스 빌드가 성공했다.

기본 macOS 임시 경로의 `/var` 별칭 때문에 실패한 Flutter 테스트 4건은 devel에서 동일하게 재현됐다. 시험 작업에 실제 임시 경로를 지정해 다시 실행했다. macOS 27.2의 Metal 검사 도구는 기존 SDK API 경고를 기록하고, 합성 프레임의 픽셀과 JSON을 읽는 로컬 probe 한도를 256 KiB로 조정했다. 동작 검사의 픽셀·소유권 조건을 유지했다.

PDF 가져오기 Skia 묶음은 최초 병렬 실행에서 간헐적으로 실패했다. CLI 바이너리만 바꿔 같은 검사와 글꼴 격리에서 병렬로 각각 18회 실행하자 동일한 글자 보존 검사가 devel에서 1회, 후보에서 2회 실패했다. 네 원래 검사를 직렬로 실행한 후보 10회는 모두 통과했다. PDF 가져오기 코드는 이번 변경 범위와 겹치지 않는다. 검사나 기대값을 수정하지 않았다.

## 보호 문서 전쪽 비교

Native·fresh WASM에서 23종 4,046개 페이지 표시값을 대조했다. 하락·누락은 없었다. 공유 HWP 그림 스트림 읽기의 변경은 실제 PNG 출력을 비교했고, 개체 선택의 역순 탐색은 렌더링 정렬과 별도로 검증했다. 중첩 표 8쪽의 98.35%는 두 출력 경로 모두 기존 보호값과 같다. Print와 겹쳐 보이는 잔여 글자 차이는 병합 전 보호값에도 있었다. [전쪽 TSV](../assets/seo-rii-20261203/protected-comparison.tsv) · [입력·글꼴 해시 검증](../assets/seo-rii-20261203/protected-audit.json)

대표 정상 대조군은 [중첩 표 HWP](../../../samples/basic/issue2007_nested_cell_pagination_42065.hwp)와 [데스크톱 한글 2020 Hancom PDF Print](../../../pdf/review-integration-20261026/issue2007_nested_cell_pagination_42065-2020.pdf)의 8쪽이다. 96 DPI에서 표 테두리와 행 순서, 글자 경계가 기존과 같은 결과인지 확인했다.

| 중첩 표 8쪽 | Native Skia | fresh WASM |
| --- | --- | --- |
| 원본 PNG | [Native](../assets/seo-rii-20261203/nested-native-raw-008.png) | [WASM](../assets/seo-rii-20261203/nested-wasm-raw-008.png) |
| 비교 | ![Native review](../assets/seo-rii-20261203/nested-native-review-008.png) | ![WASM review](../assets/seo-rii-20261203/nested-wasm-review-008.png) |
| 오버레이 | ![Native overlay](../assets/seo-rii-20261203/nested-native-overlay-008.png) | ![WASM overlay](../assets/seo-rii-20261203/nested-wasm-overlay-008.png) |

## Merge 후 contributor PR comment 계획

원 PR에 통합 커밋과 세 OS 검증, 보호 문서 대조 증적을 연결해 종료한다. #8701은 공용 Native와 여러 플랫폼의 후속 작업을 추적하는 이슈로 열린 상태를 유지한다.

원 PR의 기능 검증 결과와 별도로 보호 문서의 대표 대조군인 중첩 표 8쪽 Native review·overlay를 병합 SHA로 고정해 표시한다. 대응한 데스크톱 한글 2020 Hancom PDF Print와 기존 98.35% 보호값을 적고, Native·fresh WASM 전쪽 TSV와 Visual Sweep 절차를 연결한다.
