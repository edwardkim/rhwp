# seo-rii 첫 30건 통합 검토

## 대상과 소스

2026-11-29 KST 접수 시 열려 있던 seo-rii의 Ready PR을 번호순으로 정렬해 첫 30건을 선정했다. 각 원 PR에 메인터너 edwardkim의 리뷰 요청을 확인했다. 이 묶음 밖의 Ready 34건과 Draft 6건은 후속 검토 대상으로 남겼다. [접수 계획](seo_rii_20261129_first30_review_plan.md)

기준은 upstream/devel 80d3dc3d3aea10b402c917de73eb306bee9fda6d이다. 번호순 누적 반영, 선행 이력을 가진 13개 tip 반영, WinUI 우선 반영의 세 순서에서 같은 소스 트리 773d0b510c08c7815e2185815b196a6cd4bf1948를 얻었다. 원 PR의 head 30개와 고유 기여 커밋 88개를 보존했다. 기준 및 순차 병합 충돌은 0건이다. 최종 재조회에서도 30개 원 head가 모두 같았다. 원 PR의 원격 검사 집계는 성공 28건, #9487 실패 1건, #9515 정책 대기 1건이다.

## 메인터너 보정

- #9487의 Frontend 실패 3개는 암호 열기와 빈 쪽 준비에 관한 기존 순서 가정을 참조했다. 동일 집중 검사에서 기준 11/11, 통합 원본 8/11을 재현했다. be0987cb72에서 잘못된 테스트 가정을 정정해 집중 검사 14건과 실제 오프라인 열기 경로를 통과했다. [원 PR 검토](archives/pr_9487_review.md)
- #9504의 Windows 게시 검증에서 초기 실행 실패 0xC000027B를 재현했다. 분리 전 SDK를 복원한 대조군도 같았다. 같은 빌드의 XAML·PRI를 게시물에 함께 배치하면 HWP와 HWPX가 열렸다. 8b8f40aa07에서 SDK의 게시 리소스를 포함하고, 개발 빌드의 PRI가 게시에 재사용되지 않도록 중간 경로를 분리했다. 빈 중간 경로에서 개발 빌드 → 자체 포함 폴더 게시 → 단일 EXE 게시 → 개발 재빌드를 실행했다. 네 결과에서 모두 Windows가 두 문서를 열었다. [원 PR 검토](archives/pr_9504_review.md) · [Windows App SDK 이슈 #6720](https://github.com/microsoft/WindowsAppSDK/issues/6720)

같은 Native DLL과 게시 옵션으로 비교한 단일 EXE는 SDK 전체 묶음 303,929,819바이트, 분리 구성 237,923,284바이트였다. 분리 구성의 추출 파일에는 OnnxRuntime·DirectML 파일이 없었다. 두 공개 문서 모두 첫 쪽 렌더링 뒤 작업 집합과 private bytes의 중앙값은 소폭 늘었다. 원 문서별 세 번의 측정 요약을 기록했다. PE 아이콘 일곱 크기도 원본 ICO와 바이트 단위로 일치했다. [패키지 비교](archives/pr_9504_review.md) · [아이콘 검토](archives/pr_9508_review.md)

## 로컬 검증

- Rust 전체 회귀 14,307개 통과, 실패 0개, 기존 건너뜀 45개. 최소 글꼴 격리에는 저장소의 공개 글꼴 다섯 파일을 공급했다. Rust 서식·lint, workspace build·Clippy, Native FFI Clippy, Rust 문서 테스트 및 suite manifest 모두 통과했다.
- Studio 전체 테스트 2,841개 통과, 실패 0개, 기존 건너뜀 2개. TypeScript와 오프라인 데스크톱 번들 빌드가 통과했다. fresh 최적화 WASM의 SHA-256은 1973a55fb49be8050810a8c754d886626b9988bcee918562e9b7b011ab08a396이다.
- Chromium 오프라인 브리지에서 HWP를 전송해 열고 HWPX로 저장·재열기했다. 오래된 버전과 순서가 어긋난 조각을 거절했다. 공개 암호 표본은 잘못된 암호 뒤 다시 열렸고, 보호 상태의 암호 없는 Native 내보내기는 거절됐다. 외부 오리진 요청과 서비스 워커는 각각 0개였다.
- Windows 11 x64에서 Native DLL을 새로 빌드했다. 관리 코드·C ABI에서 문단과 표 셀, 글자와 문단 서식, 한글 조합 미리 보기·취소·확정, 찾기·바꾸기·한 번의 실행 취소, 중첩 셀 클립보드와 양 형식 반복 저장, 원본과 복사본 저장·재열기·복구, 미저장 편집을 담은 현재 쪽 PDF를 확인했다. 실제 WinUI에서 첫 쪽 UI Automation, 찾기 2개, 새 문서, 17쪽 중 16쪽까지 스크롤, 한 쪽 맞춤, 제목 표시줄과 최소화·복원을 확인했다.
- Windows 창 재질 픽셀과 물리 키보드의 Windows IME·클립보드 단축키는 별도 계측 범위에서 제외했다. #9491은 Swift 연동 문서의 구조·경로를 검토했다. 변경 범위에 공통 조판, 렌더러 또는 정본 하한 변경이 없다.

