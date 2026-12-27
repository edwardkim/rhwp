# rhwp-cli

HWP와 HWPX 문서를 읽고 변환하는 세 명령을 한 패키지로 설치합니다.
Rust 라이브러리를 사용할 때는 [rhwp](https://crates.io/crates/rhwp)를 의존성에 추가하세요.

| 명령 | 용도 | 사용 예 |
| --- | --- | --- |
| `rhwp` | 열기, 변환, 텍스트 추출과 MCP 서버 | `rhwp info input.hwp --json` |
| `rhwp-q` | 문서 구조와 쪽 설정 조회 | `rhwp-q page-def input.hwpx --section 0 --json` |
| `rhwp-agent` | 자동화용 문서 식별과 비교 | `rhwp-agent fingerprint input.hwp --json` |

## 소스에서 설치

Rust 1.93.1 이상과 [저장소](https://github.com/edwardkim/rhwp)의 잠금 파일을 사용합니다.
저장소 루트에서 다음 명령으로 별도 경로에 설치하세요.

```sh
cargo install --locked --path crates/rhwp-cli --root "$HOME/rhwp-next"
"$HOME/rhwp-next/bin/rhwp" --version
```

한 명령만 설치하려면 `--bin rhwp`, `--bin rhwp-q`, `--bin rhwp-agent` 중 하나를 추가합니다.
이 패키지는 대응하는 엔진 버전을 정확히 지정합니다. 해당 버전의 엔진과 CLI가 모두 게시된 후에는
`--path crates/rhwp-cli` 대신 `rhwp-cli --version "=<게시된 버전>"`을 사용합니다.

- PNG, 직접 PDF 출력, Sixel, Kitty에는 `--features native-skia`가 필요합니다.
- 기본 PDF 입력을 제외하고 주 CLI를 빌드할 때는 `--no-default-features --features wasm-api`를 사용합니다.
- 기존 0.9.3 CLI의 설치와 복구에는 `cargo install rhwp --version '=0.9.3' --locked --root "$HOME/rhwp-old"`를 사용합니다.
  이전 경로를 유지한 채 새 명령의 출력과 종료 코드를 먼저 확인하세요.

## 사용하기

```sh
rhwp capabilities
rhwp export-text input.hwpx --json
rhwp import-pdf input.pdf output.hwpx --resource-profile constrained --json
rhwp mcp-serve
```

[CLI 명령 안내](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/cli_commands.md)에서
파일 형식별 지원 범위와 글꼴 설정을 확인할 수 있습니다.
라이선스는 MIT이며 제3자 고지는 패키지의 `THIRD_PARTY_LICENSES.md`에 있습니다.
