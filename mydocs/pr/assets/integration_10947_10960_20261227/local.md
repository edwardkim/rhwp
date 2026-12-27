# 통합 검증 실행 기록

검사 기준은 `459b81bd16e189cff2e0bf623b572d94583b47c7`, 검증한 코드 커밋은 `de57376f03a5334741283321bf12b5bebf47db56`다. 원 PR별 head와 적용 커밋은 각 검토 문서에 기록했다. #10967의 네 커밋을 차례로 적용한 직후의 트리 `df7b079d104dc3776fd3fbf1f1b21ddfd6d841b1`는 병합 시뮬레이션과 같았다.

## Rust와 Studio

| 검사 | 결과 |
|---|---|
| rust-test-suite-manifest 준비·검사, rust-unit-test-tiers 검사, cargo fmt --all -- --check | 통과 |
| 글꼴 격리 사전 검사, 편집·조판·검사 한도·PDF 글꼴 집중 검사 | 43건 통과, 16,344건 생략 |
| 기본 기능 nextest 전체 | 16,344건 통과, 43건 생략 |
| native-skia 라이브러리 | 4,038건 통과, 11건 생략 |
| CI에 명시된 native-skia 통합 모듈 | 21개 모두 통과 |
| workspace 빌드, Clippy 기본·WASM·workspace 전체 대상, 문서 테스트 | 통과 |
| Studio의 기본·CI 단위 TypeScript 검사, npm test | 3,110건 통과, 2건 생략 |
| Chrome에서 그림 삭제 후 이어 쓰기와 붙여넣기 | 본문·표 칸·중첩 표의 인라인·부동 그림 6조합 통과, 인라인 그림 단어 이동 E2E 통과 |
| 인쇄 쪽수 기준 파일 | 234개 중 직접 대상 8종의 등록 여부, 입력·PDF 해시와 인쇄 쪽수 확인 |

macOS에서 Rust 회귀·Skia는 사용자 글꼴을 격리한 채 실행했다. 기본 실행 파일이 검사 도중 Skia 버전으로 교체되지 않도록 순차 실행하고 전체 회귀 전후 CLI 해시를 대조했다. Visual Sweep은 별도로 준비한 문서별 글꼴과 검증용 바이너리를 썼다.

~~~sh
cargo nextest run --locked --cargo-profile release-test --tests --test-threads 6 --no-fail-fast
cargo test --locked --profile release-test --features native-skia --lib
scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt
cd rhwp-studio
node_modules/.bin/tsc --noEmit
node_modules/.bin/tsc --noEmit -p tsconfig.ci-unit.json
npm test
node e2e/run-with-vite.mjs -- node e2e/deleted-object-caret.test.mjs --mode=headless
node e2e/run-with-vite.mjs -- node e2e/word-move-inline-objects.test.mjs --mode=headless
~~~

WASM은 로컬 web 빌드이며 최적화 빌드는 별도로 검증하지 않았다. 브라우저에서 불러온 WASM의 SHA-256은 `9a154eefb188f5531bf9407e980a0f0493979acf9f795c89f4b7c2eb3dcbaaf1`이다. 선행 후보의 병렬 검증 중 첫 문서 열기가 두 번 90초 안에 끝나지 않았다. 대기를 늘려 완료를 확인했고 새 Chrome 프로필에서도 순서를 바꿔 8종을 모두 열었다. 다른 확대율의 캡처를 섞지 않고 같은 배율에서 [실제 선택과 화면](studio/sessions.json)을 대조했다. 성능 개선을 판정한 검사는 아니다.

## 조판과 그림

[전쪽 비교](pages.tsv)와 [보조 3종](additional.md)을 합쳐 각 경로 401쪽에서 98% 미달은 없었다. 선행 검증에서 기존 7종 328쪽은 #10967 적용 직전과, 추가 4종 73쪽은 같은 환경에서 별도 빌드한 #10967과 각 경로의 쪽별 PNG가 모두 같았다. [보호문서](protected.tsv)는 공식 24종 전쪽을 두 경로로 비교했다. 별도의 편람 중복 검사는 하지 않았다.
