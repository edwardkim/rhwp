---
kind: guide
status: active
canonical: mydocs/manual/publish_guide.md
last_verified: 2026-12-06
---

# 배포 가이드

rhwp 프로젝트의 배포 대상과 절차를 정리한다.
GitHub repository·Actions의 공통 권한, 승인, 적용 후 관찰과 rollback은
[GitHub 저장소 운영 매뉴얼](github_operations.md)을 먼저 적용하고, 이 문서는 release·package·스토어별
배포 절차를 담당한다.

현재 준비 버전은 **0.9.3**이다. [준비 계획](../plans/release_0_9_3_20261220.md)과
[국문](../release/release_notes_v0.9.3.md)·[영문](../release/release_notes_v0.9.3_EN.md) 안내를 따른다.
0.9.1의 게시·검증 결과는 [실행 보고서](../report/archives/release_0_9_1_execution_report.md)에 보존한다.

---

## 배포 대상

| 대상 | 패키지명 | 배포 방식 | 트리거 |
|------|---------|----------|--------|
| GitHub Pages (데모) | — | CI/CD 자동 | main push 또는 태그 |
| GitHub Release CLI | `rhwp` | CI/CD 자동 | `v*` 태그 push |
| npm WASM 코어 | @rhwp/core | CI/CD 자동 | stable `v*` Release Binary의 직접 호출 또는 exact-tag 수동 복구 |
| npm 에디터 | @rhwp/editor | CI/CD 자동 | stable `v*` Release Binary의 직접 호출 또는 exact-tag 수동 복구 |
| VSCode Marketplace | rhwp-vscode | CI/CD 자동 | stable `v*` Release Binary의 직접 호출 또는 exact-tag 수동 복구 |
| Open VSX | rhwp-vscode | CI/CD 자동 | stable `v*` Release Binary의 직접 호출 또는 exact-tag 수동 복구 |
| Chrome Web Store | rhwp-chrome | 수동 업로드 | 확장 릴리즈 |
| Microsoft Edge Add-ons | rhwp-chrome | 수동 업로드 | 확장 릴리즈 |
| Firefox AMO | rhwp-firefox | 수동 업로드 | 확장 릴리즈 |
| crates.io | rhwp와 내부·보정 의존성 13개 | 의존 순서에 따른 초회 수동 게시 | 0.9.0부터 |

---

## crates.io 준비와 수동 게시

본체와 13개 내부·보정 의존 패키지의 준비·소비 계약·수동 절차는
[crates.io 가이드](crates_io_guide.md)를 따른다. **0.9.0부터 crates.io 배포를 시작한다.**
0.9.3은 계약·차트·본체 크레이트의 새 버전 3개를 의존 순서로 게시하고, 이미 공개된 11개 버전을 재사용한다.
공개 registry의 Rust·CLI·WASM 소비 확인을 이번 릴리즈의 완료 조건에 포함한다.
현재 tag workflow의 네 채널에 crates.io를 자동 연결하지 않는다.
게시·보안 업데이트·부분 실패 복구 책임자는 edwardkim이다. 토큰 준비 여부와 실제 업로드
승인은 구분하며, 아래 기존 npm/확장 배포 절차로 Cargo 게시를 실행하지 않는다.

0.9.0의 실제 게시 결과, 패키지별 소스·체크섬과 공개 소비 검증은
[배포 결과 보고서](../report/archives/release_0_9_0_execution_report.md)에 기록했다.

## CI/CD 워크플로우 (GitHub Actions)

### 자동 실행되는 워크플로우

| 파일 | 트리거 | 역할 |
|------|--------|------|
| `.github/workflows/ci.yml` | main/devel 대상 PR, `v*` 태그, 수동 실행 | 변경 범위에 따른 build·test·clippy 검증; main/devel push는 구독하지 않음 |
| `.github/workflows/gym-release-gate.yml` | Gym 관련 PR, 수동 실행 | AI 에이전트 벤치마크 계약·전건 판별력 검증 |
| `.github/workflows/deploy-pages.yml` | main push, 태그 | WASM 빌드 → rhwp-studio 빌드 → GitHub Pages 배포 |
| `.github/workflows/release-binary.yml` | `v*` 태그, 수동 실행 | 6개 플랫폼 CLI → Release 첨부 → 같은 commit의 package workflow 직접 호출 |
| `.github/workflows/npm-publish.yml` | `workflow_call` 또는 수동 실행 | exact source 검증 → WASM·VSIX → 네 채널 독립 배포·완료 집계 |

### CI/CD 자동 배포 흐름

```
코드 작업 완료
  ↓
devel 대상 PR CI 성공·검토 → merge
  ↓
main 대상 release PR merge → GitHub Pages 자동 배포
  ↓
stable v* tag push → Release Binary 시작
  ↓ Linux x86_64/AArch64, macOS x86_64/AArch64,
    Windows x86_64/AArch64 CLI archive 빌드·검증
  ↓ GitHub Release 게시 + archive·SHA256SUMS.txt 첨부
  ↓ 같은 tag commit의 npm-publish.yml을 직접 호출
  ↓ exact tag/SHA/version/Release 검증 + WASM·VSIX 단일 빌드
  ├─ npm @rhwp/core 상태 확인 → 필요할 때만 배포
  ├─ npm @rhwp/editor 상태 확인 → 필요할 때만 배포
  ├─ VS Code Marketplace 상태 확인 → 필요할 때만 배포
  └─ Open VSX 상태 확인 → 필요할 때만 배포
  ↓ release-publish-evidence aggregate 성공
  ↓
브라우저 확장 zip 별도 생성
  ├─ Chrome Web Store 수동 업로드
  ├─ Microsoft Edge Add-ons 수동 업로드
  └─ Firefox AMO 확장 zip + source zip 수동 업로드
```

> **중요**: package publish의 기동 원인은 GitHub Release의 `published` 이벤트가 아니라
> stable `v*` tag에서 성공한 `Release Binary`의 same-commit 직접 호출이다. 수동 `npm publish`나
> `publish.sh`를 먼저 실행하지 않는다. 부분 실패는 exact tag에서 `Publish All Packages`를 다시 실행하며,
> 각 채널의 exact version 상태 판정이 이미 게시된 채널을 건너뛴다.
> Chrome/Edge/Firefox 브라우저 확장은 스토어 심사 흐름이 달라 현재 수동 업로드한다.

