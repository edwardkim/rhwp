# #10883 시제품 검증 재현

[포장·입력·실험 커밋 재현](../../../working/task_m100_10883_stage1.md)에서 만든 세 트리를 사용한다.
실제 배포·게시용 매니페스트로 이 패치를 적용하지 않는다. 아래 명령은 각 시제품의 읽기 전용 로컬 레지스트리에서만 실행한다.

## 실험 입력

- [패키지 원장](packages.tsv)과 [하위 패키지 원장](children.tsv)의 버전·체크섬을 확인한다. 기준 소스에 쓰인 PDF·SVG 백엔드 두 개도 로컬에서 포장한다.
- [입력 문서·글꼴](inputs.tsv)은 기준 커밋의 공개 표본이다. 실행 파일에서 읽는 리소스는 [실제 컴파일 입력](depinfo.tsv)을 참고한다.
- [A 패치](one.patch)와 [B 패치](three.patch)는 독립적인 복제본에 적용한다. 고정한 SHA에서 실험 패치의 파일과 잠금 파일을 함께 적용한다.
- Cargo 1.93.1과 Linux x86-64에서 각 구조마다 빈 `CARGO_HOME`을 만든다. 공용 `target/pr-review`를 사용하고 빌드는 순차 실행한다.
  제품 패키지의 합계는 [설치별 다운로드 수](install.tsv)와 다르다. 다운로드는 실험 서버가 보낸 `.crate` 본문 크기의 합이다. sparse 인덱스와 HTTP 헤더는 제외한다.

## 읽기 전용 공급

루프백의 임의 포트에 GET 전용 sparse 인덱스를 둔다. 사용자 홈의 Cargo 설정과 기존 공개 레지스트리 파일은 유지한다.
매 실험의 `CARGO_HOME/config.toml`에 아래처럼 지정한다. `PORT`는 실행 중인 로컬 서버의 포트로 바꾼다.

```toml
[source.crates-io]
replace-with = "local"
[source.local]
registry = "sparse+http://127.0.0.1:PORT/"
```

1. 외부 의존성은 공개 인덱스와 일치하는 로컬 캐시에서 공급한다. 루트 포장과 독립 소비 때는 기준 `Cargo.lock`에 있는 외부 패키지를 해당 버전 집합으로 제한했다.
   하위 패키지를 포장할 때는 각 하위 잠금 파일의 버전도 제공한다. 잠금 파일 또는 공개 캐시가 달라지면 다른 실험으로 구분한다.
2. 제품 이름·버전은 그 실험에서 생성한 파일만 공급한다. 각 레코드의 `cksum`은 실제 압축 파일의 SHA-256이다.
   Cargo가 정규화한 `Cargo.toml`의 일반·개발·빌드·대상별 의존성, 별칭, 선택 기능, 기본 기능 및 Rust 버전을 유지한다.
   레지스트리 v2 레코드에서 이름이 바뀐 의존성의 `name`은 별칭, `package`는 본래 이름이다. `dep:` 및 `?/`가 있는 기능은 `features2`에 둔다.
3. 같은 포트·같은 버전의 공급본을 바꾸지 않는다. 이번 비교에서 같은 버전으로 서로 다른 파일을 제공할 수 있는 이유는 저장소와 캐시를 구조별로 분리했기 때문이다.
   게시 토큰과 업로드 API는 필요 없다. 외부 소비자의 잠금 파일에서 엔진 체크섬을 다시 확인한다.

## 설치와 실행

설치 도중 캐시가 재사용될 수 있어 명령 순서를 고정한다. 앞 단계가 끝날 때까지 다음 단계의 Cargo 실행을 시작하지 않는다.
동일한 조건에서 포장과 명령 호환성을 확인하려고 다음 프로필을 사용했다. 배포 빌드의 시간·성능을 추정하는 데 쓰지 않는다.

```sh
export CARGO_BUILD_JOBS=5
export CARGO_PROFILE_RELEASE_OPT_LEVEL=0
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=128
export CARGO_PROFILE_RELEASE_DEBUG=0
export RUSTFLAGS="--remap-path-prefix=$CARGO_HOME=/cargo"
```

- `all`은 빈 설치 경로에 `cargo install "$pkg" --locked --version '=0.9.3' --root "$dest"`를 실행한다. 현행은 `rhwp`, A는 `rhwp-cli`, B는 `rhwp-cli` → `rhwp-q` → `rhwp-agent` 순이다. B의 세 호출은 공통 캐시를 쓴다.
- `single`은 각 구조의 기존 다운로드 캐시를 쓰고 별도의 빈 경로에서 `cargo install "$pkg" --locked --bin "$bin" --root "$dest"`를 실행한다. 세 구조에서 제품 순서는 주 CLI → 조회 → 에이전트다.
  공용 target에 다른 실험이 사이에 들어가면 다시 컴파일할 수 있다. 첫 실행의 빌드 수와 뒤따른 실행의 수를 구분한다.
- [명령별 판정](commands.tsv)은 같은 이름의 입력 파일을 현재 디렉터리에 놓고 실행한 결과다.
  성공 시 JSON을 파싱하고 종료 코드와 두 스트림을 대조한다. 존재하지 않는 파일은 표준 출력이 비고 오류에 파일명이 있어야 한다.
  PDF 가져오기는 실행마다 달라지는 `execution.observedPeakRssBytes`와 `execution.wallMillis`가 음이 아닌 정수인지 확인하고 [원래 값](pdf-run.tsv)을 보존한다.
  이 두 필드만 뺀 뒤 Python 3.12의 `json.dumps(result, sort_keys=True).encode()`로 비교한다. 나머지 행의 해시는 원시 바이트 기준이다.
- MCP는 JSON-RPC 요청 한 줄씩을 보내고 stdin을 닫는다. `initialize`는 `2025-06-18`, 빈 `capabilities`, `clientInfo` 이름 `lab`과 버전 `1`을 사용한다.
  첫 응답 직후 `notifications/initialized` 알림을 포함한다. [요청 순서](mcp.tsv)에 따라 0부터 ID를 매겨 응답 수·순서와 EOF 정상 종료를 확인한다.
  목록은 응답 한 줄 전체에서 줄 끝을 뺀 해시다. 읽기는 `contents[0].text`의 UTF-8 해시이며, 문서 11개는 원문과 비교하고 IR 스키마는 JSON으로 파싱한다.

## 전환 검증

- [외부 Rust·WASM 소비와 패키지 검사](consumption.md)에서 독립 프로젝트와 기능별 검사를 재현할 수 있다.
- [소스 경로와 CI 선택 조건](paths.md)은 제품 코드와 개발 도구를 옮기기 전에 바꿔야 하는 참조를 정리한다.
- [기존 차트 소스와 새 버전 구분](../../../working/task_m100_10883_stage3.md)에서 공식 배포본과 시제품을 나눠 검증한 순서를 확인할 수 있다.