## Native Skia 모듈별 결과

Linux x86_64의 최소 글꼴 환경에서 프로젝트 CI의 release-test 설정을 사용했다. 라이브러리와 통합 모듈 21개에서 4,230건이 통과했다. 실패 0건, 기존 건너뜀 12건이다.

| 실행 대상 | 통과 | 건너뜀 |
| --- | ---: | ---: |
| lib | 4,036 | 12 |
| cli_exit_codes_native | 2 | 0 |
| issue_1144_native | 1 | 0 |
| issue_2225_missing_picture_placeholder | 2 | 0 |
| render_p37_direct_pdf_export | 37 | 0 |
| issue_7950_pdf_paint | 4 | 0 |
| issue_2083_hide_fill_page_background | 1 | 0 |
| issue_2292_chart_png_clip | 1 | 0 |
| issue_2293_chart_png_text | 2 | 0 |
| issue_7820_sixel_contract | 7 | 0 |
| issue_8150_kitty_contract | 8 | 0 |
| issue_4961_font_decision_trace | 12 | 0 |
| issue_7902_original_frame_and_content | 7 | 0 |
| issue_8160_hwp2022_paragraph_relations | 3 | 0 |
| native_fractional_glyph_origin | 7 | 0 |
| skia_native_glyph_replay | 25 | 0 |
| issue_8153_opaque_mixed_axis_image_sampling | 2 | 0 |
| issue_8153_print_glyph_geometry | 9 | 0 |
| issue_8153_symbol_fallback | 2 | 0 |
| issue_536_native_region_cache | 39 | 0 |
| skia_region_plan | 10 | 0 |
| skia_host_surface | 13 | 0 |

## 원 PR별 검토

- [#9482](archives/pr_9482_review.md) WinUI 3 데스크톱 HWP/HWPX 편집기 추가
- [#9483](archives/pr_9483_review.md) WinUI 3 페이지 위 문단 편집 추가
- [#9484](archives/pr_9484_review.md) WinUI 3 문서 구조를 UI Automation에 연결
- [#9486](archives/pr_9486_review.md) Studio 오프라인 데스크톱 번들 빌드 추가
- [#9487](archives/pr_9487_review.md) Studio 공통 데스크톱 호스트 브리지 추가
- [#9489](archives/pr_9489_review.md) WinUI Native 원본 저장과 미저장 문서 복구 추가
- [#9490](archives/pr_9490_review.md) WinUI Native Fluent 메뉴 및 Windows 문서 인수 검사 추가
- [#9491](archives/pr_9491_review.md) Swift Native 바인딩으로 AppKit 편집기 연결 절차 문서화
- [#9492](archives/pr_9492_review.md) Native FFI에서 WASM 바인딩 의존성 분리
- [#9493](archives/pr_9493_review.md) WinUI Native 문서 찾기·바꾸기 추가
- [#9494](archives/pr_9494_review.md) Native WinUI 배포에서 WebView2 런타임 자산 제외
- [#9496](archives/pr_9496_review.md) WinUI 네이티브 편집기의 메뉴와 도구 모음에 Acrylic 적용
- [#9497](archives/pr_9497_review.md) WinUI Skia 문서 위 직접 편집과 클립보드 연결
- [#9498](archives/pr_9498_review.md) WinUI Native 글자·문단 서식 도구 모음 추가
- [#9499](archives/pr_9499_review.md) feat(winui): start with a new editable document
- [#9500](archives/pr_9500_review.md) feat(native): support keyboard text editing in table cells
- [#9501](archives/pr_9501_review.md) feat(winui): render a stable continuous document viewport
- [#9502](archives/pr_9502_review.md) fix(winui): preserve IME commits and enable native table keyboard input
- [#9503](archives/pr_9503_review.md) feat(winui): extend the editor into a custom Acrylic title bar
- [#9504](archives/pr_9504_review.md) build(winui): package only the required Windows App SDK components
- [#9505](archives/pr_9505_review.md) perf(winui): avoid a full intermediate page raster copy
- [#9507](archives/pr_9507_review.md) feat(winui): compact Fluent command bar and new document action
- [#9508](archives/pr_9508_review.md) feat(winui): use the rhwp icon for the executable and window
- [#9509](archives/pr_9509_review.md) feat(native): expose formatting at the caret and selection
- [#9510](archives/pr_9510_review.md) fix(winui): stabilize format controls during caret movement
- [#9511](archives/pr_9511_review.md) perf(winui): reduce native input turnaround
- [#9512](archives/pr_9512_review.md) feat(winui): show formatting of the caret and selection
- [#9513](archives/pr_9513_review.md) refine(winui): tighten the command bar spacing
- [#9514](archives/pr_9514_review.md) feat(winui): fit the active sheet to the viewport
- [#9515](archives/pr_9515_review.md) feat(native): replace all editable document matches in one undo step
