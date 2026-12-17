# wasm-pack 0.15.2 갱신 및 Render Diff 병목 확인

2026-12-17, PR #10464의 성공한 [Canvas visual diff 작업](https://github.com/edwardkim/rhwp/actions/runs/50014776472/job/154173361093)을 분석했다. 전체 29분 17초 중 Rust WASM release 컴파일은 12분 37초, wasm-bindgen 준비·실행은 약 9초, wasm-opt는 6분 46초였다. WASM 패키지 단계 전체는 19분 45초, Native CLI 빌드는 2분 28초였다. 보호 문서 양쪽 측정·Canvas 비교·CanvasKit readiness gate는 각각 67초·69초·82초였다. Cargo 캐시는 이전 키에서 복원됐고 정확한 키 적중은 아니었다.

[wasm-pack v0.15.2 릴리스](https://github.com/wasm-bindgen/wasm-pack/releases/tag/v0.15.2)는 Apple Silicon 설치 스크립트의 네이티브 아키텍처 선택, binary-install 0.6.1 갱신을 포함한다. Linux의 Rust 컴파일이나 Binaryen 최적화 단계 자체를 단축하는 변경은 확인되지 않았다. CI와 Docker의 기존 0.15.0 핀을 0.15.2로 함께 갱신한다. 최적화 여부, 표준 release 프로필과 시각·회귀 판정 기준은 기존 계약을 유지한다.

공식 tarball SHA-256을 확인한 뒤 Darwin arm64와 Linux x86_64 바이너리에서 `wasm-pack --version`이 모두 0.15.2임을 확인했다.

Mac 통합 후보에서 0.15.2 표준 release 패키지를 실제 빌드했다. 빌드 로그의 구간을 재계산한 결과 Cargo 약 499.2초, wasm-bindgen 약 2.3초, wasm-opt 및 마무리 약 34.2초다. 이미 설치한 wasm-bindgen은 설치 메시지를 건너뛰어 기존 계측에서 Cargo·bindgen 구간이 `null`이었다. 첫 wasm-bindgen 실행을 대체 경계로 사용하도록 계측을 보완했으며 기존 설치 메시지 경계도 유지한다.

## #10468 실제 Linux CI 결과

[새 Canvas 작업](https://github.com/edwardkim/rhwp/actions/runs/50037133216/job/154250040592)의 빌드 영수증을 이전 #10464 작업과 비교했다. 두 실행 모두 ubuntu24 이미지 20261129.29.1, 논리 CPU 4개, 동일 fallback Cargo 캐시 키를 복원했으며 정확한 키 적중은 아니었다. 원본은 Intel Xeon 6973P-C, 후보는 AMD EPYC 9V45이며 코드 SHA도 다르다.

| 구간 | #10464 (0.15.0) | #10468 (0.15.2) |
|---|---:|---:|
| WASM 빌드 계측 전체 | 1173.829초 | 704.263초 |
| Cargo | 757.960초 | 630.474초 |
| bindgen | 8.710초 | 7.048초 |
| wasm-opt 및 마무리 | 405.525초 | 65.576초 |

실제 Binaryen은 이전 wasm-opt 117에서 후보 wasm-opt 130으로 변경되었다. 계측 시간은 469.566초(40.0%) 단축되었고 새 Canvas visual diff의 전 검사가 성공했다. 두 실행의 CPU와 코드가 다르므로 단축 시간을 도구 버전의 독립 효과로 판정하지 않는다. [두 빌드 영수증 대조](wasm-pack-ci-comparison.json).

Rust 설정 단계의 action은 기본 stable을 설치하지만 저장소 `rust-toolchain.toml`의 channel은 1.93.1이다. 실제 WASM 빌드 시작에서 rustup이 고정 버전 1.93.1과 구성 요소를 추가 설치했다(약 9.9초). 경고 발생 후 빌드는 정상적으로 완료했다.
