# 2026-12-28 Dependabot 6건 통합 검토 근거

- 통합 기준 `devel`: `a5827de6ade06c0c6f88cb958e67c718347b73db` ([#11060](https://github.com/edwardkim/rhwp/pull/11060) 반영 후).
- 원 PR base는 다섯 건 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, #11037 최신 head는 `a5827de6ade06c0c6f88cb958e67c718347b73db`. 통합 순서 #11036 → #11037 → #11038 → #11039 → #11042 → #11044. 아래 개별 기록의 원 head를 정확히 보존했다.
- 로컬 통합 code head `d94eb90f9d1bd32cc2a8da7d91ed09e9e1960de6`, tree `09d044edc0871067eae5d866457dda0ec595a84c`. 기준 devel 및 원 Dependabot commit 6개를 parent로 연결하여 원 작성자/이력을 보존했다. 원 PR 브랜치 자체 변경 없음. 원격 등록 시 동일 tree 확인을 요구한다.
- 변경 범위는 `Cargo.lock`, `rhwp-vscode/package.json`/`package-lock.json`, `rhwp-firefox/package.json`/`package-lock.json` 5개. VS Code는 새 TypeScript 7.1.2, ts-loader 10.0.0 lockfile을 기준으로 원 PR의 변경 경로만 3-way JSON 적용 후 npm resolver 및 clean install 확인. Firefox 원 PR lockfile의 플랫폼 `libc` metadata는 npm 10 lock-only 재직렬화가 제거하므로 원 PR exact lockfile을 유지하고 `npm ci`를 다시 확인했다. Cargo.lock은 두 패치 순서대로 3-way 병합. 다른 의존성 버전 및 런타임 계약은 보존.

## 검증 결과

| 검증 대상 | 실제 결과 |
| --- | --- |
| Node 22.23.5 / npm 10.9.9 | VS Code/Firefox/Studio/Chrome/metrics `npm ci` 성공. VS Code webpack 5.114.4, webpack-cli 7.3.4, noble/hashes 2.5.1 및 TS/loader 버전 확인. Firefox Vite 8.4.6, rolldown 1.6.0과 관련 platform bindings 확인. |
| 빌드 의존성 및 VS Code outline 계약 | `node --test scripts/tests/frontend-dependency-compat.test.mjs scripts/frontend-vscode-outline.test.mjs` 13/13 통과. |
| BLAKE3 실제 JS API | 빈 입력 및 abc 알려진 벡터와 1 MiB + 73 bytes 단일/증분 입력 digest 일치. |
| Rust/WASM | Rust 1.93.1, wasm-pack 0.15.2, wasm-bindgen 0.2.127. `CARGO_PROFILE_DEV_DEBUG=0 wasm-pack build --target web --dev --mode no-install -- --locked` 성공. fresh WASM SHA-256 `2b62bf0931509f29a63553fd11ea5a88bd4bd57f482a8e8d0add6e8354a020bb`. 출시용 최적화 빌드 아님. |
| native Cargo focused 테스트 | `cargo test --locked -p rhwp-password-crypto`: 2/2, 암호화 외부 벡터 및 partial block roundtrip. `cargo test --locked -p rhwp-ooxml-chart`: 165/165. |
| 실제 WASM binding/Editor embed | 각각 `node --test scripts/frontend-wasm-bindings.test.mjs` 5/5, `node --test scripts/frontend-editor-embed.test.mjs` 2/2 통과. |
| HWPX ZIP 저장 계약 | 2×3 합성 표의 여섯 문자열(한글·emoji 포함), 두 차례 save/reopen에서 실제 cell API 일치 및 ZIP CRC, mimetype 무압축, section XML 텍스트 유지. 최초 보조 검사에서 `getTextFileText()`의 숫자 문자 참조 표현을 원문 텍스트로 오인한 test assertion만 보정했고 제품 소스는 변경하지 않았다. |
| VS Code build/VSIX | Host/Webview TypeScript/webpack production 성공. 최신 Host 8,803 ms / Webview 11,813 ms, 기존 output.path 관련 경고 41건. vsce 4.1.1 prepublish 재빌드 및 VSIX 61 files/39.72 MB; manifest·fresh WASM identity·라이선스 확인. `5d57f3fa9852d584ae02187952ea917f8f98c2b9239e92a9e174f9b95b063e92` SHA-256. VS Code 1.82.3 독립 CLI 프로필 실제 설치, Node 18.15.0 JS 구문과 설치된 Host 번들 HWP/HWPX real WASM smoke 및 mock VS Code Webview protocol 통과. 실제 VS Code GUI 표시·SVG export는 미검증. |
| Firefox/Chrome 배포본 | `npm --prefix rhwp-firefox run build`, `npm --prefix rhwp-chrome run build` 성공. 두 build의 Vite 8.4.6 확인; Firefox build script는 Studio의 Vite CLI와 Firefox config를 소비하며 동일 Vite 버전으로 정렬. `scripts/frontend-extension-dist.test.mjs` 3/3 통과. |
| Firefox 실제 E2E | Firefox 162.0.2 독립 headless 프로필로 원본 `npm --prefix rhwp-firefox run test:e2e:download` 통과. 처음 환경의 profile 접근 실패는 isolated 실행 허용 후 동일 원본 테스트로 해소. 실제 뷰어 1개, download 3개, 편집 후 저장 두 파일의 edit marker 유지. 운영체제 native file picker 동작은 테스트 범위 밖. |
| 변경 범위/충돌 | `git diff --check` 및 고정 base에 `git merge-tree --write-tree` 종료 0, tree 일치. 최종 문서 기록 추가 후 재확인. |

17:10 KST #11037이 webpack 5.114.3 → 5.114.4로 갱신되어 이전 후보(`9e122de346aae9dd298d7aa5405323a1293163c5`)를 폐기했다. 최신 후보의 차이는 VS Code manifest/lockfile 두 파일의 webpack 버전과 integrity뿐이다. 동일 Cargo/Firefox 입력, fresh WASM 및 관련 소비 경로의 결과는 그대로 유지하고 VS Code resolver, npm ci, 관련 계약 13개, Host/Webview production 및 VSIX prepublish/설치/Node 18 smoke를 실제 재실행했다. 원 PR 6건 CI 성공. 18:06 KST 최신 #11037 exact head의 CI 52252377244 및 CodeQL 52252377229 성공을 재확인했다. 실제 Frontend package gates 및 Build & Test가 성공했고 비관련 WASM/Native/Archive/Lint 등은 생략됐다. 원 PR 검사 결과는 통합 head CI를 대신하지 않는다. Rust source/test/renderer layout 계약 또는 baseline 자체 변경이 없으므로 보호 corpus 전쪽 비교는 별도 변경 증거가 아닌 이 의존성 번들의 hosted Render Diff 결과로 구분한다. 통합 후보의 실제 필요한 CI/CodeQL/Render Diff 결과와 최신 head 병합 조건은 새 PR 등록 이후 확인한다. #11040 quick-xml compile API 보정과 #11043 libc CanvasKit 기준판 실패는 별개이며 이 통합에서 제외한다.
