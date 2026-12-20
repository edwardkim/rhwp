# PR #10260 리뷰 — 원 수식 글꼴이 없는 환경에서 관계 화살표 표시

## 최종 판정

**메인터너 보정 후 수용 가능**. #10138의 관계 화살표를 원 수식 글꼴 없이도 그린다. 기여자 커밋 `cb537c9447`과 시험 글꼴 보완 `2f020cbae1`을 함께 제출했다. 2026-12-13에 작업지시자가 아래 기존 차이를 보고받은 뒤 원격 제출과 병합을 지시했다. 수용 PR의 최종 커밋에서 CI와 셀프 리뷰를 마치고 최신 `devel`과의 병합 결과를 확인한 뒤 일반 병합했다.

- **Linux 회귀 검사 보완 완료**. 원 PR의 시험 글꼴을 읽는 단계에서 중단된 Native 5건을 포함해 [집중 검사 34건](../assets/pr10260/focused-corrected.tsv)이 모두 통과했다. 메인테이너 보완 커밋 `2f020cbae1`에서 #10138의 Rust 검사에만 Unicode Last Resort 18.000 일반판을 공급했다. [보완 계획](pr_10260_review_impl.md)과 아래 검증 결과를 참조한다.
- **이번 수용 범위**는 동일 환경의 기준과 후보가 점수와 PNG까지 같은 기존 차이에 한한다. 농업직업교육 보고서의 대체 글꼴 조건을 포함한 기존 정본 미달 701행, 목표 문서의 98% 미만 32행, 추가 대조 문서의 기존 인쇄 차이를 기록했다. 정본·글꼴 허용 목록을 유지하고 새 하락, 누락, 검사 실패를 허용하지 않는다. 농업직업교육 보고서의 실제 글꼴 선택과 #505 수식 잘림은 남아 있다.
- [원본 TSV](../assets/pr10260/tsv/README.md)는 [검증 조건](../assets/pr10260/provenance.tsv)의 SHA-256을 대조해 기준과 후보 각각 104개를 보존했다.

## 접수 정보

