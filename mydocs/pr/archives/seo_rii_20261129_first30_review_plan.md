# seo-rii #8701 첫 30개 PR 누적 검토

## 대상과 적용 순서

11월 29일 조회한 열린 PR 70건 중 Ready 64건을 번호순으로 정렬해 첫 30건을 선정했다. 원 PR별로 `edwardkim` 리뷰 요청이 존재함을 API로 확인하고, 이어서 원격 head를 고정했다. 레디 상태를 기준으로 제외된 초안은 6건이었다.

메인테이너 일반 경로와 접수·다수 PR·로컬 검증·시각 증적·대형 PR·병합 후속 절차를 적용한다. [검토 절차](../../manual/pr_review_workflow.md) · [로드맵 #8701](https://github.com/edwardkim/rhwp/issues/8701)

검토 브랜치는 `review/integration-8701-seo-rii-first30`이다. 고정 기준은 `80d3dc3d3aea10b402c917de73eb306bee9fda6d`, 원 기여를 포함한 검토 소스는 `cf78431494d23cf2a4d17022107edb7a315432fb`이다. 번호순으로 병합 계산한 결과와 13개 최종 head로 압축해 계산한 결과의 Git tree가 같았다. 원 head 30개가 모두 검토 소스의 조상이며, 고정 기준과의 개별 및 누적 병합은 충돌 없이 완료됐다.

| PR | 변경 범위 | 고정 원본 SHA | 묶음의 선행 head 수 |
| --- | --- | --- | --- |
| [#9482](https://github.com/edwardkim/rhwp/pull/9482) | WinUI 3 데스크톱 HWP/HWPX 편집기 추가 | `dce086bbcaf6b87557439eb4d6ace46dbfddcb42` | 0 |
| [#9483](https://github.com/edwardkim/rhwp/pull/9483) | WinUI 3 페이지 위 문단 편집 추가 | `2ec8a745b1cf99ce3a6f2f94842cda55e3c117e5` | 1 |
| [#9484](https://github.com/edwardkim/rhwp/pull/9484) | WinUI 3 문서 구조를 UI Automation에 연결 | `a7f959f446f49224766fb7aea617858c8eb7644f` | 2 |
| [#9486](https://github.com/edwardkim/rhwp/pull/9486) | Studio 오프라인 데스크톱 번들 빌드 추가 | `67905684bf00333f0d97bcb2d42a3f82cd4878a8` | 0 |
| [#9487](https://github.com/edwardkim/rhwp/pull/9487) | Studio 공통 데스크톱 호스트 브리지 추가 | `f0058141459dc55d45c3756624523e6eec1d16ac` | 0 |
| [#9489](https://github.com/edwardkim/rhwp/pull/9489) | WinUI Native 원본 저장과 미저장 문서 복구 추가 | `3825613b1322b096d7d1c427629185f00e9a4271` | 3 |
| [#9490](https://github.com/edwardkim/rhwp/pull/9490) | WinUI Native Fluent 메뉴 및 Windows 문서 인수 검사 추가 | `62269db708abd39e91c2339779f25f6f5077bfc2` | 4 |
| [#9491](https://github.com/edwardkim/rhwp/pull/9491) | Swift Native 바인딩으로 AppKit 편집기 연결 절차 문서화 | `d5b11fbcaafadfa65ac6b5e02ce3f97e65a408ab` | 0 |
| [#9492](https://github.com/edwardkim/rhwp/pull/9492) | Native FFI에서 WASM 바인딩 의존성 분리 | `4cc3fbd7eaab4aede96b7ce146566c1c46966841` | 0 |
| [#9493](https://github.com/edwardkim/rhwp/pull/9493) | WinUI Native 문서 찾기·바꾸기 추가 | `d46879708d87c446a02a58c7adf3ecccc9b3d106` | 5 |
| [#9494](https://github.com/edwardkim/rhwp/pull/9494) | Native WinUI 배포에서 WebView2 런타임 자산 제외 | `0010b7d3f87ac665b61fdd8d84a16c9ece20091f` | 5 |
| [#9496](https://github.com/edwardkim/rhwp/pull/9496) | WinUI 네이티브 편집기의 메뉴와 도구 모음에 Acrylic 적용 | `f53b3524822256a312b2dbd9957427b4c990f1f6` | 8 |
| [#9497](https://github.com/edwardkim/rhwp/pull/9497) | WinUI Skia 문서 위 직접 편집과 클립보드 연결 | `156c1fbae47c9afbbbe574e678f54d641868751a` | 8 |
| [#9498](https://github.com/edwardkim/rhwp/pull/9498) | WinUI Native 글자·문단 서식 도구 모음 추가 | `2a2247e708730b447a6bcfa7d63458298f4ddee0` | 9 |
| [#9499](https://github.com/edwardkim/rhwp/pull/9499) | feat(winui): start with a new editable document | `9d262a16b1b6e2ff2329a1f1485ccfa6450e0747` | 10 |
| [#9500](https://github.com/edwardkim/rhwp/pull/9500) | feat(native): support keyboard text editing in table cells | `0498a9e570582374b8814e242d7a96db5d1c13df` | 10 |
| [#9501](https://github.com/edwardkim/rhwp/pull/9501) | feat(winui): render a stable continuous document viewport | `38e4ec118eacf79324cfa63160006b344a26c33f` | 10 |
| [#9502](https://github.com/edwardkim/rhwp/pull/9502) | fix(winui): preserve IME commits and enable native table keyboard input | `d17904b300d77954d21150f9a865410c1c14c440` | 10 |
| [#9503](https://github.com/edwardkim/rhwp/pull/9503) | feat(winui): extend the editor into a custom Acrylic title bar | `29d48737d42d554704264a7c31e984e6cef5878a` | 10 |
| [#9504](https://github.com/edwardkim/rhwp/pull/9504) | build(winui): package only the required Windows App SDK components | `6489939e707db66b7fffa9560f0a453e7884a2f4` | 10 |
| [#9505](https://github.com/edwardkim/rhwp/pull/9505) | perf(winui): avoid a full intermediate page raster copy | `a1af9096566d254a1c7397509063de8e5108d888` | 10 |
| [#9507](https://github.com/edwardkim/rhwp/pull/9507) | feat(winui): compact Fluent command bar and new document action | `c1c8e774f0d438e350242c895b977667b18940d7` | 11 |
| [#9508](https://github.com/edwardkim/rhwp/pull/9508) | feat(winui): use the rhwp icon for the executable and window | `4983541a89bb984e73e75ad024c5ba828d8d97a8` | 11 |
| [#9509](https://github.com/edwardkim/rhwp/pull/9509) | feat(native): expose formatting at the caret and selection | `807edb7fbca9c2d3a6260ae7917f884e2901ecd0` | 11 |
| [#9510](https://github.com/edwardkim/rhwp/pull/9510) | fix(winui): stabilize format controls during caret movement | `2f33087aaab72e6170a76b5330da8b8673285bf2` | 13 |
| [#9511](https://github.com/edwardkim/rhwp/pull/9511) | perf(winui): reduce native input turnaround | `b77db9732965e00897c2be4dc690175e8d1ab8b5` | 14 |
| [#9512](https://github.com/edwardkim/rhwp/pull/9512) | feat(winui): show formatting of the caret and selection | `2f7c26659bdc47a8ce3d30248d54a8203055039c` | 15 |
| [#9513](https://github.com/edwardkim/rhwp/pull/9513) | refine(winui): tighten the command bar spacing | `a06ead0a4a4e87048ea52e2acf88af8ae4daea66` | 16 |
| [#9514](https://github.com/edwardkim/rhwp/pull/9514) | feat(winui): fit the active sheet to the viewport | `d1670eb03ae9dafe807fda6362ea29ced1e7cde9` | 16 |
| [#9515](https://github.com/edwardkim/rhwp/pull/9515) | feat(native): replace all editable document matches in one undo step | `93778fea6ccaeda982d59c4e539dad56a0e55cbf` | 12 |

## 검증 계획

- Windows에서 Native DLL과 WinUI EXE를 빌드한다. 공개 HWP·HWPX로 쪽 렌더링, 표 셀 편집, 실제 입력·찾기·서식·저장·재열기·복구·PDF·접근성 경로를 검사한다. 공통 조판 변경은 없으며 WinUI의 표시·좌표·입력 후 문서 출력은 별도로 대조한다.
- Rust에서 Native FFI와 WASM 기능 플래그를 따로 확인한다. ABI·Core·워크스페이스 검사와 필요한 Fresh WASM 빌드 및 Native 대조를 실행한다. Swift #9491은 문서 변경이며 작성 절차를 기존 binding과 대조한다.
- Studio #9486은 오프라인 번들 산출물과 실제 실행을 확인한다. #9487은 desktop host의 저장·취소·교체와 기존 브라우저 열기 계약을 확인한다. 원 CI의 암호 열기 두 검사와 파싱 전 초기화 한 검사가 중단된 이유를 분리한다.
- 각 원 PR의 검증 조건과 정확한 head의 CI를 대조한다. 조사 시점에는 #9487 Frontend가 실패했고 #9515의 정책 판정이 대기 상태였다. 통합 결과와 별도로 최종 상태를 재조회한다.
