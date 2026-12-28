# #10991 4단계 — 설치 전환과 배포 절차 검증

2026-12-28 · [계획](../plans/task_m100_10991_impl.md) · [독립 소비](task_m100_10991_stage3.md)

## 패키지와 기준 커밋

`e762f4b60a`에서 [설치 안내](../../packaging/crates-io/README_PACKAGE.md), [명령 매뉴얼](../manual/cli_commands.md),
[배포 순서](../manual/crates_io_guide.md), [릴리즈 빌드](../../.github/workflows/release-binary.yml)를 갱신했다.
원본만 변경한 시험 커밋으로 사전 검사를 실행하면 CLI에 이전 안내서가 남아도 통과했다.
`f5f93ab03f`부터 사전 검사는 `--ref`가 지정한 Git 트리에서 문서 11개와 고지 2개의 원본·사본을 비교한다.
`mydocs/manual/agent_knowledge_map.md`의 원본만 바꾼 대조는 종료 코드 2로 차단하고, 동기화한 소스와 분리 전 기준은 통과했다.
빈 복제본에 13개 파일을 만든 뒤 원본을 하나씩 바꿨다. 매번 검사 실패를 확인했고,
`python3 scripts/sync_cli_resources.py --write`가 해당 사본만 고쳤다. 다시 실행할 때 바뀐 파일은 없었다.

[크기 대조](../report/assets/issue10991/sizes.tsv)와 [15개 패키지](../report/assets/issue10991/packages.tsv)는
Cargo 1.93.1, Linux x86_64에서 측정했다. 표의 단위는 바이트다.

| 대상 | Git 소스 압축본 | Cargo 압축본 | Cargo 압축본 증가 가능량 |
| --- | ---: | ---: | ---: |
| 분리 전 `dd9e1410c2` | 9,790,916 | 9,761,110 | 238,889 |
| 엔진 `f5f93ab03f` | 9,126,609 | 9,096,159 | 903,840 |
| CLI `f5f93ab03f` | 692,306 | 689,607 | 9,310,392 |

한도는 각각 10,000,000바이트 미만이므로 증가 가능량은 9,999,999에서 실제 크기를 뺐다.
엔진은 두 검사 중 더 엄격한 Git 소스 기준으로 873,390바이트까지 더 커질 수 있다.
분리 후 엔진과 CLI의 Cargo 압축본 합계는 9,785,766바이트로 분리 전보다 24,656바이트 크다.
라이브러리만 사용하는 경우 664,951바이트(6.81%) 줄었다.

## 모의 공급과 설치

[재현 절차](../report/assets/issue10883/README.md)의 Linux 환경과 [공개 입력](../report/assets/issue10883/inputs.tsv)을 사용했다.
이번에는 [소스 정책](../../packaging/crates-io/source-policy.json)과 [런타임 입력](../../packaging/crates-io/runtime-files.json)이 저장소에 있다.
시제품 패치나 임시 파일 목록을 적용할 필요가 없다.

1. `python3 scripts/crates_io_source_preflight.py --repo . --ref HEAD`에서 패키지 15개, 내장 파일 17개와 글꼴 7개를 확인했다.
   원장이 `reused`로 표시한 10개는 기존 아카이브와 인덱스, 지정 원본의 체크섬을 확인했다.
   `local` 5개는 의존 순서대로 `cargo package -p <이름> --manifest-path <매니페스트> --no-verify --registry crates-io`로 포장했다.
   저장소 밖의 소비 환경에서 검증할 수 있도록 Cargo의 crates.io 소스를 임시 읽기 전용 인덱스로 교체했다.
   각 파일의 SHA-256, 단일 gzip 스트림, 아카이브 항목, 정규화된 의존성과 잠금 파일을 대조했다.
2. 실제 명령과 외부 Rust·WASM 소비에 사용한 `e762f4b60a`와 검사 도구를 보완한 `f5f93ab03f`의
   15개 Git 압축본이 모두 바이트 단위로 같다. Cargo 압축본의 변경은 `.cargo_vcs_info.json`의 커밋과
   해당 패키지를 잠근 `Cargo.lock`의 체크섬에 한정됐다. 커밋과 체크섬을 각각 원장에 대조하고 다른 항목이 모두 같음을 확인했다.
3. 기존 `rhwp 0.9.3`과 구분하는 전환 시험에서만 별도 복제본의 제품 버전을 `0.10.0`, 차트를 `0.1.4`로 바꿨다.
   매니페스트, 의존 버전, 잠금 파일과 정책을 함께 맞췄다. 저장소의 실제 버전은 그대로다.