### 배포 WASM의 검사와 재사용 (#7473)

Pages와 package publish는 `measure_render_diff_wasm.py --profile release --build-mode standard`로
최적화 WASM을 한 번 만든다. 개발용 cdylib opt-in은 배포에서 자동 선택하지 않는다.
`verify-release-wasm` action이 `pkg/`의 출처를 확인한 뒤 동일 빌드의 JS·WASM·타입 선언을 Studio
`public/`에 동기화한다. 같은 패키지로 기존 대표 Canvas/direct PDF 검사를 실행해 source SHA·실제
브라우저 응답·패키지 JS/WASM 해시를 확인한 후에만 업로드한다.
검사 실패·입력 누락·환경 준비 실패 시 업로드와 후속 배포는 진행하지 않는다.

npm/VSIX는 검사를 통과한 `wasm-pkg`를 기존 download-artifact 경로로 재사용한다.
Pages는 같은 패키지를 Vite로 묶고 `dist/rhwp.js`, `dist/rhwp_bg.wasm`이 검사한 바이트와 같은지
다시 확인한다. WASM 재빌드 없이 검증과 게시 사이의 파일 교체를 검출한다.
`release-wasm-validation` artifact에 빌드·소비 기록과 대표 이미지가 30일 보존된다.
이는 대표 문서 검사이며 전체 문서 sweep이나 독립 한컴 정확도 판정을 대신하지 않는다.

작업 branch에서 `deploy-pages.yml`의 수동 실행은 기존대로 Deploy를 건너뛴다.
`npm-publish.yml`의 `publish=false` 수동 실행은 네 외부 게시 채널을 건너뛰면서 동일 검증 경로를 실행한다.
기존 exact tag/source guard·게시 권한·production trigger는 변경하지 않는다.

### Gym 운영 경계

Gym은 AI 에이전트가 rhwp CLI/API를 조합해 과제를 수행하는 기술을 학습·평가하는
벤치마크다. 기준풀이와 채점이 현재 rhwp를 라이브 오라클로 함께 사용하므로 제품 구현의
외부 정답이나 릴리즈 품질을 독립적으로 증명하지 않는다.

- 일반 devel/main push, 제품 PR, `v*` tag와 게시 workflow에는 Gym을 연결하지 않는다.
- Gym 관련 PR은 별도 workflow에서 정적·단위 계약만 확인한다.
- 전건 baseline·discrimination·trajectory는 벤치마크 자체를 검증할 때 수동 실행하고,
  artifact는 Gym 판별력 증적으로만 해석한다.
- 제품 릴리즈 판정에는 Rust/WASM 테스트, 포맷 회귀, 독립 한컴 오라클, Studio/CDP,
  플랫폼·패키징 검증을 사용한다.

### GitHub Release CLI target

`release-binary.yml`은 다음 여섯 native target을 만든다.

| 운영체제·architecture | Rust target | runner | archive suffix |
| --- | --- | --- | --- |
| Linux x86_64 | `x86_64-unknown-linux-gnu` | `ubuntu-24.04` | `linux-x86_64` |
| Linux AArch64 | `aarch64-unknown-linux-gnu` | `ubuntu-24.04-arm` | `linux-aarch64` |
| macOS x86_64 | `x86_64-apple-darwin` | `macos-15` | `macos-x86_64` |
| macOS AArch64 | `aarch64-apple-darwin` | `macos-15` | `macos-aarch64` |
| Windows x86_64 | `x86_64-pc-windows-msvc` | `windows-latest` | `windows-x86_64` |
| Windows AArch64 | `aarch64-pc-windows-msvc` | `windows-11-arm` | `windows-aarch64` |

macOS 두 target은 Apple Silicon `macos-15`에서 빌드한다. Intel target은 교차 빌드하고,
두 target 모두 같은 runner에서 `rhwp --version`을 확인한다. Cargo cache key와 restore prefix는
Rust target과 runner label을 함께 포함해 이전 macOS SDK의 `target/`를 복원하지 않는다.

Linux와 Windows AArch64는 GitHub 표준 native ARM64 runner에서 빌드하고 같은 runner에서
`rhwp --version`을 실행한다. runner label의 현재 지원 여부는
[GitHub-hosted runners 정본](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)을
확인한다.