| 항목 | 검토 기록 |
| --- | --- |
| 원 PR | [#10260](https://github.com/edwardkim/rhwp/pull/10260), johndoekim, 일반 기여자, 대상 `devel` |
| 작성 시점 참고값 | 2026-12-13 20시 30분 KST에 Open, 일반 PR, 병합 가능, CLEAN. 검사 32개 성공·6개 건너뜀. 필수 Build & Test와 CI Impact Policy 성공. 병합 직전 원 PR의 커밋과 필수 검사를 다시 확인했다. |
| 원본 | `johndoekim/rhwp:fix/issue-10138-relation-arrow-fallback`, `cb537c9447dd454e8cff4f65acd6bed17be57ecb` |
| 연결 이슈 | [#10138](https://github.com/edwardkim/rhwp/issues/10138) 참조. [#10215](https://github.com/edwardkim/rhwp/pull/10215)에서 현대 수식의 퍼센트를 처리했고 이번 검토는 두 번째 항목인 관계 화살표를 다룬다. |
| 역할과 절차 | 메인테이너 edwardkim. 미지정 상태에서 본인을 요청한 뒤 다시 확인했다. 일반 검토, 접수·검토 기록, 로컬 검증, 시각 증적, 재작업·예외, 병합 후속 절차를 적용한다. |
| 최초 시각 대조 기준 | 공통 조상 `73ccd52b823934158cb9988a35605fc593a56360` 이후 73개 커밋을 반영한 `4782f3f6ab976071f88e4d034ac9a30566ad713e` |
| 최초 로컬 검증용 병합 | `06f3f36ea115e9245907f1ebc0656d48b0ce0843`, 트리 `584c78f83df57330c166f28fb90fa2efd60266b5`. 두 원본을 부모로 보존했고 `git merge-tree --write-tree` 결과와 같다. 원 PR 커밋과 구분해 검증했다. |

## 메인테이너 보완과 재검증

- `00d16ac68f`에서 [Linux 시험 글꼴 보완 계획](pr_10260_review_impl.md)을 기록한 뒤 `2f020cbae1`에서 [일반판 원본과 공급 기록](../../../tests/fixtures/fonts/last-resort/README.md)을 추가했다. 배포 원본의 SHA-256, 9,592,228바이트 크기와 내장 고지를 대조했다. 18.000의 LICENSE는 저장소의 [OFL 전문](../../../tests/fixtures/fonts/last-resort/OFL.txt)과 바이트 단위로 같다. `cargo package --list -p rhwp`에 두 Last Resort 파일이 모두 빠져 있음을 확인했다.
- [시험 글꼴별 직접 대조](../assets/pr10260/last-resort-comparison.tsv)에서 17.000과 18.000의 HE판은 모두 다섯 문자의 Skia 글리프 번호가 0이었다. 18.000 일반판은 FreeType이 기본으로 선택한 format 12에서 2693·2699·2700·2701·2706을 반환했다. 첫 글꼴이 문자를 제공하는 경우와 제공하지 않는 경우를 모두 검사했다. 기대값과 조건은 그대로다. 제품 글꼴, Chrome 검사의 HE판, 다른 검사에서 쓰는 HE판도 유지했다.
- 첫 일반판 실행은 공용 Cargo 캐시의 `devel` 라이브러리를 사용했다. 의존성 목록에 `relation_arrow_outline.rs`가 없었고 관계 화살표 4건이 실패했다. 후보를 다시 빌드하고 의존성 목록에 해당 소스가 포함된 것을 확인했다. 라이브러리 SHA-256도 최초 후보에서 보존한 `5090dc7ed601314081d68dfeb80f1d470aa6ffe4dd4ea07d2af3093e06f3de1f`와 일치했다. 아래 판정에는 이 빌드만 사용했다.
- 판정 환경은 WSL2 Linux와 [최소 글꼴 5개](../assets/pr10260/minimal-fonts.tsv)다. 일반판으로 macOS를 별도 실행하지 않았다.

| 보완본 검사 | 결과 |
| --- | --- |
| [수식 집중 회귀](../assets/pr10260/focused-corrected.tsv) | 34건 통과. #10138의 Native 5건과 인쇄 SVG 2건 포함 |
| [CI와 같은 Native Skia](../assets/pr10260/native-modules.tsv) | 라이브러리 58건과 통합 모듈 21개의 220건 통과. `skia` 필터에 해당하지 않는 다른 라이브러리 3개의 0건은 집계에서 제외 |
| 전체 `cargo nextest run --locked --cargo-profile release-test --tests --no-fail-fast` | 15,061건 통과, 45건 건너뜀 |
| Rust 등록·서식·lint | suite와 단위 테스트 계층 정책, fmt, 루트와 WASM32 Clippy, workspace 빌드와 모든 target의 Clippy 통과 |
| Chrome Canvas2D | 원 글꼴 공급 여부에 따른 화면 및 인쇄 경로 재실행 통과 |
| [퍼센트 1쪽·수식 카탈로그 66쪽 재출력](../assets/pr10260/visual-replay.tsv) | Native·WASM 각각 원 수식 글꼴 공급·미공급 조건에서 268건의 점수와 양쪽 PNG 해시 일치 |

[수용 PR #10277](https://github.com/edwardkim/rhwp/pull/10277)의 첫 제출 커밋 `cc33b091b0`에서 [공개 글꼴 전수 검사](https://github.com/edwardkim/rhwp/actions/runs/49104879155/job/151052223144)가 일반판 등록 누락을 검출했다. 같은 실패를 로컬에서 재현한 뒤 [글꼴 고지 목록](../../../assets/fonts/licenses/font-notices.json)의 `repositoryOnlyFonts`에 원본 SHA-256, name table의 저작권 문구, OFL 전문과 출처를 연결했다. 기존 항목과 배포용 글꼴 목록, CI 판정 코드는 그대로 유지했다.

Node.js 22.18.0에서 Studio·Chrome·Firefox·VS Code를 다시 빌드했다. 글꼴 계약 8건, 확장 배포 검사 3건, VS Code 개요 검사 6건이 통과했다. 네 배포물의 고지 목록은 원본과 같았으며 일반판 TTF는 포함되지 않았다.

시각 검증에 사용한 제품 코드는 최초 병합본 `06f3f36ea1`과 보완본이 같다. 최초 병합본에서 빌드한 Native와 최적화 WASM을 고정해 위 두 문서를 다시 렌더링했다. 각 문서에서 글꼴 공급 순서와 파일 해시도 대조했다. 아래 전쪽 검증은 최초 빌드에서 측정했으며, 보완 후 104개 조건의 실행 파일 해시 및 양쪽 제품 소스의 동일성을 재확인했다.

## 변경과 검토 범위

원 PR 109개 파일 중 96개가 제출한 시각 증적이다. 제품 코드 9개 파일에 더해 Rust와 Chrome 검사, 계획서, 출처 고지가 바뀐다. 원 PR의 제품 코드 마지막 커밋 `c8529a1a17` 이후 제품 변경이 없는지도 확인했다.

- 한컴 저장 수식에서 `REL`과 `BUILDREL`을 해석한 뒤 [관계 기호 조판](../../../src/renderer/equation/layout/relation_geometry.rs)이 조각의 원점, 기준선, 전진 폭과 몸통 가로 배율을 정한다. 이번 변경은 이 배치와 문서 IR을 유지한다. 읽기·편집·저장, 높이 측정, 쪽 분할·이어받기 로직과 조판 세대 판정은 그대로다.
- [원 글꼴 판정](../../../src/renderer/equation/hancom_glyphs.rs)은 기존 윤곽이 없는 낱 글자에서 첫 글꼴과 그 글리프의 제공 여부를 검사한다. 기존 의미 문자 대체를 먼저 적용하고, HyhwpEQ의 `U+E058`~`U+E05A`가 빠진 경우에만 [세 조각의 윤곽](../../../src/renderer/equation/relation_arrow_outline.rs)을 사용한다. 뒤에 열거된 글꼴에서 같은 사설 코드에 다른 문자를 할당해도 화살표를 대신할 수 없다.
- Native Skia, 인쇄 SVG, Canvas2D는 조판된 위치와 배율을 소비한다. 획 폭이 0이면 채우기만 한다. Canvas의 이전 선 두께와 Skia의 한 픽셀 선이 섞이는 문제를 차단한다. 기존 윤곽 우선순위, HancomEQN, 여러 글자, 알 수 없는 사설 문자, 장식 화살표, 퍼센트를 대조한다.
- 화살촉 세 종류의 경로 명령을 Latin Modern Math 1.959의 기존 파일과 현재 파일에서 각각 추출해 비교했다. [공용 경로](../../../src/renderer/equation/arrow_head_outline.rs) 및 변경 전 장식 화살표와 모두 일치했다. [출처 고지](../../../THIRD_PARTY_LICENSES.md)를 확인했다. HYhwpEQ 1.13에서 직접 읽은 세 조각의 전진은 모두 512/1024이고, 몸통의 잉크 경계는 x 0~511, y 239~279이다. 두 화살촉 폭도 각각 414다. 검증용 글꼴은 포함하지 않는다.
- [원 이슈의 생성 절차](https://github.com/edwardkim/rhwp/issues/10138)로 만든 파일과 저장소의 한컴 저장본을 구분한다. 생성 입력은 코드와 출력 경로 대조에 사용한다. 시각 판정은 수식 명령 카탈로그 59쪽의 229·230번과 같은 저장본의 독립 인쇄 PDF를 사용한다. PDF 제작자 표시는 `Hancom PDF 1.3.0.550`이다. 파일명에 따라 조판 세대를 2024로 선택했으며 PDF 메타데이터만으로 한컴오피스 개별 제품 버전을 확정할 수 없다.

### 최근 기준 브랜치 변경과의 관계

원 커밋은 변경하지 않았다. `89eafca3b6`에서 #10267의 Fuzz 캐시 변경까지 포함한 `6017375164`를 병합했고 캐시와 배포 정책 50건이 통과했다. 뒤이어 #10270으로 추가된 `59737d393f`와의 병합 시뮬레이션은 충돌 없이 통과했고 차이는 검토 기록과 작업 지시서 2개뿐이었다.

공통 조상 이후 최초 검토까지 기준 브랜치의 병합 PR은 #10250, #10257, #10261, #10255다. #10257의 수식 명령 철자·이중 세로선과 괄호 간격을 다룬 파일은 로컬 병합본에서도 `4782f3f6ab`와 같았다. #10147 및 #10149의 집중 회귀가 각각 6건 모두 통과했다. 표·그림 이월과 미주 상태 계산, 후속 문서 게시 순서는 원 PR의 diff에 없다. 보호 문서와 대상 수식의 양쪽 렌더러 출력은 아래의 쪽별 결과로 확인했다.

## 검증 입력과 결과

2026-12-13 KST, WSL2 Linux x86_64, Rust 1.93.1, wasm-pack 0.15.0, Chrome 156.0.8078.47에서 확인했다. 기준과 후보를 각각 `scripts/review_base_tools.py --profile release-test`로 빌드했다. Native는 `native-skia`, WASM은 `release-standard-web` 최적화 빌드다. [입력·기준 PDF 및 제작자](../assets/pr10260/inputs.tsv)와 [대조 조건 및 지문](../assets/pr10260/provenance.tsv)에 파일 SHA-256, 쪽수, 조판 세대, 순서대로 공급한 글꼴 및 실행 파일의 해시를 기록했다. 기존 한컴 데스크톱 Print를 재사용했고 독립 PDF를 새로 만들지 않았다. [기존 입력 82개의 커밋 대조](../assets/pr10260/input-commits.tsv)에서 저장소의 원본·참조 PDF·연결 그림과 세 커밋의 파일 내용이 모두 같았다. 50 MiB보다 큰 `pdf/issue8371/hwp3-sample10-2020.pdf`는 이미 추적 중인 96,185,197바이트 파일을 재사용했다. 새 검토 자산에는 글꼴 파일을 넣지 않았다.

- 원 PR의 `cb537c9447`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49060674654)와 [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/49060674654/job/150911379103), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49060674590), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49060674675), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/49060674782)가 성공했다. 이 결과는 원 PR의 CI 기록이다. 보완 커밋은 로컬에서 전체 Rust 회귀와 Native Skia를 다시 실행했다. 로컬 병합본에 대한 별도 GitHub 실행은 없다. [원 PR 본문 그림 7개](../assets/pr10260/pr-visual-links.tsv)의 URL, 제출 커밋의 PNG, 실제 응답 바이트도 대조했다.
- 보완 전 로컬 병합본에서 suite 및 단위 테스트 계층 정책, `cargo fmt --all -- --check`, `git diff --check`와 변경 문서 링크를 확인했다. 최소 글꼴 환경에서 #10138, #7593, #8927, #10147, #10149의 회귀 모듈 6개를 `release-test`와 `native-skia`로 실행했다. **34건 중 29건 통과, 5건 실패**였다. [검사별 결과](../assets/pr10260/focused.tsv)를 보존했다. 원본 프로그램이 없는 조건, 공개 시험 글꼴이 코드를 가진 조건, 부분 제공, 다른 글꼴의 동일 코드, 두 글자와 기존 의미 문자를 대조한다. 실제 수식 상자와 글리프 메트릭의 관계를 검사한다.
- Chrome에서 [기여자의 Canvas2D 검사](../../../scripts/tests/equation-canvas-source-fallback.browser.mjs)를 두 빌드로 실행했다. 기존 구현은 화면 경로에서 사설 문자 4개를 그려 실패했다. 후보는 화면과 인쇄 모두 통과했다. 추가로 [실제 Canvas 호출과 출력 20건](../assets/pr10260/paint.tsv)을 대조했다. 5개 수식과 화면·인쇄, 글꼴 없음·공급의 조합이다. 원 글꼴이 없을 때 22개 조각을 모두 채움 경로로 그렸다. 나머지 글자와 위치, 선 그리기 횟수가 유지됐고 원 글꼴을 넣은 10건의 PNG도 같았다. Chrome이 그대로 열지 못하는 HYhwpEQ는 저장소의 공급 도구가 만든 cmap 종단 보정·비트맵 제거본으로 로드했다.
- [생성 수식 5개와 CLI 검사 35건](../assets/pr10260/examples.tsv)은 `samples/issue8927/base-a4.hwp`에 기준 CLI의 `edit insert-equation --script`로 수식을 하나씩 넣은 [로컬 검토용 입력](../../../tests/fixtures/issue10138-relation-arrows/README.md)이다. 직접 만든 입력은 렌더링 경로를 진단하는 용도로만 사용했다. Native 2배율에서 왼쪽·오른쪽·양방향 표식이 기존에는 같은 빈 이미지였고, 후보에서 구별된다. 긴 화살표와 위 글자·뒤 글자의 겹침도 해소됐다. 인쇄 SVG의 사설 글자 2·2·3·2·2개가 각각 같은 수의 경로로 바뀌고 기본 PDF에는 해당 화살표가 보인다. Native PNG는 원 글꼴을 넣었을 때 전부 그대로다. CLI 인쇄 SVG와 기본 PDF는 원 글꼴을 공급해도 커버리지를 등록하지 않아 대체 윤곽을 사용한다. 기본 화면용 SVG는 원래의 사설 문자 출력을 유지하며 CanvasKit은 수정 범위 밖이다.

