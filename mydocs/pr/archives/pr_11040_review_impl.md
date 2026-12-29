# Dependabot #11040·#11043 통합 검증

## 기준과 변경 순서

[quick-xml 검토](pr_11040_review.md)와 [libc 검토](pr_11043_review.md)는 각 원 커밋의 결과를 다룬다. 원 PR 두 건의 필수 검사가 실패해 보완한 소스를 하나의 수용 PR로 검증하는 경로를 선택했다.

| 구분 | 커밋 | 내용 |
| --- | --- | --- |
| 기준 | `a124c511325be4b14ee621b1fce71589fdca66c7` | [#11072](https://github.com/edwardkim/rhwp/pull/11072)까지 반영한 `devel` |
| [#11040](https://github.com/edwardkim/rhwp/pull/11040) | `1a698580666bbc992f29cac90cad56a7ecb18017` | 원 커밋을 부모로 보존한 병합 `69e62965d0` |
| [#11043](https://github.com/edwardkim/rhwp/pull/11043) | `d0527acfce6b18a7fa1928d53b1f51b4c1a9650e` | 원 커밋을 부모로 보존한 병합 `8c77231eb8` |
| 메인테이너 보완 | `d4268a7db7` · `72119e90ed` | XML 검사, 게시본과 달라진 암호화 패키지 버전과 이행 안내 |
| 제품 소스 | `3f0c8ad0fd42c681f93013ed593a2fea2683ebde` | 함초롬바탕 원본 커밋 고정, 실제 다운로드 진단. 트리 `22d5faffba6be435b636c4511ef7b9b3a3155c2b` |
| 검사 보완 | `cd6b10c61a` | #4966 교체 이력 검사 한 파일만 변경했다. 위 커밋과 제품 소스가 같다. |

두 원 PR은 `9e96b23e11`에서 분기했다. 기준에는 #11051·#11052·#11060·#11071·#11070·#11072가 추가됐다. 이전 표 저장과 조판 수정은 Rust 회귀에서, VS Code와 확장 의존성은 설치 및 실제 배포 빌드에서 다시 검증했다. 원 PR 두 건은 각각의 검사 결과를 유지한다. 수용 PR에는 별도로 전체 CI와 최종 정책 감사가 필요하다.

## CanvasKit 실패 대조

동일한 최적화 웹 WASM과 Chromium `1660786`(Chrome `152.0.7946.0`)에서 아래 명령을 실행했다. Docker의 Rust 버전은 1.93.1, wasm-pack은 0.15.2이다. 최적화 후 `pkg/rhwp_bg.wasm`의 SHA-256은 `7e80f2aafedf44504b340667aad509bf095da56b31422c0d51917be5802e8eea`이다.

```sh
python3 scripts/renderer_baseline.py --profiles screen --browser-mode headless \
  --readiness-only --output output/renderer-baseline/canvaskit-final
```

| 실제 요청 조건 | CanvasKit 통과 | 확인한 결과 |
| --- | ---: | --- |
| 고정한 커밋 주소 | 8/8 | 첫 요청은 HTTP 200, `x-jsd-version-type=commit`, 11,613,312바이트였다. 네트워크 요청 이후 브라우저 캐시도 사용했다. |
| 같은 브라우저에서 CDP로 이 글꼴만 이전 주소로 요청 | 8/8 | 응답은 `x-jsd-version=1.0`이었다. 같은 환경의 변경 전후 Canvas2D 8장과 CanvasKit 8장이 모두 RGBA 단위로 같았다. |
| 같은 브라우저에서 CDP로 이 글꼴에만 HTTP 403 응답 | 4/8 | 두 원격 실패와 같은 네 표본이 `canvaskitResourcePreparationFailed`로 Canvas2D를 사용했다. 검사가 종료 코드 1을 반환했다. |

직접 판독한 `font-batang-hancom`의 한글·영문·숫자가 정상 공급과 강제 실패에서 다른 모양으로 표시됐다. 실패를 재현한 표본은 `pua-special-glyphs`, `font-batang-hancom`, `table-core`, `image-crop`이다. 응답 코드와 브라우저의 전송 오류를 함께 봐야 한다. 정상 실행에서도 캐시 응답을 받은 일부 중복 요청이 중단됐지만 다른 요청이 완료됐고 표본 8개에서 모두 CanvasKit이 사용됐다.

첫 로컬 실행에서는 Vite가 CanvasKit 의존성을 최적화하며 페이지를 다시 불러와 캡처가 중단됐다. 의존성 최적화가 끝난 뒤 같은 빌드로 8개를 모두 다시 검사했다. 오류를 주입한 대조 실험은 별도 출력 경로에서 실행했다. CI 코드에 오류 주입이나 재시도는 추가하지 않았다.

### 주소와 로컬 글꼴을 따로 바꾼 대조

[16장별 비교표](../assets/dependabot-11040-11043/readiness-rgba.tsv)의 해시는 PNG를 RGBA로 디코딩한 뒤 계산했다. 나머지 수치는 채널 하나라도 다른 픽셀 수다. `local_pinned`와 `hanbatang_http403`는 Fontconfig에 DejaVu Sans·Serif·Mono와 Liberation 2.1.5를 노출했다. `local_first_url_vs_pinned`는 로컬 기본 글꼴에서 주소만 바꾼 결과다.

- 기본 글꼴에서 #11040과 다른 3장은 Canvas2D의 `paragraph-text-marks` 3,647픽셀, `table-border-style` 89픽셀, `table-core` 28,597픽셀이었다. 두 주소에서 차이가 같았다. 시스템 글꼴만 DejaVu 기본 세 계열로 제한하면 첫 표본 123픽셀만 달랐고, Liberation을 추가하면 16장이 모두 일치했다. 실제 원격 러너의 전체 설치 목록을 단정하지 않는다.
- 같은 환경에서 `HANBatang.woff`에만 403을 반환하면 두 실패 실행과 동일한 4개 표본에서 동일한 전환 사유가 기록됐다. 실패 화면까지 동일한 경우는 16장 중 10장이었다. 응답 없이 전송을 중단해도 같은 4개 검사가 실패했다. 원격 실패의 HTTP 상태나 다른 글꼴의 동시 실패 여부는 알 수 없다.
- 실제 검사에서 처음 내려받은 응답과 캐시 응답을 구분했다. 실패 진단 시에는 브라우저 리포트의 `webfontRequests`에서 표본과 백엔드를 먼저 찾고, `status`, `error`, `fromCache`, `versionType`, `version`을 확인한다. 공개 문서 검사에서 오류가 나면 같은 작업의 `[webfont]` 로그에서 실제 URL과 상태를 확인한다.

## 검증 범위

함초롬바탕 공급은 규칙 원장 → Studio의 Canvas2D 및 CanvasKit 공급 계획 → 실제 요청과 화면, Native 공급 목록 → 캐시와 변환본 → 실제 PNG, VS Code의 웹뷰 글꼴 주소로 이어진다. 정해진 글꼴 프로그램, 별칭 순서, 문서의 레이아웃과 글리프 선택 규칙, 렌더러 전환 기준, 인쇄 기준은 유지했다. 두 의존성 PR에 문서별 조판 변경이나 새 시각 기준은 없다. 검증은 해당 공급 경로와 공개 Render Diff 표본에 집중했다. [정본 24종의 공급 자료](../../verification/protected-font-supply/manifest.json)에는 이번 jsDelivr 주소나 해당 WOFF 파일·변환본의 해시를 사용하는 항목이 없다. 공급 파일과 실제 조판 조건이 바뀌지 않아 정본 24종 전체 검증은 수행하지 않았다. 외부 글꼴은 커밋하지 않았다.

새 커밋 URL은 파일의 판본을 고정한다. 외부 CDN의 가용성은 계속 필요하다. 주소를 키로 쓰는 캐시는 새 URL에서 한 번 내려받아야 한다. 네트워크 실패와 리전 사이의 인과관계는 확인되지 않았다.

## 실제 공급과 공개 문서 검사

- `samples/re-font-batang-hancom.hwp`를 격리한 Native CLI에서 `export-png --json`으로 검사했다. 빈 캐시에서 원본 SHA-256을 확인하고 함초롬바탕이 `HCRBatang`으로 연결됐다. Rust에서 변환한 프로그램은 28,413,328바이트, SHA-256 `24b49246526c86ddd7bf44d3ee88a3cc044f51f51af4e01c29a1e699059981e1`이다. Python 변환본은 별도 경로다.
- `RHWP_WEBFONT_OFFLINE=1`로 다시 그려도 PNG SHA-256은 `5bdabd89eb312c6b3ea4a0f5ee2b13061b1819285580c1b6040441f4f73c6922`로 같았다. 캐시 복사본의 해당 글꼴 원본 해시만 변경하자 재사용을 거부하고 `nativeFontSupply.unavailable`에 기록했다.
- 아래 검사에서는 [공개 문서 목록](../../../scripts/data/contributor_visual_gate.json)의 원본과 각 원본의 한컴 2020·2022 인쇄 PDF를 사용했다. 두 렌더러에 같은 공개 웹폰트를 공급했다. Native CLI의 SHA-256은 `61c8611ff141d25f752055e6950e37d65e5d835c603e4a52b1b79337254a312d`이다.

```sh
python3 scripts/visual_sweep_contributor.py --rhwp-bin "$RHWP_RENDER_DIFF_RHWP_BIN" \
  --wasm-pkg pkg --public-webfonts --out output/render-diff-protected
```

| 원본 | 쪽수 | Native 최저 | WASM 최저 |
| --- | ---: | ---: | ---: |
| re-03-latin-only-hancom.hwp | 1 | 100.00% | 100.00% |
| angle-2400.hwpx | 1 | 100.00% | 100.00% |
| pic-crop-01.hwp | 1 | 99.99756% | 99.99756% |
| shape-group-02.hwp | 1 | 100.00% | 100.00% |

[쪽별 수치와 픽셀 해시](../assets/dependabot-11040-11043/public-render.tsv)는 96 DPI, 2px 내용 실루엣 기준이다. 표에는 `contributor-gate.json`의 원시 최저값을 사용했다. 8건 모두 #11043 최초 실행과 세 성공 실행에 게시된 제품 PNG와 기준 PDF의 래스터 이미지가 각각 동일했고 수치도 같았다. #11043 재실행은 다운로드 실패로 이 8건에 비교할 이미지가 없었다. 영문 표본의 세 줄에서 줄 시작과 끝, 글자 순서를 비교했다. 실루엣 일치율은 인쇄본과 모든 색상 픽셀이 같다는 뜻은 아니다.

## 프런트엔드와 패키지

| 검사 | 관측 결과 |
| --- | --- |
| Node 24.15.0, Studio | 브라우저용 최적화 WASM과 동일한 Rust 산출물로 `wasm-bindgen 0.2.127 --target nodejs`를 생성한 후 `npm --prefix rhwp-studio test` 3,115건 통과, 제외 0건. TypeScript와 Vite 빌드 성공 |
| 실제 선택 동작 | `selection-layout-issue8103.test.mjs`에서 고정된 요청 주소에 동일한 원본 바이트를 공급했다. 10쪽·400문단에서 선택, 편집, 실행 취소와 화면 이동을 확인했다. 앞의 CanvasKit 정상 검사는 실제 CDN에 요청했다. |
| 배포 파일 | Studio, Chrome, Firefox, VS Code 모두 빌드 성공. 결과 파일에서 고정 주소가 각각 8·8·8·11곳이고 이전 주소는 모두 0곳이다. 확장 배포물 3건과 VS Code·글꼴·라이선스 14건 통과 |
| 생성과 로딩 검사 | 글꼴 원장·규칙 71건과 `node scripts/font_rule_projection_gen.mjs check`, 바인딩·편집기 7건, WASM 산출물 7건, 브라우저 글꼴 등록 2건과 Canvas 글꼴 30건 통과 |
| 검증 스크립트 | Python Visual Sweep 294건, Render Diff workflow 20건, 렌더 빌드 캐시 10건, CanvasKit 지원 범위 및 렌더러 계약 통과 |
| 패키지 검사 | 차트 165건, 암호화 2건, crates.io 사전 검사 52건 통과. `scripts/crates_io_source_preflight.py --ref HEAD`에서 소스 15개 통과. 실제 게시 절차는 별도이며 `publish_ready`는 false다. |
| Canvas·PDF | `npm --prefix rhwp-studio run e2e:render-diff:ci` 통과. Canvas 기존 경로와 레이어 경로 3쪽 중 `basic/KTX.hwp` 첫 쪽 96/891,662픽셀 차이(0.01077%), 나머지 2쪽 동일. PDF 4쪽 경고·오류 0건, 직접 PDF 호환 3/3 통과 |

## Rust와 Native Skia

Ubuntu 24.04.5 LTS의 WSL2에서 `ttfs/opensource`의 글꼴 5개만 노출했다. 테스트용 HappinessSans는 읽을 수 있고 개인 글꼴은 읽을 수 없는 격리 환경에서 `scripts/review_font_preflight.py isolated`가 통과했다. 처음에 WSL의 DNS 설정 링크를 읽을 수 없어 Skia 빌드 의존성을 받지 못했다. 링크가 가리키는 파일을 읽기 전용으로 연결하고 동일한 글꼴 격리 상태로 완료했다.

- `cargo test --locked --profile release-test --features native-skia --lib`에서 4,039건 통과, 기존 제외 11건.
- CI와 같은 [통합 모듈 21개](../assets/dependabot-11040-11043/native-skia.tsv)에서 223건 통과. 각 모듈을 `node scripts/run-rust-test.mjs --cargo-test <모듈> -- --profile release-test --features native-skia`로 실행했다. 라이브러리를 포함한 총 통과 수는 4,262건이며 차트·암호화 패키지 검사는 이 수에 포함된다.

## 글꼴 규칙 교체 이력

첫 전체 실행에서 16,451건 중 [#4966의 이력 검사](../../../tests/cases/issue_4966_font_rule_projection.rs) 하나가 실패했다. 이전 [#9847](https://github.com/edwardkim/rhwp/pull/9847)의 `031ee5e79e`가 바탕체 공급 교체까지 반영한 뒤 폐기 규칙은 11건이었다. 이번에 동일한 네 글꼴 이름에 대해 Canvas2D와 CanvasKit의 원래 규칙을 각각 4건씩 교체했으므로 폐기 기록은 19건이다.

봉인된 v1 원장의 830건은 수정하지 않았다. 검사에서 두 변경 집합을 추가로 재생하고 실제 v2 원장과 활성 규칙 856건, 폐기한 변경 집합과 후속 규칙의 연결, 투영 순서를 비교한다. 여덟 규칙은 v1의 의미에서 ID와 다운로드 주소만 바꿔 비교한다. 원장 생성기와 Rust 검사에서 별칭이나 폴백 순서가 의도하지 않게 달라지는 경우를 탐지한다.

이 파일의 크기가 바뀐 후 이전에 생성한 `tests/generated`로 검사하니 28개 묶음의 배정이 달랐다. `node scripts/rust-test-suite-manifest.mjs --prepare`로 다시 생성하고 `--check --base-ref a124c511325be4b14ee621b1fce71589fdca66c7`로 확인했다. 원본 3,189개가 일반 묶음 28개와 예외 20개에 모두 배정됐다. 자동 생성 파일은 커밋하지 않는다. 새 묶음 `regression_suite_023`에서 `node scripts/run-rust-test.mjs --cargo-test issue_4966_font_rule_projection -- --profile release-test`로 투영과 추적 검사 3건을 통과했다.

전체 회귀는 격리된 같은 환경에서 아래 명령으로 실행했다. 사용한 cargo-nextest 0.9.137은 저장소의 최소 버전을 충족한다. 권장 버전 0.9.140과의 차이로 `ci-duration-observation`의 `junit.report-skipped` 항목을 인식하지 못한다는 경고가 있었다. 실제 실행에는 기본 프로필을 사용했다.

```sh
node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test \
  --target-dir "$CARGO_TARGET_DIR" --tests --test-threads 8 --no-fail-fast
```

`cd6b10c61a`의 두 번째 전체 실행은 55개 실행 파일에서 16,451건 통과, 실패 0건, 기본 제외 43건으로 끝났다. 실행 시간은 622.564초였다. 이전에 실패한 교체 이력 검사와 #8174의 XML 출력 검사 2건 모두 이 실행에서도 통과했다.

최종 Native Skia 재검증도 라이브러리 4,039건과 모듈 21개의 223건이 모두 통과했다. 재빌드한 CLI의 SHA-256과 각 모듈에서 실제 통과한 건수가 위 인쇄 대조 및 첫 검증과 일치했다.

## 제출 전 확인

`cd6b10c61aa19a13fa39013aec0a29a1694c315f`에서 `cargo fmt --all -- --check`, `cargo build --locked --workspace`, 기본 및 wasm32 라이브러리와 전체 workspace의 모든 대상에 대한 Clippy(`-D warnings`), 테스트 목록 최종 검사가 통과했다. 생성한 28개 묶음과 목록의 해시도 검증 전후 같았다.

2026년 12월 28일 23시 54분(KST)에 원 PR 두 건 모두 Open이며 리뷰어가 `edwardkim`임을 재확인했다. #11040의 Build & Test와 #11043의 Canvas visual diff는 실패 상태다. 별도 검토 대상인 `edwardkim`의 열린 PR은 Draft를 포함해 0건이었다. `git merge-tree --write-tree upstream/devel HEAD`의 결과는 이 후보의 트리 `553155254b644450bc68247a5ec5be39ddea8d32`와 일치했다. 두 원 커밋은 모두 이 후보의 조상이다. 제품 코드와 테스트에 이 검토 기록과 측정표만 추가한다.

원격 승인 뒤 통합 PR로 제출한다. 원격 CI에서는 새 요청 기록과 CanvasKit 8건의 정상 실행, 공개 문서 렌더링 성공, 필수 검사와 완료 후 정책 감사를 확인한다. 기준 커밋이 바뀌면 다시 병합을 시뮬레이션하고 새 변경의 영향을 확인한다.

## 통합 검토 결과

두 원 커밋을 보존한 [수용 PR #11095](https://github.com/edwardkim/rhwp/pull/11095)의 `84017c08a0`에서 [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52321514810)와 [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52326636303)가 성공했다. 원 PR의 검사 결과와 구분해 [통합 셀프 리뷰](pr_11095_review.md)에 보완 범위와 병합 조건을 기록했다.
