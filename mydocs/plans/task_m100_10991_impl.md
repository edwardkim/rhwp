# #10991 Rust 라이브러리와 세 CLI의 Cargo 패키지 분리 구현 계획

[이슈 #10991](https://github.com/edwardkim/rhwp/issues/10991) · 담당자 `edwardkim` · 2026-12-28
작업 브랜치 `task/10991-cli-package-split` · 기준 `upstream/devel` [`dd9e1410c2`](https://github.com/edwardkim/rhwp/commit/dd9e1410c2fe4d47f6f7d981c2e01a0a9ec87570)

## 목표와 범위

[#10883의 채택안 A](../report/task_m100_10883_report.md)를 적용한다. 루트에 Rust 라이브러리 `rhwp`를 유지하고
`rhwp-cli` 한 패키지에서 `rhwp`, `rhwp-q`, `rhwp-agent`를 설치할 수 있게 한다.
설계 시제품의 크기와 속도는 비교 자료다. 실제 이관 결과는 최종 커밋에서 다시 측정한다.

**첫 단계에서는 실행 파일을 옮기지 않는다.** 테스트가 실제 제품을 실행하고, 이동 전후의 경로에 같은 검사가 선택되는 것을 먼저 입증한다.
제품의 명령 동작과 공개 API, 검증 기준, 기존 0.9.x 설치본을 보존한다. 정식 버전 결정과 공개 레지스트리 게시는 정규 릴리즈에서 별도로 진행한다.

## 착수 시 확인한 상태

- [#7954](https://github.com/edwardkim/rhwp/pull/7954)가 정리한 [실행 파일 계약](../../tests/support/root_binary_contract.rs)은 자동 발견을 차단하고 네 진입점을 검사한다.
  [#10887](../pr/archives/pr_10887_review.md)의 테스트 자료 제외, [#10894](../pr/archives/pr_10894_review.md)의 PDF 의존성 보정은 유지한다.
- [#10990](../pr/archives/pr_10990_review.md)의 [실행 경로 목록](../report/assets/issue10883/tests.tsv)과 [소스 경로 목록](../report/assets/issue10883/test-source-paths.tsv)을 현재 추적 중인 Rust 테스트 파일 3,195개와 대조했다.
  컴파일 시점의 매크로 477곳이 438개 파일에 있고, 실행 시점에만 경로를 읽는 파일이 하나 더 있다.
  소스와 매니페스트를 직접 참조하는 38곳은 19개 파일에 있고 17개가 앞 목록과 겹친다. 합집합은 441개다.
  `tests/schema_version_registry_contract.rs`의 `src/main.rs` 안내 문자열은 읽기 경로 집계에서 제외하고 코드 이동 시 갱신한다.
- [240개 경로의 단독 변경 모의시험](../report/assets/issue10883/paths.md)을 반복했다. 이동만 하면 `document_io.rs`와
  `outputs/{mod,pdf,kitty,raster,sixel}.rs`에서 Native Skia가 빠진다. 이 중 문서 입력, 출력 모듈, PDF 세 곳은 Render Diff도 빠진다.
- [#10331](../pr/archives/pr_10331_review.md)에 포함된 [`44df47929b`](https://github.com/edwardkim/rhwp/commit/44df47929b)는 통합 검사 실행 위치를 바꿨다.
  현재 [빌드 작업](../../.github/workflows/build-nextest-archives.yml)에서 nextest 목록과 실행을 담당하고
  [후속 작업](../../.github/workflows/run-nextest-archives.yml)에서 예상·실행 건수를 대조한다. 아카이브 재배치 검증은 로컬에서 별도로 실시한다.

| 변경 전 점검 | 결과 |
| --- | --- |
| `python3 scripts/run-workflow-contracts.py` | 21개 파일, 379건 통과, 건너뜀 0건 |
| `node scripts/run-workflow-contracts.mjs` | 6개 파일, 235건 통과, 건너뜀 0건 |
| `node scripts/rust-test-suite-manifest.mjs --prepare` 후 Cargo 메타데이터 대조 | 자동 배정 28개와 독립 대상 20개, 합계 48개 |
| [대상 선택기](../../scripts/select-nextest-archive-targets.mjs)와 저장소의 기본 소요 시간 정책 | B·C·D·E 순서로 10·13·12·13개, 중복·누락 0개 |

배정 수는 현재 기본값을 이용한 관찰값이다. 실제 CI의 실행 시간 정책에 따라 구성은 달라질 수 있어 대상 집합과 실행 결과를 비교한다.

## 1단계 — 검사 경로 전환 준비

### 1-1. 경로에 따른 실행 판정

1. [실행 판정기](../../scripts/ci-impact-classifier.cjs), [정책 검사기](../../scripts/ci-impact-policy.cjs)와
   [Render Diff의 PR 경로](../../.github/workflows/render-diff.yml)를 함께 고친다.
   기존 경로와 `crates/rhwp-cli/<기존 경로>`, `tools/font-metric-gen/<기존 경로>`를 대조한다.
2. 기존 자동 수집 검사에 누락 사례를 먼저 추가한다. 변경 전 실패를 재현한 다음 단독 수정·생성·삭제·이름 변경과 무관한 파일을 확인한다.
   240쌍의 Rust, Native Skia, Render Diff, CodeQL 선택이 일치해야 한다. 새 패키지의 매니페스트와 실제 빌드 입력도 별도로 확인한다.
   기존 경로의 검사를 줄이거나 모든 CLI 변경에 렌더 검사를 추가하지 않는다.
3. 실제 워크플로와 판정이 어긋나면 이관을 멈춘다. CI 정책이 적용되는 기준 브랜치와 PR 소스의 차이를 확인하고,
   검증이 필요한 경로의 판정을 먼저 반영한다. 두 경로를 지원하는 동안 0.9.x 작업도 기존 검사를 유지한다.

### 1-2. 실행 파일과 소스 참조

1. 기존 패키지와 분리 패키지를 모두 대상으로, 빌드 준비 단계에서 Cargo의 JSON `compiler-artifact`를 읽는다.
   패키지 ID, bin 이름, 빌드 대상과 프로필이 일치하는 실행 파일을 선택한다. 실행 시점의 경로와 산출물의 일치 여부를 검사한다.
   PATH나 과거 빌드에 우연히 남은 동명 파일을 사용하지 않는다.
2. [두 명령을 함께 쓰는 검사](../../tests/agent_context_cost_contract.rs),
   [조회 명령](../../tests/cases/rhwp_q_dispatch_contract.rs),
   [경로가 없으면 성공하던 검사](../../tests/cases/agent_provenance_skill_contract.rs)로 먼저 검증한다.
   누락·중복·잘못된 패키지·오래된 파일은 실패해야 하고, 정상 실행에서는 명령이 실제로 출력한 JSON과 종료 코드를 대조한다.
3. 기존 테스트 위치와 문서 기준 경로는 유지한다. 자동 생성 suite, 독립 검사, Native 전용 검사, 로컬 단독 실행과 CI에서
   같은 실행 파일을 사용하도록 공통 경로를 전달한다. 테스트마다 Cargo를 다시 부르지 않는다.
   nextest 아카이브를 다른 디렉터리에 풀고 원래 경로가 없는 상태에서도 세 명령이 동작해야 한다.
4. 직접 참조를 분류해 `include_str!`, `#[path]`, 파일 읽기, 매니페스트 계약을 빠짐없이 검사한다.
   컴파일에 필요한 실제 경로 교체와 새 패키지 검사 적용은 파일을 옮기는 커밋에서 함께 한다.
   테스트의 기존 assertion과 실행 대상 집합을 보존한다. 단순 건수뿐 아니라 기존 검사별 실행을 대조한다.

## 2단계 — 패키지와 호출부 이관

- [기준 매니페스트](../../Cargo.toml)에서 엔진 0개, `crates/rhwp-cli` 3개, `tools/font-metric-gen` 1개로 bin을 분배한다.
  이름·경로·기능·자동 발견 차단과 비게시 도구의 `publish = false`, `dev-tools`를 검사한다.
  신규·교체 bin을 거부하는 음성 대조도 유지한다. 엔진은 CLI에 의존하지 않는다.
- 제품 CLI가 엔진의 정확한 버전을 사용하도록 한다. `wasm-api`, PDF, 웹 글꼴, Native Skia와 플랫폼 기능 전달,
  공개 `rhwp::agent`와 스키마를 확인한다. 엔진 전용·WASM 빌드는 `-p rhwp`로 대상을 구분한다.
- [소스 정책](../../packaging/crates-io/source-policy.json), [런타임 입력](../../packaging/crates-io/runtime-files.json),
  [빌드 호출부](../report/assets/issue10883/callers.tsv)와 [기준 빌드 추적](../../scripts/review_base_tools.py)을 맞춘다.
  MCP 내장 문서 11개의 원본 해시, Gym 종료 안내, 글꼴 및 라이선스 고지를 보존한다.

## 3단계 — 독립 소비와 품질 검증

- [로컬 검증 4.3](../manual/pr_review/local_validation.md#43-변경-범위별-기본-검증)에 따라 Rust lint, 집중·전체 회귀,
  Native Skia, WASM과 대상 플랫폼 검증을 수행한다. 현재와 변경 후의 테스트 목록과 실제 결과를 대조한다.
- [소스 사전 검사](../../scripts/crates_io_source_preflight.py)와 [격리 소비 절차](../manual/crates_io_guide.md)를 적용한다.
  각 패키지의 Git 소스 압축본과 실제 `.crate`가 모두 10,000,000바이트 미만이어야 한다.
  차트 등 기존 게시본과 달라진 의존 패키지의 소스 및 잠금 파일을 대조한다.
- 저장소 밖에서 경로 덮어쓰기 없이 개별·전체 설치, [명령 26종](../report/assets/issue10883/commands.tsv),
  [MCP](../report/assets/issue10883/mcp.tsv), Rust와 브라우저 WASM 소비를 재검증한다.
  설치본의 인자, JSON, 표준 출력·오류, 종료 코드, 문서 열기·저장·재열기 결과를 비교한다.

## 4단계 — 사용자 전환과 복구 준비

[설치 안내](../../packaging/crates-io/README_PACKAGE.md)와 [CLI 매뉴얼](../manual/cli_commands.md)을 맞춘다.
[바이너리 릴리즈](../../.github/workflows/release-binary.yml)는 `-p rhwp-cli --bin rhwp`를 사용하고 기존 OS별 파일명과 배포 채널을 유지한다.
별도 설치 위치에서 0.9.x 버전 고정, 의존 패키지 → 엔진 → CLI 순서의 모의 게시, 부분 실패와 구판 복구를 확인한다.
정식 패키지 이름의 가용성과 소유권은 게시 전에 다시 확인한다.

## 운영과 중단 조건

- 2026-12-28 00:09 KST에 `edwardkim`으로 확인한 `devel`의 필수 검사는 `Build & Test`다.
  변경 전 [CI 성공](https://github.com/edwardkim/rhwp/actions/runs/52125747797)과 [실패](https://github.com/edwardkim/rhwp/actions/runs/52054988457),
  [Render Diff 성공](https://github.com/edwardkim/rhwp/actions/runs/52119806389)과 [실패](https://github.com/edwardkim/rhwp/actions/runs/51795411175)를 비교 기준으로 둔다.
- [GitHub 운영 절차](../manual/github_operations.md)에 따라 경로 필터는 O2, 실행 명령을 포함하는 작업은 O3로 검증한다.
  YAML·actionlint와 기존 Python·Node 계약을 실행한다. 권한, 보호 규칙, 배포 환경과 수동 실행 설정은 유지한다.
- 검사나 산출물이 누락되면 다음 단계로 넘어가지 않는다. 경로 판정 변경과 실행 경로 변경은 별도 커밋으로 나눈다.
  문제가 생기면 코드 이관을 먼저 되돌리고 기존 실행 파일이 복구된 뒤 판정 변경을 되돌린다.
  원격 제출·병합은 별도 승인 후 진행하고, CI 변경의 후속 기록은 [옵션 2](../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 따른다.