`devel` 대상 PR에서는 해당 head의 필수 `Build & Test`를 확인한다. 릴리스 승격용 dry-run은
메인테이너 승인 후 [Workflow promotion preflight](github_operations.md#76-workflow-promotion-preflight)에
따라 `edwardkim`이 승격할 `devel`의 정확한 SHA에서 `workflow_dispatch`의 `tag=test`로 실행한다.
수동 실행에서는 Release job과 네 외부 publish job이 skipped되며, 여섯 CLI archive와 reusable package의
`wasm-pkg`, `vscode-vsix`, `release-publish-evidence` artifact를 만든다. evidence의 verdict는
`completed`, 네 채널 상태는 `verify-only`여야 한다. Linux AArch64 job이 성공하면
`rhwp-test-linux-aarch64.tar.gz`를 내려받아 다음을 확인한다.

- archive 내부: `rhwp/rhwp`, `rhwp/LICENSE`, `rhwp/README.md`, `rhwp/README_EN.md`
- 실행 파일: ELF 64-bit AArch64
- Actions log: `rhwp --version` 종료 코드 0

Windows AArch64 job의 `rhwp-test-windows-aarch64.zip`에서 `rhwp/rhwp.exe`와 기존 안내·라이선스
파일을 확인한다. 실행 파일의 PE Machine 값은 `0xAA64`(ARM64)이며, Actions 로그에서
`rhwp.exe --version`과 패키지 PNG 내보내기 검사의 성공을 확인한다.

정식 `v*` 실행에서는 여섯 archive가 모두 성공한 뒤에만 release job이 `SHA256SUMS.txt`와 함께
GitHub Release에 첨부한다. stable tag는 이어서 같은 commit의 package workflow를 직접 호출하고,
prerelease 표식(`-rc`, `-beta`, `-alpha` 등)이 있는 tag는 외부 package를 게시하지 않는다.

### GitHub Secrets 설정

GitHub Actions에서 사용하는 시크릿 (Settings → Secrets and variables → Actions):

| Secret 이름 | 용도 |
|------------|------|
| `VSCE_PAT` | VS Code Marketplace 배포 인증 |
| `OVSX_PAT` | Open VSX 배포 인증 |

### npm Trusted Publisher 등록과 확인

npm 배포는 GitHub Actions OIDC를 사용한다. npm은 재사용 workflow에서 게시하더라도
**호출한 workflow의 이름**을 검증한다. 자동 배포는 `release-binary.yml`이
`npm-publish.yml`을 호출하므로 `npm-publish.yml`만 등록하면 인증되지 않는다.
[npm 공식 안내](https://docs.npmjs.com/trusted-publishers/#troubleshooting)를 따른다.

`@rhwp/core`와 `@rhwp/editor` **각각**의 Settings → Trusted Publisher에 GitHub Actions를
등록한다. 두 패키지 모두 Organization or user는 `edwardkim`, Repository는 `rhwp`,
Environment name은 `NPM_TOKEN`, Allowed actions는 **Allow npm publish**로 설정한다.

| 실행 경로 | 등록할 Workflow filename |
| --- | --- |
| 정식 태그 자동 배포 또는 `release-binary.yml` 수동 실행 → `npm-publish.yml` 호출 | `release-binary.yml` |
| `npm-publish.yml` 자체를 독립 수동 실행해 exact-tag 복구 | `npm-publish.yml` |

두 경로를 모두 사용하면 publisher를 별도로 등록한다. 파일명만 입력하며
`.github/workflows/` 경로를 넣지 않는다. 기존 연결의 필수 필드는 수정할 수 없으므로,
호출 경로를 추가할 때는 새 연결을 만들고 다른 배포 경로의 유효한 연결은 유지한다.

`NPM_TOKEN`은 현재 GitHub Actions **environment 이름**이다. npm 설정과 publish job의
`environment:`가 정확히 일치해야 하며, 같은 이름의 Secret을 갱신해도 publisher 등록을
대신하지 못한다. 현재 publish job에는 장기 토큰(`NPM_TOKEN`, `NODE_AUTH_TOKEN`)을 주입하지
않고 호출자·피호출자 양쪽의 `id-token: write`로 인증한다. provenance는 npm이 자동 생성한다.

`ENEEDAUTH`가 발생하면 실패한 실행의 호출자, 두 패키지 각각의 저장된 publisher 필드,
`Allow npm publish`와 OIDC 권한을 대조한다. 설정 저장만으로 인증 성공을 단정하지 않고,
승인된 게시·복구 실행의 성공과 공개 버전·provenance를 확인한다.
0.9.0의 복구 결과는 [배포 보고서](../report/archives/release_0_9_0_execution_report.md#ci와-인증-복구)를 참고한다.

### 보안 원칙

- 토큰, 2FA 코드, recovery code, store reviewer private note는 커밋하지 않는다.
- GitHub Secrets/Variables 값은 문서나 로그에 복사하지 않는다.
- npm Trusted Publisher를 사용할 때는 `NODE_AUTH_TOKEN`/`NPM_TOKEN` 환경변수 주입을 피한다.
- GitHub Actions environment 이름과 secret 이름을 혼동하지 않는다. 현재 npm environment 이름은 `NPM_TOKEN`이다.
- 브라우저 확장 reviewer note에는 권한 사용 목적만 설명하고 민감정보를 적지 않는다.
- AMO source zip에는 `node_modules/`, `target/`, `dist/`, `output/`, `samples/`, `pdf/`를 포함하지 않는다.
- Firefox AMO source upload 제한은 200 MB이므로 전체 Git tree archive를 업로드하지 않는다.
- Chrome/Edge host permission 설명은 manifest의 `permissions`와 `content_scripts.matches` 기준으로 작성한다.
- 배포 산출물 zip에는 개발용 `.env`, 로컬 인증 파일, 개인 폰트, 임시 저장 파일이 포함되지 않았는지 확인한다.

---

## 버전 관리

### 버전 번호 규칙 (Semantic Versioning)

```
v{MAJOR}.{MINOR}.{PATCH}
  │       │       └─ 버그 수정, README 보강, 문서 업데이트
  │       └───────── 기능 추가, 조판 개선, API 추가
  └─────────────────  호환성이 깨지는 변경 (v1.0.0 = 편집 엔진 정합성 확립)
```

### 버전 번호가 관리되는 파일

| 파일 | 패키지 | 예시 |
|------|--------|------|
| `Cargo.toml` | rhwp (Rust) + @rhwp/core 원본 | `version = "0.7.3"` |
| `rhwp-vscode/package.json` | VSCode 익스텐션 | `"version": "0.7.3"` |
| `npm/editor/package.json` | @rhwp/editor | `"version": "0.7.3"` |
| `rhwp-studio/package.json` | rhwp-studio (GitHub Pages 데모) | `"version": "0.7.3"` |

> `pkg/package.json`은 직접 편집하지 않는다. `scripts/prepare-npm.sh`가 `Cargo.toml`에서 버전을 읽어 자동 생성한다.
> `rhwp-studio/package.json` 버전은 빌드 시 `__APP_VERSION__`으로 주입되어 제품정보 대화창에 표시된다.

### 버전 동기화 원칙

- **Cargo.toml이 기준**이다. MINOR 버전은 모든 패키지가 동일하게 맞춘다.
- @rhwp/core 는 Cargo.toml 버전을 그대로 따른다.
- VSCode 익스텐션은 Cargo.toml과 MINOR까지 동일하게 유지한다.
- @rhwp/editor 는 독자적으로 PATCH를 올릴 수 있다 (README 보강 등).
- npm은 한 번 배포한 버전을 덮어쓸 수 없으므로, README만 수정해도 PATCH를 올려야 한다.

### 브라우저 확장 버전 정책 (라이브러리와 통일)

> **[2026-07-26 정책 전환, v0.8.0]** 종전 이원화(확장 0.2.x 독립 넘버링)를 종료하고,
> **rhwp-chrome / rhwp-edge / rhwp-firefox / rhwp-safari 의 버전을 라이브러리
> (Cargo.toml)와 동일하게 통일**한다. 확장만 재출시해야 하는 경우에는 PATCH 를 올리되
> 다음 라이브러리 릴리즈에서 다시 동일 버전으로 수렴시킨다.

- 통일 이유: 사용자·스토어 심사자·이슈 리포트에서 확장 버전과 엔진 버전의 대응을
  즉시 식별. 확장은 매 릴리즈 WASM 을 새로 번들링하므로 실질 내용도 라이브러리 버전을
  따른다.
- 스토어 제약(버전 재사용 불가)은 통일 정책과 충돌하지 않는다 — 단조 증가만 지키면 된다.

#### 확장 버전 동기화 파일

**rhwp-chrome/rhwp-edge** (한 코드베이스, 동일 버전):
- `rhwp-chrome/manifest.json` — 스토어 심사 기준
- `rhwp-chrome/package.json`

> `dev-tools-inject.js`·`content-script.js` 는 `chrome.runtime.getManifest().version`
> 런타임 참조로 리팩터링되어 별도 상수 갱신이 필요 없다 (v0.2.0 사이클의 4곳 수동
> 동기화 사고 이력은 이 리팩터링으로 해소).

**rhwp-firefox**:
- `rhwp-firefox/manifest.json`
- `rhwp-firefox/package.json`

**rhwp-safari**:
- `rhwp-safari/src/manifest.json`

#### 확장 버전 올리기 기준

- 라이브러리 릴리즈에 확장을 포함하면 라이브러리와 동일 버전으로 맞춘다.
- 확장 단독 재출시(스토어 심사 필요한 확장 전용 변경)는 PATCH 를 올리고, 다음
  라이브러리 릴리즈에서 동일 버전으로 재수렴한다.
- UI/동작 변경 없음 (dist 만 재빌드) → 스토어 재제출이 없으면 버전 유지 가능.

#### 확장 배포 빌드

Chrome Web Store와 Microsoft Edge Add-ons는 `rhwp-chrome` 빌드 산출물을 공유한다.
Firefox AMO는 `rhwp-firefox` 빌드 산출물을 사용한다.

```bash
# 저장소 루트에서 실행한다. 미게시 준비 산출물은 output/에만 둔다.
release_version=0.9.3
release_out="$PWD/output/release-v${release_version}/packages"
mkdir -p "$release_out"
npm --prefix rhwp-chrome run build
(cd rhwp-chrome/dist && zip -qr "${release_out}/rhwp-chrome-${release_version}.zip" .)
cp "${release_out}/rhwp-chrome-${release_version}.zip" "${release_out}/rhwp-edge-${release_version}.zip"
npm --prefix rhwp-firefox run build
(cd rhwp-firefox/dist && zip -qr "${release_out}/rhwp-firefox-${release_version}.zip" .)

git archive --format=zip --prefix=rhwp-source/ --output="${release_out}/rhwp-source-${release_version}-amo.zip" HEAD Cargo.toml Cargo.lock build.rs rust-toolchain.toml rustfmt.toml Dockerfile docker-compose.yml .env.docker.example LICENSE README.md README_EN.md CHANGELOG.md CHANGELOG_EN.md THIRD_PARTY_LICENSES.md llms.txt src crates vendor rhwp-studio rhwp-firefox rhwp-shared licenses assets/licenses assets/fonts assets/font-rules data/font-metrics packaging/crates-io assets/logo/logo-32.png saved/blank2010.hwp ttfs/opensource/NotoSansKR-Regular.ttf ttfs/opensource/NotoSansKR-OFL.txt scripts npm/README.md npm/editor npm/hwpctrl-ocx bindings/Native tools/rhwp-subsecond tools/batch-convert tools/llm_verifier/verdict_protocol tools/llm_verifier/claim_bind tools/llm_verifier/criteria_decomp mydocs/manual/agent_knowledge_map.md mydocs/manual/agent_troubleshooting_guide.md mydocs/manual/recipes mydocs/manual/gym_optional_tool.md mydocs/tech/agent_roadmap/atlas_r1_r200.md mydocs/tech/agent_runtime/version_policy.md mydocs/release/release_notes_v${release_version}.md mydocs/release/release_notes_v${release_version}_EN.md
zip -d "${release_out}/rhwp-source-${release_version}-amo.zip" \
  "rhwp-source/rhwp-studio/public/samples/*" \
  "rhwp-source/tools/llm_verifier/*/fixtures/*" \
  "rhwp-source/scripts/tests/*"
# 압축 해제한 별도 폴더에서 locked WASM → Firefox build를 실행해 재빌드 범위를 확인한다.
```

Firefox AMO 제출 시에는 확장 패키지와 함께 검토용 source zip을 업로드한다.
AMO source 업로드 제한은 200 MB 이므로 전체 Git tree를 압축하지 않는다. 전체 archive는
`samples/`, `pdf/` 같은 대형 fixture를 포함해 제한을 초과할 수 있다.

source zip은 확장 재빌드에 필요한 경로만 포함한다.

- 포함: `src/`, `rhwp-studio/`, `rhwp-firefox/`, `rhwp-shared/`, workspace member,
  `Cargo.lock`, build script와 production `include_str!`/`include_bytes!` 리소스
- 제외: top-level `samples/`, `pdf/`, `output/`, `target/`, `node_modules/`, extension `dist/`

Git archive의 과거 mtime과 공용 Cargo target을 함께 쓰면 이전 작업공간의 컴파일 결과를
재사용할 수 있다. source ZIP 재빌드는 압축 안 파일과 추출 파일의 내용 해시를 먼저
대조한 뒤 추출 소스의 mtime을 갱신하고, Cargo 로그에서 **추출 경로의 본체가 실제
컴파일됐는지** 확인한다. registry 의존성 캐시는 사용할 수 있다. 기존 `pkg/` 복사나
캐시 적중만으로 source 재빌드를 완료 처리하지 않는다. 표준 release·wasm-opt와 Firefox
포장까지 완료하고 source SHA·ZIP hash·사용한 도구·실행 명령을 남긴다.

#### 확장 스토어 제출 문서

스토어 제출 문서는 `mydocs/feedback/`에 버전별로 보관한다.

| 문서 | 용도 |
|------|------|
| `chrome-{version}_kor.md` | Chrome Web Store 한국어 설명/변경사항 |
| `chrome-{version}_eng.md` | Chrome Web Store 영어 설명/변경사항 |
| `edge-{version}_reviewer_notes.md` | Microsoft Edge Add-ons 심사 노트 |
| `firefox-{version}_amo_notes.md` | Firefox AMO 패키지·source ZIP·재빌드·심사 안내 |

0.9.3 제출 후보: [Chrome 한국어](../feedback/chrome-0.9.3_kor.md),
[Chrome 영어](../feedback/chrome-0.9.3_eng.md), [Edge](../feedback/edge-0.9.3_reviewer_notes.md),
[Firefox AMO](../feedback/firefox-0.9.3_amo_notes.md).
이전 버전 제출 기록을 덮어쓰지 않고 이번 버전의 파일을 사용한다.

사용자·개발자 안내, CHANGELOG, 기여자 명단, 스토어 제출 초안은 **main 승격 전에 devel에
반영**한다. 승격 후에는 실제 게시일·버전 URL·채널별 결과처럼 실행 후 확정되는 값만 기록한다.
crates.io를 포함한 채널별 실제 게시와 소비 결과가 남아 있으면 해당 채널을 완료로 표시하지 않는다.

Edge reviewer note에는 다음을 반드시 포함한다.

- `<all_urls>` 또는 content script match pattern이 필요한 이유
- HWP/HWPX 링크 감지, preview badge, 우클릭 메뉴, 로컬 파일 열기 처리 범위
- 새 외부 네트워크 endpoint가 없다는 점
- 문서 처리가 브라우저 내부 WASM에서 수행된다는 점
- 새 권한이 없는 경우 “No new permissions” 명시

Firefox AMO에는 확장 zip과 source zip을 함께 업로드한다. source zip은 재빌드 가능성을 보여주기 위한 자료이며,
대형 샘플/산출물/개인 환경 파일을 포함하지 않는다.

### 버전 올리기 예시

**MINOR 릴리즈** (조판 개선, 새 기능):
```
Cargo.toml:                  0.8.7 → 0.9.0
rhwp-vscode/package.json:    0.8.7 → 0.9.0
npm/editor/package.json:     0.8.7 → 0.9.0
rhwp-studio/package.json:    0.8.7 → 0.9.0
```

**PATCH 릴리즈** (npm README 수정 등):
```
npm/editor/package.json:  0.6.1 → 0.6.2  (다른 파일 변경 없음)
```

### Git 태그

- 태그는 `v{MAJOR}.{MINOR}.{PATCH}` 형식 (예: `v0.6.0`)
- Cargo.toml 기준 제품 전체 릴리즈는 MINOR·PATCH 모두 stable 태그를 생성한다.
  제품 전체 0.9.3도 `v0.9.3` 태그와 정규 main 승격·배포 경로를 사용한다.
- 제품 버전을 바꾸지 않는 단일 npm 패키지 전용 PATCH(해당 패키지 README 등)는
  제품 전체 태그를 새로 만들지 않고 해당 채널의 승인된 절차를 따른다.

---

## 배포 절차

### 1단계: 코드 검증

```bash
cargo build --locked --target-dir target/pr-review
cargo nextest run --cargo-profile release-test --target-dir target/pr-review --tests --no-fail-fast
# 실제 릴리즈 WASM: 표준 혼합 산출물과 wasm-opt 검증을 생략하지 않는다.
python3 scripts/measure_render_diff_wasm.py --profile release --build-mode standard \
  --output output/release-wasm
```

macOS 로컬에서 release 검증이 필요한 경우 `cargo test --release --tests` 대신
고정 `target/pr-review`의 `cargo nextest run --cargo-profile release-test`를 사용한다.
thread 수의 선택 기준과 이유·실측치는
[개발환경 가이드](dev_environment_guide.md)의 "macOS 로컬 빌드/테스트 검증"을
참조한다.

E2E 테스트:
```bash
cd rhwp-studio
CHROME_CDP=http://localhost:19222 node e2e/edit-pipeline.test.mjs --mode=host
# 16개 테스트 파일 순차 실행
```

### 2단계: 버전 업데이트 + CHANGELOG

**Cargo.toml** (Rust 패키지 + npm @rhwp/core 버전 원본):
```toml
version = "0.9.3"
```

**rhwp-vscode/package.json**:
```json
"version": "0.9.3"
```

**rhwp-vscode/CHANGELOG.md** 새 버전 항목 추가.

**npm/editor/package.json**:
```json
"version": "0.9.3"
```

**rhwp-studio/package.json** (제품정보 대화창 버전 자동 주입):
```json
"version": "0.9.3"
```

### 3단계: README 점검

모든 배포 대상의 README에 다음 항목을 포함한다.

| 항목 | rhwp-vscode | npm/core | npm/editor |
|------|:---------:|:-------:|:---------:|
| 기능 목록 | O | O | O |
| 폰트 가이드 | — | O (CDN/셀프호스팅) | O (내장 폴백 안내) |
| Third-Party Licenses | O | O | O |
| Trademark 면책 조항 | O | O | O |
| Notice (한컴 공개 문서) | O | O | O |

Core의 게시용 README는 `npm/README.md`에서 `scripts/prepare-npm.sh`를 통해 `pkg/README.md`로
복사한다. Editor는 `npm/editor/README.md`를 그대로 포장한다. 설치에 필요한 내용은 빠른 시작에 두고,
버전별 변경과 기여자는 GitHub Release 안내에 연결한다.

승격 전에 배포용 WASM으로 Core 패키지를 준비한 뒤 `pkg/`와 `npm/editor/`에서 각각 `npm pack`으로
검사용 tarball을 만든다. tarball의 `package/README.md`가 원본과 같은지 확인하고, 배포 준비 중이라는
표현이나 이전 버전에 묶인 링크가 남았는지 확인한다. 각 tarball을 새 Vite 프로젝트에 설치해 README의
빠른 시작을 실행한다. Core는 WASM 로딩과 HWP·HWPX 표시를, Editor는 호환 Studio로의 iframe 연결과
파일 열기를 확인한다.

### 4단계: 변경 PR과 `devel` → `main` 통합

```bash
# release 준비 변경은 작업 브랜치에서 커밋하고 devel 대상 PR로 통합
git add -A
git commit -m "v0.9.3 릴리즈 준비"

# merge된 최신 devel 검증
git fetch upstream
git switch devel
git merge --ff-only upstream/devel
cargo build
cargo nextest run \
  --cargo-profile release-test \
  --target-dir target/pr-review \
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast
python3 scripts/measure_render_diff_wasm.py --profile release --build-mode standard \
  --output output/release-wasm

# release 시 devel → main PR 생성
gh pr create --repo edwardkim/rhwp --base main --head devel \
  --title "v0.9.3 릴리즈" --body-file <release-pr-body.md>
```

release 검증도 고정 thread 수를 복사하지 않는다. nextest 기본 동시성을 먼저 사용하고, release host의
CPU·메모리·동시 작업을 기준으로 사용자가 필요할 때만 `--test-threads <현재 환경에 맞는 값>`을 지정한다.

release PR을 열기 전에 [Workflow promotion preflight](github_operations.md#76-workflow-promotion-preflight)를
반드시 실행한다. `git fetch upstream main devel` 후 exact `upstream/main`이 exact
`upstream/devel`의 ancestor인지 확인하고, inventory의 executable workflow를 정책이 지정한
direct·contracts-only·verify-only 방식으로 그 `devel` SHA에서 실행한다. head가 바뀌거나
`main`이 앞서 나가면 기존 run을 재사용하지 않고 동기화·전건 재실행한다.

same-repository `devel -> main` PR에서 `Workflow promotion preflight`와 required context
`Build & Test`가 모두 성공해야 병합할 수 있다. 실행 영수증은
`workflow-promotion-evidence-<run-id>` artifact의 inventory·runs·waivers·verdict로 확인한다.
waiver는 permission·secret·security·deployment 변경이나 실패한 테스트를 숨기는 수단이 아니다.

#6634의 **Release Binary에서 same-commit package workflow 직접 호출** 확인은 이 preflight와 별개다.
promotion gate의 verify-only 실행이 성공해도 정식 tag에서 `Publish All Packages`가 production mode로
실행되고 네 공개 채널이 완료됐는지는 5·6단계에서 따로 확인한다.

> release 준비 변경도 `upstream/devel`에 직접 push하지 않는다. 작업 브랜치 PR과 CI를 거쳐 통합하고,
> 검증된 `devel`을 `main` 대상 release PR로 올린다.
>
> main PR에서 `Workflow promotion preflight`와 `Build & Test` 성공을 확인한 뒤 병합한다.
> 동일 트리의 회귀 결과를 사용할 때는 `Build & Test` 로그에 기록된 devel run ID·attempt·tree를 확인한다.
> main push는
> `deploy-pages.yml`의 GitHub Pages 배포를 시작하며 `ci.yml`을 다시 기동하지 않는다.

### 5단계: stable tag push → Release·package 자동 배포

```bash
git tag v0.9.3
git push origin v0.9.3
```

tag push 직후 별도의 `gh release create`를 동시에 실행하지 않는다. `Release Binary`가 여섯 플랫폼을
모두 통과한 뒤 GitHub Release를 생성·첨부하고, 같은 workflow run에서 `npm-publish.yml`을 직접 호출한다.
Release job이 성공한 뒤 준비된 release note를 반영한다.

공식 CLI archive는 여섯 target 모두 `--locked --features native-skia`로 빌드한다.
Linux runner에는 fontconfig·FreeType 개발 패키지를 설치한다. 첨부 전에
`scripts/verify_release_binary.py`가 실제 archive에서 CLI를 꺼내 버전·`export-png` capability와
공개 소형 입력의 첫 쪽 PNG 생성을 검사한다. `--version` 성공만으로 PNG 지원을 판정하지 않는다.
이 검사는 배포 기능의 smoke gate이며 한컴 출력과의 시각 일치를 대신하지 않는다.

기준 `devel`에서 `gh workflow run ci.yml --ref devel -f release_grade=false`로 회귀를 한 번 실행한다.
`main` 승격 PR과 그 병합 커밋의 태그 CI는 병합 tree와 이 실행의 tree가 같고 이번 attempt의
Rust archive A–E, lint, Native Skia, 프런트엔드 패키지·Canvas 검사가 모두 성공했을 때 이 결과를 재사용한다.
태그 CI는 승격 PR의 사전검사와 `Build & Test`가 병합 전에 성공했는지도 확인한다.
증거가 없거나 만료되면 기존 CI 경로로 돌아가며, 태그의 Native Skia는 기존 승격 증거가 있으면 재사용한다.
태그의 WASM Build, CodeQL, 실제 포장한 배포용 `release` CLI의 PNG 검사와 패키지 검증은 각 경로에서 실행한다.
상세 판정과 증거는 [GitHub 운영 규칙](github_operations.md#동일-트리의-릴리즈-회귀-재사용)을 따른다.

v0.8.7의 기존 공식 archive에는 Native Skia가 빠져 있다. 해당 tag의 workflow 재실행만으로는
빌드 옵션이 바뀌지 않는다. 수정은 devel PR과 정규 devel → main 통합을 거치며, 기존 Release
asset 교체나 새 tag 배포는 별도 릴리즈 승인 범위에서 수행한다.

```bash
gh release edit v0.9.3 \
  --repo edwardkim/rhwp \
  --title "v0.9.3 — 제목" \
  --notes-file path/to/release-notes.md
```

자동 package 경로는 다음 순서를 보장한다.

1. tag, checkout, `GITHUB_SHA`, Cargo·npm·VS Code version과 published stable Release가 정확히 일치하는지 검증
2. WASM build와 VSIX 단일 package
3. npm Trusted Publishing(OIDC)으로 `@rhwp/core`, `@rhwp/editor`의 미게시 exact version만 배포
4. VS Code Marketplace와 Open VSX를 독립 조회해 미게시 exact version만 배포
5. `release-publish-evidence`에 네 채널 상태와 `completed` verdict 집계
>
> Trusted Publishing 사용 시 provenance attestation은 npm이 자동 생성한다.
>
> 수동으로 `cd pkg && npm publish`를 실행하지 않는다. 부분 실패 복구는 아래 exact-tag dispatch를 쓴다.

### 6단계: 배포 확인 (자동 완료 대기)

Actions 탭에서 하나의 `Release Binary` tag run이 여섯 native build, Release, reusable package 호출까지
이어지는지 확인한다. package 부분의 핵심 job은 다음과 같다.

1. **Validate release source** — exact tag/SHA/version/Release 검증
2. **Build WASM** — WASM build와 artifact 업로드
3. **Build VSIX once** — extension을 한 번만 package
4. **Publish @rhwp/core**, **Publish @rhwp/editor** — 독립 npm 상태 확인·필요 시 배포
5. **Publish VS Code Marketplace extension**, **Publish Open VSX extension** — 같은 VSIX의 독립 상태 확인·배포
6. **Publish channel aggregate** — 모든 요청 채널과 build 결과를 fail-closed로 집계

`release-publish-evidence` artifact에서 `githubSha`가 tag commit과 같고 `verdict=completed`인지 확인한다.
채널 상태는 `already-present` 또는 `published`여야 한다. job 성공만 보고 공개 배포 완료로 판정하지 않는다.

### 7단계: 배포 확인

| 대상 | 확인 URL |
|------|---------|
| GitHub Pages | https://edwardkim.github.io/rhwp/ |
| VS Code Marketplace | https://marketplace.visualstudio.com/items?itemName=edwardkim.rhwp-vscode |
| Open VSX | https://open-vsx.org/extension/edwardkim/rhwp-vscode |
| npm @rhwp/core | https://www.npmjs.com/package/@rhwp/core |
| npm @rhwp/editor | https://www.npmjs.com/package/@rhwp/editor |

### 8단계: 브라우저 확장 스토어 업로드

메인테이너가 스토어에 직접 업로드하고 심사를 요청한다. 제출 전에는 최종 태그의 ZIP,
SHA-256, 권한 대조 및 reviewer note를 준비한다. 제출과 공개 설치는 각각 확인일을 기록한다.

1. `rhwp-chrome` build zip을 Chrome Web Store에 업로드한다.
2. 같은 zip을 `rhwp-edge-{version}.zip`으로 복사해 Microsoft Edge Add-ons에 업로드한다.
3. `rhwp-firefox` build zip을 Firefox AMO에 업로드한다.
4. Firefox AMO에는 `rhwp-source-{version}-amo.zip`도 함께 업로드한다.
5. 각 스토어 reviewer note에는 권한 사용 목적, 개인정보 미수집, 외부 전송 없음, WASM local processing을 명시한다.

---

## 토큰 관리

### 로컬 배포용 (`.env`)

| 토큰 | 발급처 | 용도 |
|------|--------|------|
| VSCE_PAT | [Azure DevOps](https://dev.azure.com) → Personal Access Tokens | VSCode 익스텐션 배포 |
| OVSX_PAT | [open-vsx.org](https://open-vsx.org) → Access Tokens | Open VSX 배포 |
| npm_token | [npmjs.com](https://www.npmjs.com) → Access Tokens | 수동 npm 배포가 필요한 경우에만 사용 |

### CI/CD 자동 배포용 (GitHub Secrets)

| Secret | 용도 |
|--------|------|
| VSCE_PAT | VS Code Marketplace 자동 배포 |
| OVSX_PAT | Open VSX 자동 배포 |

> GitHub Secrets 설정: Settings → Secrets and variables → Actions → New repository secret
> npm 자동 배포는 Secret 대신 npm Trusted Publisher 설정을 사용한다.
> npm package의 Trusted Publisher 설정에서 Environment name을 `NPM_TOKEN`으로 지정했기 때문에
> GitHub Actions에는 같은 이름의 environment가 필요하다. 이는 secret 값이 아니라 environment 이름이다.

---

## 배포 체크리스트

### 배포 전

- [ ] `cargo build` + `cargo test` 통과
- [ ] WASM 빌드 완료 (`pkg/`)
- [ ] E2E 테스트 통과
- [ ] 저작권 폰트가 포함되지 않았는지 확인
- [ ] Cargo.toml, package.json 버전 업데이트
- [ ] CHANGELOG.md 작성
- [ ] README 현행화 (기능, 폰트 가이드, 라이선스, 상표)
- [ ] THIRD_PARTY_LICENSES.md 현행화
- [ ] 확장 스토어 제출 문서 현행화 (`mydocs/feedback/`)
- [ ] 배포 zip에 `.env`, 개인 폰트, token, `node_modules/`, `target/`, `dist/` 불포함 확인
- [ ] Release Binary dry-run 6개 플랫폼·WASM·VSIX·aggregate 성공 및 외부 publish 4 job skipped 확인
- [ ] Linux AArch64 archive의 ELF 아키텍처와 `rhwp --version` 성공 확인
- [ ] Windows ARM64 dry-run ZIP의 `rhwp/rhwp.exe`, PE Machine `0xAA64`, `rhwp.exe --version`과 PNG 검사 성공 확인
- [ ] exact `main..devel` workflow inventory 생성 및 필수 workflow exact-head 실행 완료

### 배포 순서

- [ ] devel 대상 PR merge → CI 통과 확인
- [ ] same-repository `devel -> main` PR의 `Workflow promotion preflight` 및 `Build & Test` 성공
- [ ] main 대상 release PR merge → GitHub Pages 배포 확인
- [ ] stable `<tag>` push 뒤 GitHub Release의 CLI 아카이브 6개와 `SHA256SUMS.txt` 확인
- [ ] 같은 태그의 `rhwp-<tag>-windows-aarch64.zip`과 게시된 `SHA256SUMS.txt`를 내려받아 ZIP의 SHA-256 대조
- [ ] 내려받은 Windows ARM64 ZIP의 `rhwp/rhwp.exe`와 PE Machine `0xAA64`를 확인하고 ARM64 Windows에서 `--version`과 PNG 검사 실행
- [ ] 같은 Release Binary run에서 same-commit `Publish All Packages` 직접 호출 확인
- [ ] `release-publish-evidence`의 tag SHA·`completed` verdict와 네 채널 상태 확인
- [ ] @rhwp/core npm 배포 확인
- [ ] @rhwp/editor npm 배포 확인
- [ ] VS Code Marketplace 배포 확인
- [ ] Open VSX 배포 확인
- [ ] Chrome Web Store zip 업로드
- [ ] Microsoft Edge Add-ons zip 업로드
- [ ] Firefox AMO extension zip + source zip 업로드

---

## 수동 배포 (폴백)

CI/CD 실패 시 또는 README만 패치 배포할 때 수동으로 배포할 수 있다.

### VSCode 익스텐션

```bash
cd rhwp-vscode
bash publish.sh
```

사전 조건: `.env`에 `VSCE_PAT`, `OVSX_PAT` 설정

### npm @rhwp/core

```bash
bash scripts/prepare-npm.sh
cd pkg
npm publish --access public
```

> 원칙적으로 수동 npm publish는 사용하지 않는다.
> 2FA/OIDC 문제 조사 중 메인테이너가 직접 수행해야 하는 긴급 폴백에서만 사용한다.
> 이 경우에도 토큰을 shell history, 문서, 로그에 남기지 않는다.

### npm @rhwp/editor

```bash
cd npm/editor
npm publish --access public
```

> 수동 배포 시 CI/CD 자동 배포와 버전이 충돌하지 않도록 주의한다.
> 이미 배포된 버전이면 PATCH를 올려야 한다.
> npm Trusted Publishing이 정상 동작하는 경우 이 경로는 사용하지 않는다.

---

## 트러블슈팅

### VSCE_PAT 오류

```
❌ VSCE_PAT가 .env에 설정되지 않았습니다
```

- `.env` 파일에서 `VSCE_PAT=` 줄 앞에 개행이 있는지 확인
- Windows 줄바꿈(`\r`)이 포함되었을 수 있음: `cat -A .env`로 확인

### npm publish 버전 충돌

```
You cannot publish over the previously published versions
```

- 이미 배포된 버전. package.json 버전을 올려야 함 (예: 0.6.0 → 0.6.1)
- npm은 한 번 배포된 버전을 덮어쓸 수 없음
- CI/CD 자동 배포와 수동 배포가 충돌한 경우 패치 버전을 올려서 수동 배포

### pkg/ 권한 오류

```
Permission denied: pkg/package.json
```

- Docker 빌드로 `pkg/`가 root 소유로 생성된 경우
- `sudo chown -R $(whoami) pkg/` 로 소유권 변경 후 재시도

### GitHub Actions npm 배포 실패

- npm package settings의 Trusted Publisher 설정 확인
  - package: `@rhwp/core`, `@rhwp/editor` 각각 등록 필요
  - repository: `edwardkim/rhwp`
  - workflow filename: `npm-publish.yml`
  - environment name: `NPM_TOKEN` (npm 설정에서 비워두면 workflow에서도 제거)
  - allowed action: `npm publish`
- workflow `permissions.id-token: write` 설정 확인
- publish job에 `environment: NPM_TOKEN`이 설정되어 있는지 확인
- npm publish step에 `NPM_TOKEN` 또는 `NODE_AUTH_TOKEN` 환경변수가 주입되지 않는지 확인
- `package.json`의 repository URL이 GitHub repository와 일치하는지 확인
- `actions/setup-node`에 `registry-url`을 지정하지 않았는지 확인
- Actions 탭에서 `npm-publish.yml` 실행 로그 확인

### VS Code/Open VSX 재배포 없이 npm만 재시도

이미 VS Code Marketplace / Open VSX 배포가 완료된 상태에서 npm publish만 실패했다면:

```bash
tag=v0.7.3
git fetch upstream tag "${tag}"
tag_sha="$(git rev-parse "refs/tags/${tag}^{commit}")"
gh workflow run npm-publish.yml \
  --repo edwardkim/rhwp \
  --ref "${tag}" \
  -f publish=true \
  -f publish_extensions=false
```

1. `--ref`에는 branch가 아니라 복구할 exact release tag를 지정한다.
2. 생성된 run의 `headSha`가 `tag_sha`와 같은지 확인한다.
3. source guard, WASM·VSIX와 npm 두 채널, aggregate가 성공했는지 확인한다.
4. extension 두 job은 `skipped`, evidence에서는 `not-requested`여야 한다.

네 채널 중 어느 것이 완료됐는지 불명확하면 `publish_extensions=true`로 실행한다. 공개 exact-version
조회가 기게시 채널을 `already-present`로 건너뛰므로 중복 업로드하지 않는다. 조회 timeout·5xx·schema
오류는 미게시로 추정하지 않고 실패한다. `publish`의 기본값은 `false`이며 branch ref에서
`publish=true`를 요청하면 exact release source guard가 거부한다.

package 복구를 위해 `Release Binary` 전체를 다시 실행하면 여섯 native build와 Release 첨부까지 반복된다.
binary artifact 복구가 목적이 아니라면 위 `npm-publish.yml` exact-tag 경로를 사용한다.

### Open VSX 배포 실패

- OVSX_PAT 토큰 만료 확인 (open-vsx.org에서 재발급)
- `npx ovsx publish` 수동 실행으로 에러 메시지 확인

### Firefox AMO source zip 반려

- source zip 크기가 200 MB 이하인지 확인
- `samples/`, `pdf/`, `output/`, `target/`, `node_modules/`, `dist/`가 포함되지 않았는지 확인
- `LICENSE`, `THIRD_PARTY_LICENSES.md`, 빌드에 필요한 `package.json`/lockfile, `Cargo.toml`/`Cargo.lock`이 포함되었는지 확인
- reviewer note에 source zip의 재빌드 범위를 설명한다.

### Edge host permission 경고

Edge의 host permission은 manifest의 `permissions`뿐 아니라 `content_scripts.matches`도 포함한다.

- `<all_urls>` 또는 광범위 match pattern이 필요한 이유를 reviewer note에 명확히 적는다.
- HWP/HWPX 링크 감지, badge 표시, hover preview, 우클릭 메뉴, 로컬 파일 안내 범위를 설명한다.
- 새 네트워크 endpoint가 없고 문서가 외부 서버로 전송되지 않는다고 명시한다.