4. [전환과 복구 23건](../report/assets/issue10991/switch.tsv)에서 새 CLI가 없는 인덱스, 버전 미고정, 기존 설치와의 충돌을
   각각 확인했다. 표의 종료 코드 101은 각 원인에 해당하는 Cargo 오류 메시지까지 확인한 음성 대조다.

| 검사 | 관찰한 결과 |
| --- | --- |
| 새 엔진까지만 공급 | 새 CLI가 없다는 오류로 중단했다. 기존 세 명령을 계속 쓸 수 있었다. |
| `cargo install --locked rhwp --bin <이름>` | 세 경우 모두 최신 엔진을 선택해 실행 파일을 찾지 못했다. `--version '=0.9.3'`을 더하면 같은 세 명령이 설치됐다. |
| 구판 경로에 신판 설치 | Cargo가 세 이름의 충돌을 알렸다. 덮어쓰지 않았고 기존 파일의 해시도 그대로였다. |
| 별도 경로에 `rhwp-cli` 설치 | 세 명령을 한 번에 설치한 결과와 각각 `--bin`으로 설치한 결과가 명령별 SHA-256까지 일치했다. |
| `PATH`로 구판 → 신판 → 구판 전환 | 각 단계에서 세 명령이 실제로 선택한 경로와 버전을 확인했다. 구판 복구 후 세 파일의 해시와 `rhwp info hwp_table_test.hwp --json` 출력이 처음과 같았다. |

분리 전 엔진 압축본 1,977개 항목 중 1,726개가 남았다. 빠진 251개는 제품 Rust 소스 239개,
내장 문서 11개, 비게시 도구 소스 1개다. 압축본의 공통 Rust 소스는 모두 같고, CLI로 옮긴
소스 중 변경된 파일은 검사 글꼴 경로를 고친 `src/cli/outputs/raster.rs` 한 개다.

## 실제 배포 빌드와 자동화

- [배포 workflow](../../.github/workflows/release-binary.yml)의 변경이 `-p rhwp-cli` 한 곳뿐임을 기준 파일과 대조했다.
  Linux, macOS, Windows 각각 x86_64와 ARM64의 대상 6개, 실행 파일 이름, 압축 형식, 기존 채널을 유지했다.
  추가 두 명령은 단일 바이너리 배포물에 넣지 않았다.
- Linux x86_64에서 `cargo build --locked --release -p rhwp-cli --bin rhwp --features native-skia --target x86_64-unknown-linux-gnu`를
  실행했다. 실제 배포 프로필로 빌드한 실행 파일의 SHA-256은 `eac6ede51c9205059b1450823116de6cd48f0a47a9d56c114914ec4b1524700b`다.
  `rhwp-v0.9.3-linux-x86_64.tar.gz`로 묶고 [검증 도구](../../scripts/verify_release_binary.py)에
  [시험 문서](../../samples/issue2527_empty_linesegs.hwpx)를 전달했다. 압축을 푼 실행 파일에서 `rhwp v0.9.3`와
  PNG 내보내기, 794×1,123 크기를 확인했다. 다른 대상 5개는 배포 설정만 대조했다.
- 경로 240쌍과 workflow 계약 Node 240건·Python 379건, 패키지 사전 검사 52건, 기준 빌드 도구 8건이 통과했다.
  릴리즈, WASM, 벤치마크, CanvasKit 등 관련 Python 검사 252건도 통과했다. 검사 묶음별로 결과를 기록했다.
  변경한 workflow 5개의 actionlint에서 외부 ShellCheck와 Pyflakes는 사용하지 않았다. 복합 action은 YAML과 실제 빌드 명령을 확인했다.

## 독립 소비 재확인

`e762f4b60a`의 Cargo 압축본에서 세 명령을 한꺼번에 설치한 결과와 각각 설치한 실행 파일의 해시가 일치했다.
[명령 26종](../report/assets/issue10883/commands.tsv)과 [MCP 15건](../report/assets/issue10883/mcp.tsv)의 대조표는
분리 전 기록과 바이트 단위로 같았다. 출력에 포함된 PDF 시간과 메모리 수치는 [3단계](task_m100_10991_stage3.md)와 같은 방식으로 검사했다.

[외부 프로젝트 재검증](../report/assets/issue10991/consumer-final.tsv)에서는 Cargo 잠금 파일의 의존 항목 341개를 확인했다.
엔진과 관련 하위 패키지 14개가 지정된 체크섬을 가졌고, CLI와 글꼴 생성기는 의존 목록에 없다.
Rust 세 구성의 진단과 Chrome 159에서 실행한 WASM 두 구성의 내보내기·쪽수 결과가 3단계와 일치했다.
WASM 파일 해시는 빌드별로 따로 기록했다.
