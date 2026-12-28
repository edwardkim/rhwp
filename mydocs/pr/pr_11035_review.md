---
kind: review
status: active
---

# PR #11035 검토: ts-loader 10 및 TypeScript 7.1 단일화

- 원 PR: [#11035](https://github.com/edwardkim/rhwp/pull/11035), Dependabot, `1d700887346b8ed1fd1a8e8f8370d05c2fbaa638`
- 원 PR base: `9e96b23e110c27bf0a0144466a42d674bc3a4d63`
- 검증 base (`devel`): `525de9e056b19b908b915cf89cf1b2ec0d1d15e9`
- 보정 브랜치: `review/pr-11035-ts-loader-10` (로컬)
- 체리픽: `4eff5d9e8176e10eb54425401f22b6750247a14a` (원 작성자 유지, `-x`)
- 메인터너 보정 코드 head: `22172484b9a0f6fe8006d46fb21fa68af9560db1`
- 작업지시자: 2026-12-28 15:46 KST, 메인터너 보정 경로 진행 승인. 2026-12-28 16:08 KST, 원격 브랜치 및 별도 PR 등록 승인. 병합은 별도 승인 대상.

## 원인 및 조치

[원 PR CI의 설치 실패](https://github.com/edwardkim/rhwp/actions/runs/52212795930/job/161471197096)는 `ERESOLVE`로, `ts-loader@10.0.0`이 TypeScript 7.1.2 이상을 요구하는 반면 `typescript` 이름으로 설치된 호환 패키지는 6.0.2였다. 기존 [이중 컴파일러 브리지](https://github.com/edwardkim/rhwp/commit/fdc0af5b5c2d8b266990419fbc87cc0543589717)는 ts-loader 9의 classic API와 native `tsc` 병용을 위해 필요했다. [ts-loader 10 정식 릴리스](https://github.com/TypeStrong/ts-loader/releases/tag/v10.0.0)는 native `typescript/sync` API를 사용한다.

- `rhwp-vscode/package.json`: `ts-loader` 9.6.2 → 10.0.0, TypeScript 이중 alias 제거 및 `typescript: ^7.1.2` 단일화.
- `rhwp-vscode/package-lock.json`: npm으로 재생성. 실제 설치된 TypeScript 7.1.2, ts-loader 10.0.0, 플랫폼 선택 패키지와 loader의 하위 의존성만 변경. `webpack`, `webpack-cli`, `@noble/hashes` 버전은 변경하지 않았다.
- VS Code `engines.vscode: ^1.82.0`, `@types/node: ~18.15.0`, `@types/vscode: ~1.82.0`, 기존 ES2022 타깃 유지. 두 webpack rule 및 제품 소스, Rust/Cargo 파일 변경 없음.
- 원 PR과 최신 devel 간 대상 파일 충돌 없음. force/legacy peer override 없음. #11036~#11038은 같은 manifest/lockfile을 수정하므로 추후 별도 통합 때 당시 devel에서 다시 잠금 파일을 생성한다.

## 로컬 검증 (2026-12-28, Linux x64)

| 항목 | 결과 |
| --- | --- |
| Node.js 22.23.5 / npm 10.9.9, `npm --prefix rhwp-vscode ci --no-audit --prefer-offline` | PASS, 104 packages 설치; 10.0.0/7.1.2 설치 확인 |
| TypeScript native `/sync`, `/fs` 모듈 resolution | PASS |
| 기존 dependency compatibility / VS Code outline 계약 (`node --test scripts/tests/frontend-dependency-compat.test.mjs scripts/frontend-vscode-outline.test.mjs`) | PASS 13/13 |
| Rust 1.93.1, wasm-pack 0.15.2 `wasm-pack build --target web --dev -- --locked` | PASS, 새 WASM SHA-256 `847ed814bf76bcd12631f59f76fb0c39a7bf9d92db13696ed7c8d7eeca8d1dac`. 초기 sparse checkout의 `saved/blank2010.hwp` 누락 및 HOME 권한 오류는 checkout·작업용 cache 보정 후 해소 |
| `node --test scripts/frontend-wasm-bindings.test.mjs scripts/frontend-editor-embed.test.mjs` | WASM binding 5/5, embed 1/2 (초기 동시 실행에서 초기화 timeout); 동일 code head에서 embed 단독 재실행 2/2 PASS |
| `npm --prefix rhwp-vscode run compile` | PASS: Host/Webview TypeScript 검사, production webpack 두 대상. Host 13,191 ms, Webview 16,884 ms (각 대상 빌드 시간; 기준판과 성능 비교 아님). Webview 기존 webpack 설정 경로의 `output.path` 바깥 출력 관련 경고 41건, 오류 없음 |
| vsce 4.1.1 `package` (prepublish 재컴파일 포함) | PASS, dev WASM 검증 전용 VSIX 61개 파일, 39.71 MB; 패키지의 WASM 해시·Host/Webview 번들·라이선스·폰트 자산 및 manifest 확인. 출시용 release profile의 크기/배포 검증 아님 |
| VS Code 1.82.3 CLI 독립 프로필 설치·목록 확인 | PASS `edwardkim.rhwp-vscode@0.9.3` |
| Node.js 18.15.0에서 설치된 Host 및 Webview JS 구문 검사 | PASS |
| Node.js 18.15.0 설치된 Host 번들 실 WASM 동작 | PASS: `saved/blank2010.hwp`, `saved/blank_hwpx.hwpx` 문단 덤프 및 Webview ready/load 데이터 전달 확인; VS Code API는 mock 사용 |
| 실제 VS Code GUI 화면 렌더링·키 입력·SVG 내보내기 | 미실행: 독립 X server가 socket 제한으로 구동 불가. CLI 설치 및 mock Host 검증과 구분 |
| `git diff --check`, 변경 범위 | PASS; 두 의존성 파일만 코드 변경 |

검증 벤치마크는 기존 환경에서 동일 기준판을 직접 실행한 결과가 아니므로 성능 향상 수치는 주장하지 않는다. WASM과 제품 소스 자체는 변경되지 않아 조판·렌더러 코드에 대한 새로운 시각 기대값이나 Rust 소스/lint 변경은 비해당이다. 로컬 검증 로그는 `output/pr-review/pr-11035/logs/`에 기록했다.

## 판정

**메인터너 보정 후 수용 가능**. 원 head의 설치 실패는 보정 head에서 해소되었고 의존성·Host/Webview 빌드·VSIX 패키징 및 최소 지원 VS Code CLI 설치를 검증했다. 실제 GUI 동작과 배포용 release 빌드는 별도 범위이며 통과로 간주하지 않는다. 원격 PR 등록 승인을 확인했으며 해당 PR 최신 head의 CI/required check 확인 이후 별도 병합 승인을 받는다. 원 PR은 자동 approve/close/merge하지 않는다.

## 원격 등록 경로

직접 Git push 인증이 불가능하여 GitHub API로 동일 tree를 생성했다. 원 PR head를 두 번째 부모로 포함한 통합 커밋 `8ab9cea108aee4b19380403225eb076c88d4e258`은 원 Dependabot 작성자와 정확한 커밋을 이력에 보존하며 로컬 체리픽 tree `6cfb65caa280e9bd393722ed54fa16a2f8639a25`와 일치한다. 원격 보정 커밋 `7d6293f389cdbf13d468699a6aabb6f2ac97d14f`의 tree `80ef2d1b12c08ed98a52cc4acd852dc1327c1f76`는 검증한 로컬 코드 tree와 일치한다. 이 후속 문서만 원격 등록 기록을 추가했다. 원 PR head와 devel 자체는 수정하지 않았다.