### 보완 전 Linux Native 회귀 실행이 멈춘 지점

보완 전 [공통 글꼴 준비](https://github.com/edwardkim/rhwp/blob/cb537c9447dd454e8cff4f65acd6bed17be57ecb/tests/cases/issue_10138_font_glyph_source_fallback.rs#L381)에서 첫 문자 U+E042를 검사할 때 [409행](https://github.com/edwardkim/rhwp/blob/cb537c9447dd454e8cff4f65acd6bed17be57ecb/tests/cases/issue_10138_font_glyph_source_fallback.rs#L409)의 `assert_ne!`가 실패했다. 5건 모두 첫 검사에서 중단돼 실제 렌더링을 검사하지 못했다. GitHub Native Skia 작업 로그에서 이 모듈 이름은 suite 자동 배정에 한 번만 나타난다. [CI의 실제 Native 명령](../../../.github/workflows/ci.yml#L1690)에 이 모듈을 실행하는 필터는 없다. 전체 회귀의 기본 기능에서는 `#[cfg(feature = "native-skia")]` 블록이 제외된다.

- 기존 커밋 `e8e8177f2c`의 글꼴을 #10215에서 이 검사에 사용했다. [HE판 17.000](../../../tests/fixtures/fonts/last-resort/README.md)의 SHA-256은 `3a936fe2379e9e164a8f9819095cbf53d9305a2d08532d9be5b496f4be45bcde`다. 모듈 이관은 `261cbbe92c`, 병합은 `aa5cfd86f9`다. [당시 macOS 검토](pr_10215_review.md)에서 통과한 조건을 현재 Linux에서 따로 실행했다. 최신 `devel`에서 #10138 모듈 3건 중 1건 통과, 2건 실패였다. 두 빌드에서 모두 시험 글꼴의 문자표를 확인하는 단계에서 실패했다.
- 같은 파일에 `FT_New_Face`와 `FT_Get_Char_Index`를 적용했다. [FreeType의 기본 선택과 명시 선택](../assets/pr10260/fixture-cmap.tsv)에서 기본인 Windows Unicode BMP 문자표(3, 1, format 4)는 비어 있어 U+E042·E058·E059·E05A·F8FF가 모두 0이다. Unicode 문자표(0, 6, format 13)를 직접 선택하면 다섯 개 모두 154다. 이 환경에서 [Skia의 개별 코드 측정](../assets/pr10260/fixture-skia.tsv)도 FreeType과 같았다.
- [독립 대조 결과](../assets/pr10260/fixture-tests.tsv)는 같은 병합본 라이브러리와 바이트 단위로 같은 테스트 소스를 별도 폴더에서 실행한 결과다. 원래 글꼴을 쓰면 2건 통과·5건 실패다. 로컬 사본에서 비어 있는 문자표에 같은 다섯 매핑만 추가하면 7건이 통과했다. 다섯 코드에 삼각형 하나를 연결한 독립 합성 글꼴로 교체해도 7건이 통과했다. 두 실험은 원인을 분리한 진단이며 제출본의 통과 실적에서 제외했다.
- 메인테이너는 추가 대조 후 공식 일반판을 선택했다. 이 검토에 사용한 합성 글꼴은 저장소에 추가하지 않았다.

검사에 사용한 명령은 저장소에서 `node scripts/rust-test-suite-manifest.mjs --prepare` 실행 후 생성된 모듈을 골라 `cargo nextest run --locked --cargo-profile release-test --features native-skia`에 각 `--test`와 `-E 'test(/issue_(10138|10147|10149|7593|8927)_/)'`를 추가한 것이다. Linux의 bwrap에서 사용자 글꼴·Windows 설치 경로를 노출하지 않고 시스템 글꼴 디렉터리를 가렸다. `RHWP_FONT_PATH`를 해제하고 [저장소 공개 글꼴 5개](../assets/pr10260/minimal-fonts.tsv)만 Fontconfig에서 확인했다. nextest 0.9.137은 권장 버전 0.9.140과 다르며 CI 시간 관측용 JUnit 옵션을 무시했다. 실패는 테스트 본문의 글리프 번호 비교에서 발생했다.

## 시각 증적과 남은 차이

원 PR의 11개 입력과 독립 PDF를 제출 커밋, 기준과 후보에서 해시로 대조했다. 154쪽 각각을 원 수식 글꼴이 없는 조건과 HYhwpEQ 1.13·HancomEQN을 공급한 조건에서 비교했다. 96 DPI, 색상 경계 보정 전 2px 내용 실루엣 일치율을 소수 둘째 자리로 비교하고 90% 판정에는 정밀값을 사용했다. 카탈로그는 2024, 이외 목표 문서는 2022 조판 세대다. [전체 616행](../assets/pr10260/target.tsv)의 `submitted`는 기여자의 macOS 측정값이다. 기여자의 제출값보다 이 호스트에서 낮은 결과는 226행이다. 2%p를 넘는 차이는 원 글꼴이 없는 카탈로그의 Native 26쪽(97.50% → 95.49%)과 WASM 62쪽(96.13% → 92.22%)이다. 두 쪽 모두 이 호스트에서 최신 기준과 후보가 픽셀까지 일치했다. 호스트 간 차이의 세부 원인은 확정하지 않았다.

| 원 수식 글꼴 | 출력 | 59쪽 기준 → 후보 | 154쪽 최저 | 후보 98% 미만 |
| --- | --- | ---: | ---: | ---: |
| 없음 | Native | 95.66 → 99.30 | 91.52 | 17 |
| 없음 | WASM | 91.83 → 99.52 | 91.72 | 6 |
| 공급 | Native | 99.83 → 99.83 | 91.38 | 4 |
| 공급 | WASM | 99.83 → 99.83 | 91.42 | 5 |

59쪽 두 행만 바뀌었다. 최신 기준 대비 하락과 누락, 2%p 초과 하락은 각각 0건이다. 기여자의 원 글꼴 없는 59쪽은 Native 99.50%, WASM 99.37%였다. 이 호스트의 Native 값은 그보다 0.20%p 낮고 WASM 값은 0.15%p 높다. 같은 WSL 환경에서 비교했을 때 두 출력 모두 개선됐다. 나머지 614행은 점수와 PNG가 모두 같다. 98% 미만인 32행도 기존과 같고 90% 미만인 행은 없다. [카탈로그 59쪽 확대](../assets/pr10260/catalog-59.png)는 왼쪽부터 한컴 Print, 글꼴 없는 기준, 글꼴 없는 후보, 글꼴을 공급한 후보다. 위는 Native, 아래는 WASM이다. [생성 수식 확대](../assets/pr10260/canvas-cases.png)는 왼쪽이 기존 Chrome 화면이고 오른쪽이 후보다.

[Native 검토](../assets/pr10260/candidate-absent-native-equation-command-catalog-059-review.png) · [Native 겹침](../assets/pr10260/candidate-absent-native-equation-command-catalog-059-overlay.png) · [WASM 검토](../assets/pr10260/candidate-absent-wasm-equation-command-catalog-059-review.png) · [WASM 겹침](../assets/pr10260/candidate-absent-wasm-equation-command-catalog-059-overlay.png)

- 기존 [26쪽 행렬](../assets/pr10260/focus-026.png)의 글자 간격과 [62쪽 극한](../assets/pr10260/focus-062.png)의 글자 폭·기준선 차이를 확대해 확인했다. 왼쪽부터 독립 Print, 원 글꼴이 없는 Native, 브라우저 출력이다. 이 두 쪽은 같은 환경에서 변경 전후 PNG가 같다.
- 229번 `REL`은 위·아래 글자 사이 화살표가 복원되고 230번 `BUILDREL`은 위 글자와 화살표가 겹치지 않는다. 한컴에서 곧게 보이는 `def`가 두 빌드에서 모두 기울어져 보인다. 기여자가 보고한 `vec`·`dyad` 고배율 접합부와 56쪽 벤젠 기호 옆 분자식 간격도 별도로 구분한다. 퍼센트 입력의 원인과 회귀는 #10215에서 처리한 항목이다.
- [검토·겹침 그림과 픽셀·잉크 수치](../assets/pr10260/panels.tsv)에 원점·장식 화살표·퍼센트·교육 문서의 대조 위치를 연결했다. [Chrome 글꼴 기록](../assets/pr10260/browser.tsv)의 양쪽 글꼴 요청과 로드된 프로그램을 쪽별로 대조했다. 로드된 프로그램 수와 실제로 선택된 개별 글리프를 구분한다.
- [추가 대조 문서](../assets/pr10260/control.tsv)의 기존 A4 기준으로는 재검토가 필요하다. 수학·과학 시험지는 문서와 용지 크기가 맞는 [한컴 2020 인쇄본 재측정](../assets/pr10260/controls-source-size.tsv)에서 24쪽을 양쪽 렌더러·공급 조건별로 모두 대조했다. 최저는 90.88%이고 두 빌드 출력은 같다. [#505 수식 문서](../assets/pr10260/control-505.png)의 1·3·4쪽은 원래부터 수식 윗부분이 잘린다. [#9444 선행 검토](pr_9444_review.md)에서도 확인한 현상이다. 최저 42.13%이며 두 빌드의 PNG와 점수가 모두 같다. 추가 대조 문서의 이 기존 차이까지 이번 건에 한해 수용했다.

### 정본 보호 문서 24종

[공식 정본](../assets/visual-protected-baseline/final.tsv)과 [5,264행 대조](../assets/pr10260/protected.tsv)는 입력·Print·조판 세대·DPI·출력 방식·쪽 번호로 대응시켰다. 공식 하한·기준·후보를 함께 기록했다. 최신 `devel`과 점수·PNG가 모두 같고 쪽 누락과 2%p 초과 하락은 각각 0건이다. 기존 하한 미달은 Native 458행과 WASM 243행으로 총 701행이다. 이 중 농업직업교육 보고서가 451행, 나머지 23종이 250행이다. [직전 #10255 기록](../assets/turbobit-20261213/protected.tsv)과 비교해도 5,264행의 PNG 해시가 같다. 이 701행은 직전 기록과 미달 대상 및 수치가 같으며 정본에는 이 701행을 통과로 기록하지 않았다.

- [글꼴 공급 차이](../assets/pr10260/supply.tsv)는 순서가 0부터 시작한다. 문서별 허용 해시를 사용한 행과 농업직업교육 보고서 609쪽의 진단용 공급을 구분했다. 후자의 51번 항목 `MG.TTF`(`7a91c5c5…`)는 이번 호스트에서 확보하지 못했다. 두 빌드에 동일한 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)를 공급했다. 선택 진단은 두 렌더러 모두 승인된 `MG.TTF`가 없어 실패했다. [27쪽 머리말과 본문 대조](../assets/pr10260/agri-header.png)는 위부터 독립 Print, Native, WASM이다. Native의 로컬 대체 기록은 두 빌드에서 모두 HY Sinmyeongjo → Haansoft Batang이다. 브라우저에서 공급한 OTF 해시의 적재가 기록된 쪽은 양쪽 모두 0쪽이고, 27쪽의 ‘농’에 대한 Canvas 글꼴 요청은 관측되지 않았다. 이 문자에 해당 OTF가 쓰였다고 단정할 수 없다. 정본 파일과 허용 목록은 바꾸지 않았다.
- `sample10`의 브라우저 출력은 저장소의 `samples/oracle.gif`, `samples/rdb02.gif`, `samples/s1.jpg`를 각각 `--linked-image`로 지정했다. 연결 그림이 빠졌던 31.60%의 1쪽은 원인을 확인한 뒤 그림 3개의 원본 해시를 대조하고 양쪽 763쪽을 새 경로에서 다시 측정했다. 그림 영역을 제외하지 않았다. 작업 중 WSL을 재시작한 뒤 빌드·입력·참조·PNG·쪽별 지문을 재확인했다. 글꼴을 변환할 때 생긴 빈 임시 파일이 섞인 실행은 제외하고 분리한 캐시와 완성된 공급본만 사용했다.

## 수용 PR 병합 결과

[수용 PR #10277](https://github.com/edwardkim/rhwp/pull/10277)에서 edwardkim이 최종 제출 커밋 `54e745f7c27160cb280800eef2652fbf0824131c`을 셀프 리뷰했다. 원 PR의 커밋 6개를 보존해 2026-12-13 21시 59분 KST에 [dfeda63443](https://github.com/edwardkim/rhwp/commit/dfeda6344305081d11443962123c58e2185449e1)으로 일반 병합했다. 원 PR도 GitHub에서 병합 상태다.

- [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/49109228531), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49109228436), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49109228193), [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/49112368864)가 성공했다. GitHub 검사 34건이 성공했고 조건에 따라 6건을 건너뛰었다.
- 최신 기준 `59737d393f`과의 로컬 시험 병합, GitHub 시험 병합, 실제 병합 트리가 모두 `d30be01c45d9ee837a11d1d2c65b99a54ecf8eab`였다.
- [실행 시간 자료 게시 로그](https://github.com/edwardkim/rhwp/actions/runs/49112559782/job/151075502452)에서 `published: true`와 병합 SHA가 일치하는 `sourceMergeSha`를 확인했다. [자료 커밋 7e25aa9095](https://github.com/edwardkim/rhwp/commit/7e25aa9095460970173956fcd613f00865e9b3ab) 게시 후 운영 기록을 반영한다.

### 종료 댓글에 사용할 비교 근거

원 수식 글꼴을 공급하지 않은 메인테이너 검증본의 [쪽별 측정](../assets/pr10260/panels.tsv)이다. [Visual Sweep 가이드](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 실루엣은 2px 이내에서 비교했다. pixel match는 페이지 전체, visual_accuracy_proxy_percent는 잉크가 있는 영역의 자동 비교 보조값이다. 이 값만으로 판정하지 않고 글자의 겹침과 화살촉의 방향을 확대해 확인했다.

| 문서 | 쪽 | 출력 | 90% 미만 / 전체 | 실루엣 raw | pixel match | visual_accuracy_proxy_percent |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 현대 수식 퍼센트 | 1 | Native | 0/1 | 100.00% | 99.98934% | 12.84404% |
| 현대 수식 퍼센트 | 1 | WASM | 0/1 | 100.00% | 99.98889% | 13.15789% |
| 수식 카탈로그 | 59 | Native | 0/66 | 99.30% | 99.78392% | 22.79904% |
| 수식 카탈로그 | 59 | WASM | 0/66 | 99.52% | 99.78264% | 22.77807% |

## Merge 후 contributor PR comment 계획

[이슈 #10138](https://github.com/edwardkim/rhwp/issues/10138)은 자동 종료 작업 뒤에도 열려 있었다. 퍼센트와 관계 화살표의 반영 커밋, 독립 인쇄와의 대조, [원 재현 수식](../../../tests/fixtures/issue10138-relation-arrows/right.hwp)의 인쇄 SVG 및 Canvas2D 결과를 게시하고 완료로 닫는다.

[원 PR #10260](https://github.com/edwardkim/rhwp/pull/10260)에는 지정 리뷰어가 기여자에게 감사하는 Comment 리뷰를 남긴다. 원 기여와 시험 환경 보완의 이유, 남아 있는 기존 기울임과 접합부 차이를 구분한다. 병합 SHA에 고정한 [원 기여자 증적](../assets/issue_10138_relation_arrow_fallback/)과 [메인테이너 증적](../assets/pr10260/) 중 카탈로그 59쪽 Native·WASM의 검토 및 겹침 그림을 각각 사용한다. 게시 전에 원본 2개, 인쇄 PDF 2개와 PNG 14개의 응답을 병합 커밋의 파일과 바이트 단위로 대조했다.
