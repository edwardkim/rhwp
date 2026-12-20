# PR #10021 검토 · Dependabot 의존성과 GitHub Actions 갱신 12건

## 최종 판정

**승인**

`jangster77`의 통합 PR 자체 검토다. 검증 head는 `ea7f589d4fcf3a3bec91a3f1e2b0d1bb9e8bea4e`, 기준은 `27201dc202fbed61656203ebe584a71ba8c250bf`다. 동일 head의 Full CI를 확인하고 devel 병합을 확인했다. [통합 PR #10021](https://github.com/edwardkim/rhwp/pull/10021) · [병합 커밋](https://github.com/edwardkim/rhwp/commit/841ddbb6ed8993f8f7dbddc4a4cdeb66d72550b8)

## 통합 범위

Rust 의존성 2건, npm 의존성 7건, GitHub Actions 고정 SHA 3건을 반영했다. 원 PR #9998의 Studio manifest 충돌은 #9997의 Chrome 타입과 #9998의 Puppeteer를 함께 적용해 해소했다. #10002는 `windows 0.101.0`과 Skia의 `windows 0.62.2` 사이에 D3D 타입 오류 9건이 발생해 보류했다. 이 PR의 트리는 Windows에서 통과한 대조군과 같다. [보류된 원 PR](https://github.com/edwardkim/rhwp/pull/10002)

| 원 PR | 원 head | 적용 커밋 |
| --- | --- | --- |
| [#9996](https://github.com/edwardkim/rhwp/pull/9996) | `d8a68d77eb7960a89b95b39d6500fd9b979b2525` | `b6096de197d3562c20975f649fadaea2122c82d1` |
| [#9997](https://github.com/edwardkim/rhwp/pull/9997) | `881f28656d519dc1302476d840cbfd3f1625355e` | `1fe8d9f87e05a40c7e945f5930cce9f891cfad2d` |
| [#9998](https://github.com/edwardkim/rhwp/pull/9998) | `1d17f1116be58aa6d10c774e24f1abbd71f4dfa1` | `97d841f128486d40b06addc3f7fc3964f34361ce` |
| [#9999](https://github.com/edwardkim/rhwp/pull/9999) | `628a2d85daa2ac10fdcf8910cbca87e1abb4b2b8` | `4c32f8978ea1761c09ee411f7f46eccc02209353` |
| [#10000](https://github.com/edwardkim/rhwp/pull/10000) | `aa98ac80f3f4aa24d7aa53e817a4bcb93869e6d9` | `2f62d685a7761092243651c86d161b8a9ad09bcf` |
| [#10001](https://github.com/edwardkim/rhwp/pull/10001) | `9b90bc1ba698143c424316b9e581cb0fb34ae5d6` | `f53a97ef878a86981b1939772c421db9edfdb7b6` |
| [#10003](https://github.com/edwardkim/rhwp/pull/10003) | `49b5f0d892c8ad5358ffdfa4d162c83202ca6825` | `280f67bc9330852ab851452cdefa2cb0a7ccd4eb` |
| [#10004](https://github.com/edwardkim/rhwp/pull/10004) | `1a33104c5c1f066c5d8bebe65a55b0d8af8afc3d` | `6ee18d46c04f37a8f35cb5a0c36d437d4b163018` |
| [#10005](https://github.com/edwardkim/rhwp/pull/10005) | `d6583af1db0014052e99d79edcc242e5385196ab` | `3a048b841d46c9049bb6173547b50395085fdea6` |
| [#10006](https://github.com/edwardkim/rhwp/pull/10006) | `6d59a833d2f5dc4788efae5b44a50b2e198f944b` | `8fe8327e48a3118e4f7d1c99f5d5368a17d2d3fa` |
| [#10007](https://github.com/edwardkim/rhwp/pull/10007) | `e5d80b11ddbe71068a7416cc21a74eca41b1e072` | `43906c7884e52d9705d15ea22db2d4bfa67717a3` |
| [#10008](https://github.com/edwardkim/rhwp/pull/10008) | `6c8684988449a78f31aed9537f84daf6a890db5d` | `ea7f589d4fcf3a3bec91a3f1e2b0d1bb9e8bea4e` |

## 로컬 검증

- 변경 범위는 Rust 및 npm 의존성과 GitHub Actions 고정 SHA입니다.
- 제출 커밋 `ea7f589d4fcf3a3bec91a3f1e2b0d1bb9e8bea4e`, 비교 기준 `upstream/devel@27201dc202fbed61656203ebe584a71ba8c250bf`.
- macOS 최소 글꼴 환경에서 `cargo nextest run --locked --cargo-profile release-test --tests --test-threads 8 --no-fail-fast` 14,676건 통과, 45건 건너뜀. 포맷과 Native·WASM·워크스페이스 전체 타깃 Clippy, 테스트 매니페스트 검사가 통과했습니다.
- Windows Rust 1.93.1 PowerShell에서 `cargo check --locked --profile release-test --lib --features native-skia-d3d -j 8` 통과. 통과한 대조군과 현 후보의 Cargo 매니페스트·잠금 파일을 바이트로 대조했습니다.
- Actionlint 구문 및 워크플로 계약 279건 통과. 최신 devel과 병합 시뮬레이션을 확인했습니다.
- 새로 빌드한 WASM과 JS 패키지가 기존 브라우저 검사에서 사용한 패키지와 바이트로 일치합니다. 동일한 프런트엔드 소스와 잠금 파일로 Studio 단위 테스트 2,854건 통과·2건 건너뜀, Studio/Chrome/Firefox 빌드, 실제 Chrome 확장 스모크, Firefox 다운로드·자동 열기·편집·저장 및 다른 이름으로 저장을 확인했습니다.
- Studio AI 패널 E2E의 문단 위 간격 검사 TC15는 전후 의존성이 모두 같은 값 26.7px로 실패했습니다. 기존 검사가 읽는 간격 필드와 실제 배치용 필드를 대조했고, 배치용 `spacingBeforePx`는 13.333px였습니다. 실제 배치 필드를 확인한 임시 대조에서는 94개 판정이 통과했습니다.
- 조판 및 그래픽 출력 구현, 글꼴 공급과 시각 검증 입력은 유지했습니다. 압축 및 파일 읽기 의존성 영향은 문서 회귀, WASM 빌드와 브라우저 실제 경로로 검사했습니다.

## GitHub 검증

| 워크플로 | 결과 | 근거 |
| --- | --- | --- |
| Adapter inter-diff | 성공 | [정확한 head 실행](https://github.com/edwardkim/rhwp/actions/runs/47762828538) |
| CI | 성공 | [정확한 head 실행](https://github.com/edwardkim/rhwp/actions/runs/47762828807) |
| CodeQL | 성공 | [정확한 head 실행](https://github.com/edwardkim/rhwp/actions/runs/47762828471) |
| Print receipt index | 성공 | [정확한 head 실행](https://github.com/edwardkim/rhwp/actions/runs/47762828625) |
| Proptest roundtrip | 성공 | [정확한 head 실행](https://github.com/edwardkim/rhwp/actions/runs/47762828492) |
| Render Diff | 성공 | [정확한 head 실행](https://github.com/edwardkim/rhwp/actions/runs/47762828621) |

Full CI에서 Native Skia와 Archive A–E의 기본 기능 회귀를 확인했다. CI 워크플로 고정 SHA 변경을 포함하므로 통합 검토와 오늘할일은 옵션 2의 기록 PR에 반영한다. [후속 기록 규칙](../../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)
