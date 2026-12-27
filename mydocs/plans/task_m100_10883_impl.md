# #10883 라이브러리와 제품 CLI의 Cargo 패키지 분리 검증 계획

[이슈 #10883](https://github.com/edwardkim/rhwp/issues/10883) · 담당자 `edwardkim` · 2026-12-27
작업 브랜치 `task/10883-cli-package-design` · 기준 `upstream/devel` [`184c850965`](https://github.com/edwardkim/rhwp/commit/184c850965972c15de82a46ee42c17d6eea30fbf)

## 목표와 경계

라이브러리만 쓰는 사용자의 다운로드에서 CLI 전용 입력을 빼고, CLI 사용자가 기존 실행 이름과 자동화 계약을 유지할 방법을 정한다.
[현재 설치 경로](../../packaging/crates-io/README_PACKAGE.md#cli-설치와-자동화)를 기준으로 현행 구조와 두 시제품을 실측한다.
이번 이슈는 설계 결정과 재현 가능한 검증이 대상이다. 실제 제품 디렉터리 이동, 정식 버전 변경, 배포 자동화 전환과 게시 작업은 후속 단계로 분리한다.

## 출발점

- [#7001 조사](../report/archives/task_m100_7001_report.md) 이후 [#7954](https://github.com/edwardkim/rhwp/pull/7954)가 조회 도구 23개를 `rhwp-q`에 통합했다.
  [#10840](https://github.com/edwardkim/rhwp/pull/10840)에서 Gym이 종료됐다. 기존 MCP 주소의 종료 안내는 계속 제공한다.
- [#10887](../pr/archives/pr_10887_review.md)은 테스트 입력 288개를 제외했고 [#10894](../pr/archives/pr_10894_review.md)는 포장 후 PDF API 불일치를 보정했다.
  [#10913](https://github.com/edwardkim/rhwp/pull/10913)의 `fd269d49ba` 이후 실제 버전은 `rhwp-svg2pdf 0.13.0-rhwp.3`과 `rhwp-pdf-import-backend 0.3.78-rhwp.3`이다.
  [배포 가이드](../manual/crates_io_guide.md)의 이전 SVG 버전과 차이가 있어 [현행 정책](../../packaging/crates-io/source-policy.json)과 잠금 파일을 대조한다.
- 기준 SHA에서 [Git 소스 검사](../../scripts/crates_io_source_preflight.py)를 통과한 14개 압축본의 바이트 수와 SHA-256을 다시 확인했다.
  루트는 1,973개 파일, 9,783,850바이트다. 10,000,000바이트 미만 기준을 적용한다. Cargo가 정규화한 `.crate`는 따로 측정한다.
- 루트 `src/main.rs`와 그 모듈을 합한 127개 파일, `rhwp-q` 83개, `rhwp-agent` 29개가 이관 검토 대상이다.
  경로 기반 분류는 실제 컴파일 입력과 포장 목록으로 검증한다. 제품 CLI와 이름이 비슷한 공개 `rhwp::agent`는 엔진에 유지한다.

## 비교할 구조

| 비교 대상 | 라이브러리 | 제품 실행 파일 | 확인할 비용 |
| --- | --- | --- | --- |
| 현행 | `rhwp` | 같은 패키지의 `rhwp`, `rhwp-q`, `rhwp-agent` | 버전을 지정한 기존 설치와 저장소 빌드 |
| A | `rhwp` | `rhwp-cli` 한 패키지에 세 bin | 한 개만 선택한 설치와 전체 설치, 소스 중복과 잠금 파일 |
| B | `rhwp` | `rhwp-cli`, `rhwp-q`, `rhwp-agent`에 bin 하나씩 | 단독 설치 절감량, 전체 설치와 패키지별 게시·복구 비용 |

패키지 이름은 로컬 실험용이다. 두 안 모두 CLI가 엔진의 공개 API를 호출한다.
개발용 `font-metric-gen`은 게시하지 않는 도구 패키지에서 `dev-tools`를 켜 빌드한다.
공개 스키마·엔진의 내장 글꼴·규칙·빈 문서·생성 경로와 고지는 엔진에 둔다.
주 CLI가 [컴파일 때 읽는 문서 11개](../../packaging/crates-io/runtime-files.json)는 주 CLI에 동봉하고, 원본과 해시가 같은지 검사한다.
각 패키지의 라이선스와 사용 자산 고지를 검사한다. 기능 전달은 `wasm-api`, PDF 기본 기능, 웹 글꼴과 `native-skia`를 각각 확인한다.

## 시제품과 판정 방법

1. 기준 SHA에서 `output/` 아래 독립적인 세 입력을 만든다. 파일별 출처와 변환 내역을 남긴다.
   Git 원본 압축과 Cargo 1.93.1의 실제 포장 결과를 각각 측정한다. 압축 스트림 손상·잔여 바이트, 누락된 고지, 엔진의 CLI 의존 또는 한도 도달을 실패로 판정한다.
2. [기존 격리 소비 절차](../manual/crates_io_guide.md)에 따라 후보별 읽기 전용 로컬 레지스트리와 격리된 소비자를 쓴다.
   저장소 경로와 의존성 덮어쓰기 없이 체크섬·버전·잠금 파일을 대조한다. 공개 레지스트리에 게시하지 않는다.
   기본·최소·PDF 제외 Rust 소비, HWP/HWPX 읽기·저장·재열기, WASM 파사드 활성·비활성 빌드 및 동작을 확인한다.
3. 별도 설치 경로에 각 CLI를 `--locked`로 설치한다. 설치 조합별 의존 패키지와 전송량, 빌드 시간·캐시 조건, 설치한 실행 파일을 기록한다.
   같은 입력과 글꼴에서 도움말, 정상·잘못된 인자, JSON 구조와 값, 표준 출력·오류, 종료 코드를 대조한다.
   `rhwp mcp-serve`의 초기화, 도구·리소스 목록 및 문서 읽기, Gym 안내와 EOF 종료도 확인한다.
4. [루트 바이너리 계약](../../tests/support/root_binary_contract.rs)과 통합 테스트를 함께 이관할 순서를 결정한다.
   `tests/` 내 `env!`·`option_env!` 참조를 포함한 파일은 438개다. [두 bin을 함께 쓰는 검사](../../tests/agent_context_cost_contract.rs)와
   [환경 변수가 없으면 반환하는 검사](../../tests/cases/agent_provenance_skill_contract.rs)를 별도 대조한다.
   소유 패키지에서 검사를 실행하거나 명시적인 실행 파일 경로를 전달해 테스트가 조용히 생략되지 않도록 한다.
   개발 스크립트, CI, [릴리즈 빌드](../../.github/workflows/release-binary.yml)의 선택 패키지와 결과 파일명도 점검한다.
5. 모든 소비 계약을 통과한 안끼리 비교한다. 라이브러리 크기, CLI 단독·전체 설치 부담, 새 게시 단위 수와 실패 시 복구 비용으로 권고안을 정한다.
   기존 `cargo install rhwp --locked --bin rhwp`와 두 보조 명령에서 버전을 지정하거나 생략한 결과를 실측한다.
   0.9.x 호환 유지, 전환 공지, 엔진 선게시와 CLI의 엔진 버전 고정, 부분 실패 복구·직전 버전 재설치를 설계한다.
   실제 전환은 테스트 경로 확보 → 패키지 이관 → 소비자 검증 → 문서·배포 전환 순서로 분할하고 단계별 중단 조건을 남긴다.
