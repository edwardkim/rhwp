# PR #10899 · PWA 배포 주소

실제 Studio 설정과 Worker, 설치된 Vite 및 PWA 플러그인을 사용했다. HTML은 외부 자원이 없는 독립 진입점이다.
일반 빌드 네 가지의 주소와 파일 연결을 확인하고 GitHub Pages 방식은 다섯 파일의 SHA-256을 비교했다.

- [원 제출 확인](source.json)과 [통합판 확인](summary.json)의 `builds`는 매번 독립 실행한 네 경로의 manifest 주소·지원 형식·산출물 SHA-256이다.
- `same_config_reused_diagnostic`는 한 인스턴스에서 `configResolved`에 `/a/`와 `/b/`를 연속 전달한 별도 검사다. 각 행의 첫 값은 자동 주소, 두 번째는 설정에 명시한 주소다.
- `node --test tests/pwa-manifest-base.test.ts` 및 `node node_modules/vite/bin/vite.js build <입력> --config <Studio 설정> [--base=<경로>]`로 대조했다. OS 파일 연결 실행과 전체 앱 설치는 이 독립 HTML 검사에 포함하지 않았다.

## 전체 앱 확인

[Studio 전체 앱](studio.json)은 통합 후보 코드와 같은 코드로 만든 web 대상 WASM을 격리 디렉터리에 복사했다. 기존 저장소 의존성을 사용하고 외부 패키지는 설치하지 않았다. `tsc`, `vite build`, `node --test --test-concurrency=3 tests/*.test.ts ../npm/editor/tests/*.test.mjs ../rhwp-shared/pdf/*.test.js` 순서로 검사했다. `checks`는 종료 코드, `testStats`는 실제 Node 결과이며 `skips`에 Node 전용 `pkg-node`가 필요해 건너뛴 테스트를 기록했다. 생성한 전체 앱의 WASM 바이트가 입력과 같은지도 확인했다. 실제 OS 설치 및 파일 연결은 실행하지 않았다.
