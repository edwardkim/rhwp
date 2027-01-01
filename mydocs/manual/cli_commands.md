---
kind: canonical
status: active
canonical: mydocs/manual/cli_commands.md
last_verified: 2026-11-01
---

# rhwp CLI 명령어 매뉴얼

별도 조회 도구의 하위 명령·기존 rhwp-q-* 이관은 [rhwp-q 매뉴얼](rhwp_query_cli.md)을 따른다.

`rhwp` 바이너리의 전체 명령을 정리한다. 권위 출처는 [명령 디스패치](../../crates/rhwp-cli/src/main.rs)이며,
`rhwp --help`와 본 문서를 함께 현행화한다.

개발 브랜치의 [rhwp-cli](../../crates/rhwp-cli/README.md)는 `rhwp`, `rhwp-q`, `rhwp-agent`를 제공한다.
빌드하려면 저장소 루트에서 `cargo build --locked -p rhwp-cli --bins`를 실행한다.
기존 게시본만 필요하면 `cargo install rhwp --version '=0.9.3' --locked --bin rhwp`로 버전을 고정한다.

```
rhwp <명령> [옵션]
rhwp --help        # 도움말
rhwp --version     # 버전
```

## 도움말 탐색

`rhwp --help`는 짧은 최상위 index다. 공개 명령과 `내부 개발·회귀 명령`을 **각각 명령
이름순**으로 표시하며, dispatch-only 명령은 아직 사람용 호출 계약이 없으므로 표시하지
않는다. 목록에서 명령을 찾은 뒤 그 명령의 상세 도움말을 연다.

```bash
# 최상위 명령 인덱스
rhwp --help

# 한 명령의 위치 인자, 옵션, 입출력·종료 계약
rhwp export-png --help
rhwp dump-extents --help

# 계층형 명령의 하위 명령 인덱스(이름순)
rhwp edit --help
rhwp inspect --help

# 한 하위 명령의 상세 도움말
rhwp edit insert-row --help
rhwp inspect hidden-text --help
```

- `rhwp <명령> --help`와 `rhwp <그룹> <하위명령> --help`는 stdout에 성공적으로 도움말을
  출력하고 종료한다. 모든 capabilities 선언 경로는 공통으로 `사용법`, `옵션`, `예시` 절을
  가지며, 기존의 장문 계약은 그 아래 `세부 설명`으로 보강한다.
- `rhwp edit --help`와 `rhwp inspect --help`는 현재 지원하는 하위 명령을 빠짐없이 이름순으로
  표시하는 인덱스이며, 최상위 `rhwp --help`에는 이 계층을 중복 나열하지 않는다.
- 자동화가 사람이 읽는 도움말을 파싱해서 명령 목록을 얻으면 안 된다. 기계 판독용 목록과
  입출력 계약은 `rhwp capabilities`를 사용한다.

> 빌드: `cargo build --release` 후 `./target/release/rhwp`, 또는 개발 중 `cargo run -p rhwp-cli --bin rhwp -- <명령>`.
> 네이티브 빌드/실행은 항상 로컬 cargo 사용(Docker 는 WASM 전용).

공통 옵션(다수 export 명령):
- `-o, --output <폴더>` — 출력 폴더 (기본 `output/`)
- `-p, --page <번호>` — 특정 페이지만 (0부터). 생략 시 전체
- `--profile <프로필>` — 출력 프로필: `screen` | `print` | `high-quality` | `fast-preview`
  (export-svg / export-png / export-pdf / export-sixel / export-kitty 지원)
- 옵션은 파일 앞뒤 어디에 와도 된다 (#3359 — export-svg/png/pdf/markdown/render-tree/
  doclang, export-structure/export-tables 와 동일 규약). 파일 positional 을 두 번 주면 exit 2.

**프로필 의미론** — 편집 시각 요소(#2225 그림 미지정 placeholder 등)의 표시 여부를 가른다:

| 프로필 | 편집 시각 요소 | 용도 |
|--------|---------------|------|
| `screen`, `fast-preview` | **표시** — 그림 미지정 placeholder 를 점선 테두리+아이콘으로 렌더 | 편집기/미리보기 등가 |
| `print`, `high-quality` | **억제** — 한컴 인쇄 동작과 동일하게 미출력 | 인쇄 등가 산출물 |

> 한컴은 그림 미지정 placeholder 를 편집기에서만 표시하고 인쇄(및 인쇄 등가
> 출력)에서는 미출력한다 — rhwp 의 인쇄 등가 프로필이 이 계약을 따른다.

## Kitty graphics 출력

Kitty graphics를 지원하는 터미널에서
`rhwp export-kitty 문서.hwp --page 0 --width 360`으로 첫 쪽을 표시한다.
`rhwp export-kitty 문서.hwp -o output/kitty --width 720`은 전체 쪽을 `.kitty` 파일로 저장한다.
기본 stdout은 첫 쪽만 표시하고, `-p 2`를 지정하면 세 번째 쪽을 선택한다.
흰 배경 PNG의 색을 유지하며 `native-skia`가 필요하다. 기본 빌드만으로는 사용할 수 없다.
그래픽은 stdout, 진단은 stderr이며 `--json`은 지원하지 않는다.
빌드·옵션·종료 코드·kitty/WezTerm SSH·원격 한글 폰트 설정은
[Kitty 출력 가이드](export_kitty_command.md)를 따른다.

## Sixel 출력

Sixel을 지원하는 terminal에서 한 쪽을 바로 표시하려면
`rhwp export-sixel 문서.hwp --page 0 --width 360`을 사용한다.
`rhwp export-sixel 문서.hwp -o output/sixel --width 720`은 전체 쪽을 파일로 저장한다.
`-p 2`를 함께 지정하면 세 번째 쪽만 저장한다.
기본 첫 쪽만 stdout에 출력하며 흰 배경·256색으로 변환한다. `native-skia`가 필요하다.
옵션·종료 코드·terminal/SSH 검증은 [Sixel 출력 가이드](export_sixel_command.md)를 따른다.

### 터미널 출력에서 글자가 보이지 않을 때

Sixel과 Kitty 모두 **렌더링 호스트에 글꼴이 필요**하다. SSH이면 원격에 글꼴을 공급하고
`--font-path /실제/글꼴/디렉터리` 또는 개별 글꼴 파일을 지정한다. 여러 경로는 옵션을 반복한다.
표·그림이 보이는데 한글만 비면 로컬 터미널 글꼴 설정부터 바꾸지 말고 이 경로를 확인한다.
글꼴 공급 뒤 `.six`·`.kitty` 저장 파일도 다시 생성한다.
수식은 본문과 별도의 face를 사용할 수 있다. 문서가 `HYhwpEQ` 또는 `HancomEQN`을
사용하면 해당 `HYHWPEQ.TTF`·`HancomEQN.ttf`도 같은 방법으로 공급한다.
실행 예시는 [Sixel 글꼴 설정](export_sixel_command.md#한글이나-일부-글자가-보이지-않을-때)과
[Kitty 글꼴 설정](export_kitty_command.md#ssh와-실제-터미널-확인)을 따른다.

## PDF 가져오기 (기본 포함)

`rhwp capabilities`의 `pdfImportSupport`에서 현재 바이너리의 `enabled`·`jbig2`·`jpeg2000`·
`icc`·`boundedXrefRecovery`를 확인합니다. 0.9.0 준비 소스는 JBIG2·JPEG 2000·
ICC를 기본 포함하고 예산 있는 xref 복구를 제공합니다. 실제 배포 산출물은 지원 조회로 확인합니다.
설치·개발용 제외 빌드·실패 진단은 [PDF 이미지 코덱 가이드](pdf_image_codecs.md)를 따릅니다.
성공한 가져오기의 `diagnostics.pdfImportSupport`도 같은 정보를 제공합니다.

기본 빌드에 포함된 `pdf-import`로 PDF를 공통 Document IR로 가져와 HWPX 또는 HWP로 저장한다.
devel에서 함께 구현하는 기능이며, parser 전체 할당 경계는 아직 미입증이다.
기본 요청 정책은 입력 64 MiB, 가져올 쪽 최대 1,024개다. 원본 쪽 인덱스는 선택 쪽수와
분리하며, page tree의 유한한 참조 방문 예산 안에서 검증한다. 128쪽 이후를 선택할 수도 있다.
선택하지 않으면 전체 쪽을 가져오므로 1,024쪽을 초과하는 원본에는 선택 범위를 지정한다.
실제 operator·decoded·그림·자원 ID 등 다른 요청 한도도 적용한다. Standard Security R2–R6
암호화 PDF는 열기 암호로 인증한 뒤 가져온다. 빈 열기 암호로 인증되는 문서는 입력 없이 열린다.
JBIG2·JPEG 2000·ICC CMM과 손상 파일 복구의 제한은
[보안 제한과 기능 사용 범위](security_feature_limits.md)에 정리했다.

```bash
cargo build --locked --profile release-test -p rhwp-cli --bin rhwp \
  --target-dir "${rhwp_review_target_dir:?기본 작업공간의 공용 target/pr-review 절대 경로를 지정하세요}"

# 전체 쪽
rhwp import-pdf input.pdf output.hwpx --json

# 열기 암호가 있는 PDF: stdin 첫 줄로 암호 전달
rhwp import-pdf protected.pdf output.hwpx --password-stdin < password.txt

# 원본 1·7·8쪽을 순서대로 가져오기: 0-based, 범위 양 끝 포함
rhwp import-pdf input.pdf selected.hwp --source-pages 0,6-7 --json

# 원본 문자·클립·표 후보를 포함한 로컬 상세 진단
rhwp import-pdf input.pdf review.hwpx --json --table-inference

# 본문 문단을 구역 본문 흐름(다단·단/쪽 나누기)으로 가져오기
rhwp import-pdf input.pdf editable.hwpx --layout editable --json

# 작은 자원 환경과 프로필 이내의 명시적 한도
rhwp import-pdf input.pdf selected.hwpx --resource-profile constrained --json
rhwp import-pdf input.pdf result.hwpx --resource-limits limits.json --json
```

- 입력 암호는 기존 `--password` 또는 `--password-stdin`을 사용한다. 암호 미입력은
  `PDF_PASSWORD_REQUIRED`, 오입력은 `PDF_PASSWORD_INVALID`다. 실패 시 기존 출력 파일을 유지한다.
  인증된 사용자·소유자 암호 모두 허용하며 PDF의 복사·편집 권한 플래그로 추가 차단하지 않는다.
  결과는 새 편집 문서이며 PDF 암호를 결과 파일의 저장 암호로 자동 설정하지 않는다.
  공개키 방식과 혼합/Identity crypt filter 조합 등 미지원 방식은 `PDF_ENCRYPTION_UNSUPPORTED`다.
- 입력·출력 위치 인자 두 개가 필수이며 출력 확장자는 `.hwpx` 또는 `.hwp`다.
  `--source-pages`·`--json`은 위치 인자 앞뒤에 둘 수 있다.
- `--resource-profile standard|constrained`와 `--resource-limits <JSON 파일>`로 요청·실행 한도를
  지정한다. 생략하면 standard다. 설정·유효값·Linux 감독과 다른 host의 경계는
  [PDF 자원 정책](pdf_resource_policies.md)을 따른다. 별도 작업자의 성공 뒤에 출력 파일을 교체한다.
- 쪽 선택 생략은 전체 쪽이다. 목록은 엄격히 증가해야 하며 중복·역순·빈 항목·범위 초과와
  미지/중복 옵션은 exit 2다. `--page`는 렌더 출력 옵션이므로 이 명령에서 사용하지 않는다.
- 읽기·PDF 처리·저장 실패는 exit 1, 성공은 exit 0이다. 실패하면 stdout은 비어 있고
  stderr에 원인을 출력한다. 기존 검증 명령의 exit 3/4 의미는 바꾸지 않는다.
- 원본과 같은 파일(심볼릭 링크, Unix hard link 포함)은 거부한다. 모든 선택 쪽을 처리·직렬화한
  후 같은 폴더의 임시 파일을 원자적으로 교체한다. 처리/교체 실패 시 기존 출력 파일을 보존한다.
- `--json` 성공 봉투는 `schemaVersion`, `source`, `output`, `format`, `bytes`, `pageCount`,
  `diagnostics`, `resourceProfile`, `execution`과 출처 표지를 포함한다.
  `diagnostics.pages`의 `sourcePage` → `outputSection`은
  원본 쪽과 가져온 구역의 0-based 대응이며 `pageCount`는 Core가 조판한 쪽수다. 이 둘을 동일한
  값으로 가정하지 않는다. `paragraphPolicy`, `warnings`, `parserAllocationBoundsProven=false`도
  진단에 남긴다. 원본 좌표를 담는 `diagnostics.pages`는 비신뢰 문서 파생 필드로 표시한다.
- `diagnostics.pages[].tableInference`는 후보 수·검출/생성 보류 이유를 요약한다.
  `--table-inference`는 `--json`과 함께 사용하며 원본 문자, 초기 내용 묶음, 클립과 paint,
  후보별 지역 축의 상세 근거를 추가한다. 작성 당시 셀 구조의 정답을 의미하지 않는다.
  원본 문자가 포함되므로 로컬 검토용이며 자료 공개 여부는 별도로 판단한다.
  WASM `HwpDocument.importPdf(bytes, { includeTableInference: true })`도 같은 진단을 반환한다.
- `--layout`은 인식한 본문 문단의 배치를 고른다. 생략하면 `fidelity`다.
  - `fidelity`: 인식한 본문 영역마다 위치 고정 글상자 하나를 둔다. 쪽 모양은 원본 좌표를
    따르지만, 문단은 영역 경계에서 끝난다.
  - `editable`: 본문 문단을 구역의 본문 흐름으로 옮긴다. 쪽 여백과 단 정의는 관측한 글자
    범위에서 정하고, 원본 쪽마다 쪽 나누기, 단마다 단 나누기를 둔다. 단·쪽 경계에서 끊긴
    문단은 하나로 잇는다. 여러 단에 걸친 띠, 쪽마다 같은 높이에 반복되는 짧은 머리·꼬리
    글자, 단 밖의 글자, 표·그림·선은 쪽에 고정된 개체로 남는다.
  - `diagnostics.layout`에 선택한 배치를 기록한다. `editable`이면 `diagnostics.editableLayout`에
    구역별 단 수·여백·이어 붙인 문단 수를 함께 남긴다.
  - WASM `HwpDocument.importPdf(bytes, { layout: "editable" })`와 MCP `hwp_import_pdf`의 `layout`도
    같은 값을 받는다.
- 출력 암호 설정 옵션은 이 명령에서 거부한다. 입력 열기 암호는 위와 같이 지원한다. 출력 암호가 필요하면 생성된 파일에 `convert` 또는
  `export-hwpx`의 암호 옵션을 사용한다.
- `--no-default-features --features wasm-api`로 PDF만 제외한 CLI 빌드에도 도움말·capabilities는 보이며 `available=false`, 실행은
  `PDF_IMPORT_DISABLED`(exit 1)다. `capabilities.formats.read`에는 feature-on일 때만 PDF를 넣는다.

feature-on에서는 기존 `info input.pdf --json`, `export-svg input.pdf`,
`export-hwpx input.pdf output.hwpx`, `convert input.pdf output.hwp`도 **전체 쪽** 공통 로더를 쓴다.
선택 쪽은 `import-pdf`로 저장한 뒤 기존 조회·렌더 명령을 사용한다.
MCP `hwp_import_pdf`도 같은 CLI를 사용한다. 필수 인자는 `path`·`output`이며 선택 문자열
`sourcePages`의 문법은 `--source-pages`와 같다. 선택 문자열 `resourceProfile`·`resourceLimits`는
각각 `--resource-profile`·`--resource-limits`에 전달한다. 별도 파싱·변환 구현은 두지 않는다.

## 비밀번호 보호 HWP

HWP5 FileHeader의 `encrypted` 플래그와 `EncryptVersion=4`가 설정된 문서, 또는
압축된 HWP3 암호 문서는 전역 비밀번호 옵션으로 연다. 일반 HWPX 읽기와
암호화 HWPX 복호화는 별도 기능이며, 현재 입력 지원 상태는 다음과 같다.

| 입력 형식 | 현재 상태 | CLI 동작 |
|-----------|-----------|----------|
| 암호화되지 않은 HWP5 | 지원 | 기존 명령 사용 |
| HWP5 비밀번호 암호화, EncryptVersion 4 | 읽기 지원 | `--password` 또는 `--password-stdin` 필요 |
| HWP3 비밀번호 암호화, 압축 본문 | 읽기 지원 | `--password` 또는 `--password-stdin` 필요 |
| HWP3 비밀번호 암호화, 비압축 본문 | 미지원 | 비밀번호를 시도해도 종료 코드 1 |
| HWP5 EncryptVersion 1~3 | 미지원 | 비밀번호를 시도하지 않고 종료 코드 1 |
| 암호화되지 않은 HWPX | 지원 | 기존 HWPX 파서 사용, 비밀번호 옵션 불필요 |
| 암호화 HWPX(ODF `encryption-data`, AES-256-CBC/PBKDF2) | 읽기 지원 | `--password` 또는 `--password-stdin` 필요 |
| 암호화 HWPX(그 외 ODF 암호화 계약) | 미지원 | 지원하지 않는 암호화 방식으로 종료 코드 1 |
| PDF Standard Security R2–R6 | 읽기·가져오기 지원 | 빈 열기 암호는 자동 인증, 그 외에는 `--password` 또는 `--password-stdin` |
| PDF 공개키 암호화·혼합/Identity crypt filter 조합 | 미지원 | `PDF_ENCRYPTION_UNSUPPORTED`로 종료 코드 1 |
| DRM(Fasoo/SoftCamp 등) | 미지원 | 비밀번호 암호화와 다른 보호 방식 |

```bash
# 권장: 비밀번호를 프로세스 인자에 남기지 않는다.
rhwp info protected.hwp --password-stdin < password.txt

# 간편 방식: 셸 기록이나 프로세스 목록에 값이 노출될 수 있다.
rhwp --password '문서비밀번호' export-text protected.hwp -o output/
```

- `--password <값>`과 `--password-stdin`은 명령 앞뒤 어느 위치든 한 번만 지정할 수 있다.
  `--password-stdin`은 Windows PowerShell/.NET pipe가 붙인 UTF-8 BOM도 인코딩 표식으로
  처리하므로, 권장 stdin 전달 방식으로도 정상 비밀번호를 그대로 사용할 수 있다.
- 비밀번호가 없으면 종료 코드 2, 틀리면 종료 코드 1이다. 지원하지 않는 HWP5
  EncryptVersion 또는 비압축 HWP3 암호 본문은 종료 코드 1로 거부한다.
- 일반 열기·내보내기·변환 명령과 `dump-records`가 이 옵션을 사용한다.
  `export-doclang`의 보호 문서 거부 정책과 미리보기만 읽는 `thumbnail`에는 적용하지 않는다.
- `convert`와 `export-hwpx`는 `--output-password <값>` 또는 `--output-password-stdin`을 받으면
  각각 HWP5 EncryptVersion 4와 ODF AES-256-CBC/PBKDF2 HWPX로 저장한다. 입력 암호와 출력 암호는
  독립적이므로 복호화·재암호화가 가능하다.
- 두 stdin 옵션을 함께 쓰면 stdin 첫 줄은 입력 암호, 둘째 줄은 출력 암호다. `--output-password`는
  프로세스 목록과 shell history에 값이 남을 수 있으므로 `--output-password-stdin`을 권장한다.
- 출력 암호는 `convert`/`export-hwpx`의 `--verify`, `--verify-pages` 재열기에도 사용한다. PDF와
  기타 내보내기 명령에는 파일 형식 암호 저장을 제공하지 않는다.

## 종료 코드 (#2707)

스크립트·CI·에이전트가 성공 여부를 판정하는 계약이다.

| 코드 | 의미 | 예 |
|---:|---|---|
| 0 | 성공 | 요청한 페이지를 모두 내보냄 |
| 1 | 런타임 실패 — 읽기·파싱·렌더·쓰기 | 입력 파일 없음, 파싱 실패, 출력 저장 실패 |
| 2 | 사용법 오류 — 인자 없음, 알 수 없는 옵션/명령, 페이지 범위 초과 | `rhwp export-svg` (인자 없음), `--fontpath` 오타 |
| 3 | 검증·판정 실패 | `convert` / `export-hwpx` 의 `--verify` (아래 §3), `ir-diff --json`, `layout-anomaly --strict`, 계획 단언·영수증 재현·정책 게이트 불일치 |
| 4 | `--verify-pages` 페이지 수 불일치 | `convert` / `export-hwpx` 전용 (아래 §3) |
| 5 | 검사 미완료 — 작업 상한까지 문제를 찾지 못함 | `export-pdf --preflight` 전용 |

- 알 수 없는 명령·옵션은 **경고 후 진행하지 않고** 즉시 2로 끝난다. 안내는 stderr 로 나간다.
- **정형 수복 줄 (#4220 T4)** — 사용법 오류(2) 중 다음 호출이 결정론적으로 정해지는
  부류(임계 내 오타의 확신 교정, 명령 누락 → `capabilities`)에서는 stderr **마지막 줄**에
  `수복: {"nextCall":{"name":...,"subcommand"?,...,"why":...}}` 한 줄이 붙는다. `nextCall` 어휘는
  MCP 오류 봉투(R72)와 같고, `name` 은 반드시 실존 명령이다. 애매한 경로(임계 밖 오타,
  하위 명령 누락)와 런타임 실패(1)에는 이 줄 자체가 없다 — 오제안 0. stdout 은 여전히
  0 바이트다. 소비자는 "마지막 `수복: ` 줄 하나"만 파싱하면 된다
  (계약: `tests/nextcall_cli_contract.rs`).
- 페이지 단위 내보내기 명령의 "N개 … 완료" 메시지는 **실제로 저장에 성공한 개수**다.
  한 장이라도 실패하면 종료 코드는 1이다.
- `export-png` 는 `native-skia` feature 없이 빌드된 바이너리에서 2로 끝난다(기능 부재).

---

## 1. 내보내기 (Export)

쪽별 산출 파일 이름은 `<원본 stem>_<NNN>.<확장자>`(한 쪽이면 `<원본 stem>.<확장자>`)다.
`export-svg`·`export-png`·`export-text`·`export-markdown`(이미지 폴더 `_assets` 포함)·
`export-kitty`·`export-sixel`·`thumbnail`·`export-pdf` 기본 이름은 접미사·확장자를 보존한 채
전체가 255바이트(ext4·APFS 이름 한도) 안에 들도록 stem 을 UTF-8 문자 경계에서 줄인다(#9010).
같은 입력이면 같은 이름이다.

### `export-svg <파일> [옵션]`
HWP/HWPX → SVG.
- `--json` (#3287): 산출물 **매니페스트**를 stdout 에 JSON 으로 출력한다(렌더 동작 무변경).
  `{"schemaVersion":"1.0","source","format":"svg","backend":"layer|legacy","outputDir","pageCount","renderedCount","overflowCellLines","pages":[{"page","path","bytes","overflowCellLines"}]}`
  `backend`은 기본 production 경로의 `layer` 또는 명시적 compatibility 진단 경로의
  `legacy`이므로 자동화가 두 artifact를 혼동하지 않는다.
  기본 출력(사람용 진행 메시지)은 무변경이며, `--json` 모드에서는 stdout 에 JSON 만 나간다.
  `search --json`(#3283)과 조합하면 **찾은 페이지만 렌더해 VLM 에 넘기는** 루프가 닫힌다.
  - `overflowCellLines` (#3668): 셀 안 줄의 윗변이 쪽 하단 밖에 그려져 **보이지 않는 줄 수**
    (`LAYOUT_OVERFLOW_CELL` 진단과 같은 조건). top-level 은 문서 합계, `pages[]` 항목은
    페이지별 카운트다. 0 이 아니면 그 페이지의 셀 콘텐츠 일부가 소실 렌더된 것이다 —
    #3236 계열(분할 대신 통짜 배치 후 clip) 조사의 1차 신호. 원장 게이트는
    [`local_validation.md` 4.3.1](pr_review/local_validation.md#431-새-hwphwpx-fixture의-baseline-등록--코퍼스-래칫-여섯) 참조.
- `-o`, `-p` (공통)
- `--show-para-marks` — 문단부호(↵/↓)
- `--show-control-codes` — 조판부호(문단부호 + 개체 마커)
- `--annotate-metric-font` — 배치 폭 계산에 쓴 내장 메트릭 face 를 각 `<text>`의
  `data-metric-font` 와 루트 `<svg>`의 `data-rhwp-metric-fonts`(쉼표 목록)로 주석 (#4709).
  임베드 호스트의 폰트 설치 확인·대체 폰트 자간 보정용. 레이아웃 불변, 기본 꺼짐.
  WASM 은 `setAnnotateMetricFont(true)` 후 `renderPageSvg`.
- `--debug-overlay` — 디버그 오버레이(문단/표 경계 + 인덱스 라벨)
- `--respect-vpos-reset` — LINE_SEG vpos=0 리셋을 단/페이지 강제 경계로 처리
- `--compat 2022|2024` — 목표 한글 조판 세대(기본 `2022`). 아래 [조판 세대](#조판-세대-compat)
- `--show-grid[=Nmm]` — 격자 오버레이(기본 1mm, 예 `--show-grid=3mm`)
- `--grid-origin=X,Y|auto` — 격자 종이 기준 위치(예 `--grid-origin=15mm,20mm`)
- `--font-style` — `@font-face local()` 참조 삽입(폰트 데이터 미포함)
- `--embed-fonts` — 폰트 서브셋 임베딩(사용 글자만 base64)
- `--embed-fonts=full` — 폰트 전체 임베딩
- `--font-path <경로>` — 폰트 탐색 경로(여러 번 지정 가능)
- `--backend layer|legacy` — 기본값은 canonical `layer`. `legacy`는 migration 중
  `PageRenderTree → SvgRenderer` 출력을 명시적으로 비교하는 compatibility/diagnostic 전용이며
  `--profile`·`--font-style`·`--embed-fonts`와 함께 사용할 수 없다.
- `--profile <프로필>` — layer 출력 프로필(공통 옵션 참조). 생략 시에도
  `render_page_svg_native`가 `RenderProfile::Screen`의 `PageLayerTree`를 직접 재생한다.
  인쇄 등가 산출물이 필요하면 `--profile print`(또는 `high-quality`)를 명시한다.
  `--print-job-context <JSON 파일>`은 인쇄 프로필에서 작업별 자동 바닥글과 그림 테두리 출력을 재현한다.
  JSON의 `fileName`에는 인쇄 작업의 파일명만, `printedAt`에는 시간대가 포함된 RFC 3339 일시를 넣는다.
  한컴 인쇄본에서 폭 0의 실선 그림 테두리를 장치 한 픽셀 너비로 채우고 외곽선을 따로
  긋지 않은 경우에는 선택 항목 `"fillOnlyHairlinePictureBorders": true`를 추가한다.
  이 설정은 자동 바닥글이 꺼져 있어도 적용한다. 묶음 밖의 일반 그림에만 적용하며,
  명시한 선 너비와 화면 출력은 유지한다. 생략하거나 `false`로 지정하면 기본 인쇄 방식을 쓴다.
  font style/embedding도 같은 screen layer tree를 소비하며, production routing은
  `RHWP_RENDER_PATH` 같은 환경변수로 legacy backend를 고르지 않는다.
  **제약**: `--font-style`/`--embed-fonts` 와 함께 사용할 수 없다(오류 종료).

### `export-png <파일> [옵션]` *(native-skia feature 필요)*
HWP/HWPX → PNG(Skia raster, AI 파이프라인/VLM 연동). 상세: [export_png_command.md](export_png_command.md)
- `-o`, `-p`, `--font-path` (공통/폰트). `-p`는 0부터 시작하며 여러 번 지정할 수 있다.
  - Native는 `--font-path`·`RHWP_FONT_PATH`의 `ttf`·`otf`·`ttc`를 경로 순서대로 최대 256개,
    파일 하나 32 MiB까지 싣는다. 파일은 복사하지 않고 매핑해 공유하므로 전체 바이트 합계 제한은
    없다(#8597). 한도를 넘어 싣지 않은 파일은 stderr에 `WARN: Native 글꼴 ...`과 이유를 남긴다.
- `--json` — 전체 쪽수와 실제 PNG 경로·bytes·출력 backend/profile의 JSON manifest만 stdout에 출력.
- `--metadata-only` — PNG를 만들지 않고 전체 쪽수 JSON만 출력.
- `--render-tree-output <폴더>` — 같은 문서·글꼴 환경의 선택 쪽 render tree를 함께 저장.
- `capabilities --mcp`의 `hwp_export_png`는 원본·출력 폴더를 받아 같은 JSON 계약을 사용한다.
  `requiresFeature: native-skia`와 현재 빌드의 `available`을 함께 확인한다.
- `--scale <배율>` (기본 1.0), `--dpi <값>`(pHYs 메타 + scale 자동), `--max-dimension <픽셀>`(longest edge)
- `--vlm-target <프리셋>` — claude / gpt4v-low / gpt4v-high(gpt4v) / gemini / qwen-vl(qwen) / llava
- `--profile <프로필>` — **기본 `screen`**. 인쇄 비교에는 `--profile print`를 명시한다.
  Print에서는 편집 화면 안내문·미지정 그림 placeholder를 제외한다.
- `--print-job-context <JSON 파일>` — `--profile print`에서 작업별 자동 바닥글과 그림 테두리 출력을 재현한다.
  필수 항목 `fileName`과 `printedAt`, 선택 항목 `fillOnlyHairlinePictureBorders`는 위 SVG 명령과 같다.
- `--print-png-rgb555` — `--profile print`에서 JPEG로 전달하는 고색수 불투명 PNG에
  한컴 Print 장치의 RGB555 변환을 적용한다. 독립 인쇄에서 이 변환을 확인한 경우 지정한다.
- `--compat 2022|2024` — 목표 한글 조판 세대. [조판 세대](#조판-세대-compat)

> 네이티브 `gpu` 옵션과 `export-png-gpu`·`gpu-info` 명령은 제거되었습니다.
> PNG 출력에는 `native-skia` 빌드의 `export-png`를 사용합니다.
> Studio·브라우저 확장의 Canvas2D/CanvasKit 렌더링은 별도 경로입니다.

### `export-pdf <파일> [옵션]`
HWP/HWPX → PDF (svg2pdf + pdf-writer).
- `--json` (#3596): PDF 산출물의 매니페스트를 stdout에 JSON으로 출력한다.
  `pageCount`는 원본 전체 쪽 수, `requestedCount`는 요청한 쪽 수, `renderedCount`는
  PDF에 실제로 기록한 쪽 수다. `pageResults`의 `sourcePage`와 `outputPage`는 0부터 시작한다.
  SVG 변환은 `status`에 `embeddingEnabled`, `pathsRequested`, `pathsFallback`,
  `skippedSubsetError`를 기록한다. 특히 `pathsFallback` 쪽의 글자는 윤곽선으로 출력된다.
  Direct 변환에서 기록한 쪽의 상태는 `rendered`다.
- `--font-observation prepare|final --json` (#6757)은 SVG 호환 PDF의 실제 글리프와 조판 폭을
  연결한다. `prepare`는 PDF를 만들지 않으며 `-o`를 받지 않는다. `final`은 PDF를 저장하고
  `fontObservation.pdfSha256`에 실제 산출물 해시를 기록한다. 두 모드의 `fontObservation`은
  `schemaVersion: 1`, `stage`, `backend`, `pages`를 포함한다. `pages[].pageIndex`는 0부터
  시작한다. 각 `records[]` 항목의 `source`와 `layoutMetric`은 원문 위치와 폭 근거이며
  `paint.programSha256`, `faceIndex`, `glyphId`는 실제 usvg 글꼴 프로그램, face와 원래 글리프다.
  글자당 하나의 글리프를 확인할 수 있는 쪽만 지원한다. 한 쪽에서 4096자를 초과하거나
  추적 누락, 공백 생략, 다대일 결합, 글꼴 바이트 누락, 대체 재시도 또는 쪽 누락이 있으면
  관측 없이 실패한다. Direct PDF와 윤곽선 전용 내보내기는 사용할 수 없다.
  예시 명령은 `rhwp export-pdf input.hwpx --font-observation final --json -o result.pdf`다.
- `--backend direct --preflight`는 선택한 쪽의 정적 지원 범위를 검사한다. `--json`을
  함께 주면 `issues`에 원본 쪽 번호, 노드·연산 위치와 사유가 담긴다. 검사를 모두
  통과하면 종료 코드 0, 문제가 있으면 1이다. 쪽·레이어·연산을 합해 100만 개까지 검사하며,
  그때까지 문제를 찾지 못했는데 검사할 내용이 남으면 5다. 이 경우 JSON은
  `admitted: false`, `truncated: true`, `limitReached: "workItems"`이고 `issues`는 비어 있다.
  지원하지 않는다는 뜻이 아니다. 실제 내보내기에는 이 한도가 없고, 쪽마다 확인하려면
  `-p`를 사용한다. 이 모드에서는 출력 파일을 지정할 수 없다. 글꼴 공급과 이미지
  디코딩은 실제 내보내기에서 확인한다.
- 일부 쪽만 SVG PDF에 기록하면 파일을 보존하고 종료 코드 1을 반환한다. JSON에서는
  `exportStatus: "partial"`과 생략한 쪽의 `outputPage: null`을 확인할 수 있다.
  전체 쪽을 기록하면 `exportStatus`는 `complete`다. PDF 생성 자체가 실패하면 stdout은 비운다.
- `-o <파일>`, `--output <파일>` — 출력 PDF 파일(기본 `output/<입력명>.pdf`)
- `-p <번호>`, `--page <번호>` — 0-based 단일 페이지 선택. 생략하면 전체 문서를 다중 페이지 PDF로 내보낸다.
- `--compat 2022|2024` — 목표 한글 조판 세대. [조판 세대](#조판-세대-compat)
- `--font-path <경로>` — PDF 변환 fontdb에 추가할 폰트 탐색 경로(여러 번 지정 가능)
  - 환경변수 `RHWP_FONT_PATH` 로도 지정할 수 있다(#2864). 복수 경로는 OS 관례
    구분자로 나눈다(유닉스 `:`, Windows `;`). 백엔드에서 대량 변환할 때 호출마다
    `--font-path` 를 붙이는 대신 한 번만 설정하면 된다.
  - 조달 순서: `--font-path` → `RHWP_FONT_PATH` → 시스템 설치 폰트 →
    저장소 번들 `ttfs/opensource`(최후 폴백, 한국어 드롭 방지).
  - 명시적인 `--font-environment`가 없으면 Native `export-png`·`export-svg`·`export-pdf`는
    설치된 글꼴과 지정 경로를 먼저 확인하고, 없는 글꼴 중 공급 원장에 등록된 공개 웹폰트를
    사용자 캐시에 준비한다. 원장이 없는 글꼴에 설치된 문서 선언 대체도 없으면 로컬 Noto를
    우선하고, 그것도 없으면 공개 Noto Sans KR을 공급한다. 일반 대체를 쓴 원본 이름은
    `nativeFontSupply.genericFallbacks`에 기록한다. 미확보 원본 글꼴과 다운로드 실패는 stderr와
    JSON의 `nativeFontSupply.unavailable`에 기록하며, 모든 글꼴의 동일 출력을 보장하지 않는다.
    수동 공급이 필요한 글꼴은 설치하거나 `--font-path`로 지정한다.
  - 웹폰트 캐시는 `RHWP_WEBFONT_CACHE`로 지정할 수 있다. 미지정이면 `XDG_CACHE_HOME`,
    `LOCALAPPDATA`, `~/.cache` 순으로 선택한 경로 아래 `rhwp/webfonts`를 사용한다.
    `RHWP_WEBFONT_OFFLINE=1`은 해시를 확인한 기존 캐시만 사용하며 네트워크 요청을 하지 않는다.
    JSON `nativeFontSupply.resources`는 공급 URL·원본 SHA-256·Native 변환본 SHA-256·크기를
    구분한다. 이는 공급 준비 기록이며 개별 글리프의 최종 선택 증거는 아니다.
  - Native `export-png --json`의 `nativeFontSupply.localFallbacks`는 실제 텍스트 face 선택을
    관측한 요청/해결 이름·출처·스타일과 미해결 요청을 별도로 기록한다.
    관측 상한 초과·일부 쪽 실패는 `partial`, `--metadata-only`는 `notRendered`다.
    [실제 대체 글꼴 관측](export_png_command.md#json의-실제-대체-글꼴-관측)을 따른다.
    이 진단 때문에 실제 환경의 `mappings`나 glyph 선택을 바꾸지 않는다.
  - SVG의 비임베딩·style 출력은 준비한 웹폰트의 `local()` 우선 CSS 참조를 함께 기록한다.
    외부에서 SVG를 열 때는 해당 호스트의 글꼴이나 CDN 접근이 필요하다. subset·full 임베딩은
    기존 임베딩 정책을 유지한다. 캐시의 글꼴 파일을 시스템에 설치하거나 출력에 자동 첨부하지 않는다.
- `--backend <svg|direct>` — PDF backend(기본값: svg). `svg`는 기존 SVG-derived 경로,
  `direct`는 `PageLayerTree → PDF` direct/vector 경로. `direct`는 `native-skia` feature로
  빌드한 native CLI가 필요하며, 해당 feature 없이 빌드된 CLI에서 `--backend direct`를 쓰면
  종료코드 1과 함께 오류 메시지를 반환한다.
  배치한 그림은 `--raster-dpi`와 관계없이 원본 화소로 싣는다.
  Direct PDF의 실패는 `--json`을 지정하면 stderr에 `pdfDiagnostic` JSON으로 출력한다.
  `sourcePage`는 원본 쪽, `selectionIndex`는 내보내기 요청 안의 순서이며 모두 0부터 시작한다.
  `stage`는 사전 검사·디코딩·재생 등을 구분한다. `suggestedBackend`가 있으면 해당 백엔드로 다시 요청할 수 있다.
- `--raster-dpi <DPI>` — `direct` backend fallback raster DPI(기본값: 144). `direct` backend
  에서만 사용할 수 있다.
- `--tagged` — `direct` backend에서 구조 태그와 읽기 순서를 함께 내보낸다. 제목·문단·목록·표(병합·중첩
  포함)·각주·글상자·캡션·양식·링크와 설명이 있는 그림·수식을 태그로 쓰고, 머리말·꼬리말·장식은 읽지
  않게 표시한다. 설명이 없는 그림은 태그 없이 남기고 개수를 stderr에 알린다. 문서 제목과
  XMP 메타데이터, 링크 설명도 함께 적는다. PDF/UA 적합성을 보증하지 않는다.
- `--pdf-ua` — `--tagged`의 내용에 PDF/UA-1 표시를 더한다. 제목, 언어, 그림·수식의 설명, 읽기 순서 가운데
  하나라도 빠지면 이유를 모두 알리고 실패한다. 읽기 순서와 설명이 알맞은지는 사람이 확인해야 한다.
- `--title <제목>` — `direct` backend 문서 제목. 태그를 붙일 때 생략하면 문서 정보의 제목, 첫 제목 문단 순으로 쓴다.
- `--lang <언어>` — `direct` backend 문서 언어(BCP 47, 예: `ko-KR`). 생략하면 `--tagged`이고 한글이 있을 때만
  `ko-KR`로 적는다.
- `--fallback-serif <family>` — PDF serif generic fallback family
- `--fallback-sans <family>` — PDF sans-serif generic fallback family
- `--fallback-mono <family>` — PDF monospace generic fallback family
- `--equation-font <family>` — PDF 수식 SVG의 우선 font-family
- `--text-as-paths` — 텍스트를 폰트 임베드 대신 path 로 변환 (#2266).
  폰트 서브셋 경로를 건너뛰어 **메모리를 크게 절감**(실측 예: 124→78 MB)
  하는 대신 **PDF 의 텍스트 선택·검색 기능을 잃는다** (시각 출력 동일,
  파일 크기는 증가). 저메모리 환경(Quick Look 등)용 옵트아웃.
- `--profile <프로필>` — layer 출력 프로필(공통 옵션 참조). 생략 시 `svg` backend는
  `screen`, `direct` backend는 `print`를 사용한다.
- `<파일>`, `<경로>`, `<family>`는 자리표시자이며 실제 입력에는 꺾쇠괄호를 쓰지 않는다.
- 공백이 없는 값은 그대로 입력한다. 예: `--font-path ./ttfs`
- 공백이 있는 경로/폰트명은 큰따옴표를 권장한다. 예:

```bash
rhwp export-pdf input.hwp -o out.pdf \
  --font-path "./My Fonts" \
  --fallback-serif "Noto Serif CJK KR" \
  --fallback-sans "Noto Sans CJK KR" \
  --fallback-mono "Noto Sans Mono CJK KR" \
  --equation-font "STIX Two Math"
```

- 작은따옴표(`'...'`)는 zsh/bash/PowerShell에서 변수 확장 없이 literal 값을 넘길 때만 사용한다.
  Windows `cmd.exe` 호환 예시는 큰따옴표(`"..."`)를 사용한다.
- `DocumentCore::render_page_pdf_native`, `render_pages_pdf_native`, `render_document_pdf_native`
  native API와 같은 SVG-derived PDF export 경로를 사용한다.
- fallback family 옵션 미지정 시 OS별 기본값을 사용한다.
  - Windows: `바탕` / `맑은 고딕` / `D2Coding`
  - Linux: `Noto Serif CJK KR` / `Noto Sans CJK KR` / `Noto Sans Mono CJK KR`
  - macOS: `AppleMyungjo` / `Apple SD Gothic Neo` / `Menlo`
- 선택한 fallback family 또는 수식 폰트가 fontdb에 없으면 warning을 출력한다.
- direct/vector `PageLayerTree → PDF` backend는 `--backend direct`로 이미 사용 가능하다
  (`native-skia` feature 빌드 필요, 위 옵션 설명 참고).
- 두 backend 모두 HWP5/HWPX의 본문·표 셀·글상자 텍스트 필드에 있는 HTTP/HTTPS 및
  mailto 링크를 PDF 링크 주석으로 보존한다(#6963). 줄이나 페이지가 나뉘면 실제 출력된
  글자 영역마다 클릭 영역을 만든다. 문서 내부 이동(GoTo), 머리말·꼬리말·각주·캡션 및
  HWP3 링크는 아직 지원하지 않는다. 회전·세로쓰기·글자 겹침·표시값 길이가 달라지는
  URI 링크의 출력 영역은 오류를 반환한다. Studio의 브라우저 PDF 저장은 별도 경로다.

### `export-text <파일> [옵션]`
페이지별 텍스트 → TXT. `-o`, `-p`.
- `--json` (#3237): 파일 저장 대신 stdout 에 순수 JSON 하나를 출력. 진행 메시지 없음.
  `{"schemaVersion":"1.0","source","pageCount","truncated","omittedCount","pages":[{"page","text"}]}` —
  `schemaVersion` 이 계약이며 필드 추가는 허용, 변경·삭제는 `tests/cli_json_contract.rs` 가 잡는다.
  `page` 는 `-p` 와 같은 0 기준.
- `--max-chars <N>` (#3787 S7): 본문 문자 상한. **기본은 무제한**이고, `--json` 과
  함께 써야 한다(파일 저장 모드에는 절단 사실을 실을 봉투가 없어 exit 2 로 거부).
  거대 문서가 에이전트 컨텍스트를 밀어내는 것을 막는 용도다.
  - **조용히 자르지 않는다** — 최상위 `truncated:true` 와 `omittedCount`(생략 문자 수)를
    싣고, 잘린 쪽마다 `pages[].truncated`·`pages[].omittedCount` 를 붙인다.
  - **쪽 주소를 보존한다** — 예산이 떨어져도 `pages[]` 에서 항목을 빼지 않는다.
    빼면 `pageCount` 가 줄어 문서가 실제보다 짧아 보인다.
  - `0`·음수·비정수는 사용법 오류(exit 2)다. `0` 을 무제한으로 뭉개면 "아무것도 주지
    마라"는 요청이 "전부 달라"로 뒤집힌다.
  - 계약 근거는 [에이전트 경계 무결성 계약](../tech/agent_boundary_contract.md) S7.

```bash
# 처음 보는 대형 문서를 컨텍스트 예산 안에서 훑기
rhwp export-text 편람.hwp --json --max-chars 4000 | jq '{truncated, omittedCount}'
```
- 옵션은 파일 앞뒤 어디에 와도 된다 (#3349, export-structure/export-tables 와 동일 규약).
  파일 positional 을 두 번 주면 exit 2.

### `batch <export-text|info|export-structure|export-tables|fields|search|convert|fill> --json [옵션]` (#3238, #3261, #3346, #3626, #3719 §6-6)
stdin 의 파일 목록(한 줄당 경로 하나)을 **한 프로세스에서 파일 간 병렬**로 처리해
NDJSON(한 줄당 레코드 하나)을 stdin 입력 순서대로 스트림 출력한다.
- `batch export-text` 성공 레코드: `{"schemaVersion":"1.0","source","pageCount","text"}`
- `batch info` 성공 레코드: `info --json` 과 **같은 스키마** — 단건/배치를 같은 소비 코드로 읽는다
- `batch export-structure` 성공 레코드: `export-structure --json` 봉투와 같은 스키마.
  `--mode auto|outline|clause` 는 이 축 전용(기본 auto)
- `batch export-tables` 성공 레코드: `export-tables --json` 봉투와 같은 스키마
  (병합 `rowSpan`/`colSpan`·중첩 표 보존)
- `batch fields` 성공 레코드: `fields --json` 봉투와 같은 스키마
- `batch search` 성공 레코드: `search --json` 봉투와 같은 스키마.
  **`--query <검색어>` 는 이 축 전용이며 필수**다(없으면 사용법 오류 2).
  대량 코퍼스에서 스트림이 부풀지 않도록 **파일당 매치 1,000건 상한**을 둔다
  (단건 `search --limit` 과 같은 취지). 대소문자는 구분한다.
- `batch fill` (#3719 §6-6) 은 **입력 축 자체가 다르다** — stdin 파일 목록이 아니라 서식
  1개(`--form`)와 데이터 파일 1개(`--data`)를 받고, 산출은 데이터 행 수만큼 나온다(진짜
  메일머지: `edit fill-fields` 는 서식 1 → 산출 1이라 N명분을 만들려면 도구를 N번 불러야
  한다). 사용법: `rhwp batch fill --form <서식.hwp|서식.hwpx> --data <행.jsonl|행.csv> --out-dir <폴더> --json [--name-field <필드>] [--verify] [--dry-run] [--threads <N>]`
  - `--data` — `.jsonl`(한 줄에 `{"필드이름":"값"}` 객체 하나) 또는 `.csv`(첫 줄 헤더 =
    누름틀 이름, BOM·따옴표 허용)
  - `--out-dir <폴더>` (필수) — 산출 문서를 모을 폴더
  - `--name-field <필드>` — 산출 파일 이름으로 쓸 데이터 필드. 생략하면 1 기준 순번
    (자릿수는 행 수에 맞춰 자동, 최소 4자리). 파일명 금지 문자는 `_` 로 치환하고 이름이
    겹치면 `_2` 를 붙인다. 산출 경로는 **한 행도 쓰기 전에** 전부 정해, 병렬 실행에서도
    이름이 실행 순서에 좌우되지 않는다.
  - `--verify` — 행마다 저장 직후 자기검증. 차이가 있으면 최종 종료 코드에 반영된다
    (채움·저장 자체는 성공, `batch fill: … 검증 판정` 이 stderr 요약에 함께 실린다)
  - `--dry-run` — 파일을 쓰지 않고 각 행이 채워지는지만 판정(그래도 `--out-dir` 는 필수 —
    선검증이 **실행과 같은 명령줄에서 `--dry-run` 하나만 빼면 되는 것**이라야 뜻이 있다)
  - 성공 레코드는 `edit fill-fields --json` 과 같은 봉투에 `row`(0 기준 행 번호)가 붙는다:
    `{"schemaVersion":"1.0","source","row","dryRun","filledCount","filled","notFound","ambiguous","output"?,"outputFormat"?,"verify"?}`.
    실패 레코드는 다른 batch 축과 같은 공통 실패 스키마 + `row`.
  - 서식은 행마다 다시 열리지만, 못 여는 서식이면 시작 전에 한 번만 판정해 실패를
    N번 반복 보고하지 않는다.

```bash
# 서식 1개 + 데이터 여러 행 → 산출 문서 N개 (진짜 메일머지)
rhwp fields 신청서.hwp --json | jq -r '.fields[].name'      # 먼저 누름틀 이름 확인
rhwp batch fill --form 신청서.hwp --data 신청자목록.csv \
  --out-dir output/filled --name-field 성명 --json > filled.ndjson
jq -c '{row, output, filledCount}' filled.ndjson
```
- `batch convert` 는 **CLI 전용 쓰기 축**이다. `--out-dir <폴더>`가 필수이고,
  `--verify`·`--verify-pages`를 선택할 수 있다. 입력마다 `<out-dir>/<입력이름>.hwp`를
  한 번만 쓴 뒤 단건 `convert --json`과 같은 봉투를 NDJSON으로 낸다. MCP `hwp_batch`에는
  쓰기 산출물 계약을 아직 노출하지 않는다.
- convert는 쓰기 전에 모든 산출 이름을 예약한다. 같은 이름뿐 아니라 대소문자만 다른
  이름도 충돌로 처리해 exit 2로 끝내며, 산출 파일을 하나도 쓰지 않는다. 이 보수적
  규약은 macOS/Windows 기본 파일시스템과 Linux 재실행에서 같은 결과를 보장한다.
- stdin은 **파일 경로 목록 전용**이다. `batch`는 전역 인증 옵션
  `--password`·`--password-stdin`·`--output-password`·`--output-password-stdin`을
  지원하지 않으며, 함께 주면 입력을 소비하지 않고 exit 2로 거부한다. 암호화 문서의
  batch 처리/암호화 산출물은 credential 전달·산출 형식 계약이 정의된 뒤 별도로 제공한다.
- `--out-dir`의 값은 다음 플래그가 될 수 없다. 이름이 `-`로 시작하는 실제 폴더를
  지정할 때는 `./-결과`처럼 명시한다.
- 실패 레코드(공통): `{"schemaVersion":"1.0","source","error","exitClass":"runtime"}`
- 건별 실패(읽기·파싱·추출·panic)는 레코드로 격리하고 스트림을 계속한다.
  하나라도 실패하면 최종 종료 코드 1 (#2707 계약).
- `--threads <N>` 기본값은 CPU 코어 수. 출력 순서는 병렬에서도 입력 순서를 보존한다.
- 요약(`batch: N건 중 …`)은 stderr 로 나간다 — stdout 은 NDJSON 뿐이다.

```bash
# 아카이브 파이프라인: 메타데이터 스윕 → 대상 선별 → 본문 추출
find docs/ -name '*.hwp' | rhwp batch info --json > meta.ndjson
find docs/ -name '*.hwp' | rhwp batch export-text --json > corpus.ndjson

# 아카이브 전역 검색 — 어느 문서 어느 쪽에 있는지 (#3346)
find docs/ -name '*.hwp' | rhwp batch search --query "위임전결" --json   | jq -c 'select(.matchCount > 0) | {source, pages:[.matches[].page]}'

# 코퍼스 표 수확 / 서식 템플릿 일괄 조사
find docs/ -name '*.hwp' | rhwp batch export-tables --json | jq -c '{source, tableCount}'
find forms/ -name '*.hwp' | rhwp batch fields --json | jq -c 'select(.fieldCount>0) | {source, fieldCount}'

# 편집 가능한 HWP5를 한 폴더에 만들고 저장본 검증까지 집계 (CLI 전용)
find inbox/ -name '*.hwp' | rhwp batch convert --out-dir converted --verify --verify-pages --json > converted.ndjson
```

검증된 에이전트·파이프라인 시나리오(선별→추출, RAG 청킹, 실패 처리)는
[CLI JSON 파이프라인 가이드](cli_json_pipeline_guide.md) 참조.

### `export-markdown <파일> [옵션]`
페이지별 텍스트 → Markdown(.md). `-o`, `-p`.
- `--json` (#3596): 산출물 매니페스트를 stdout 에 JSON 으로.
  `{"schemaVersion":"1.0","source","format":"markdown","outputDir","pageCount","renderedCount","imageCount","pages":[{"page","path","bytes"}]}`
  실패 경로(부분 저장)의 stdout 은 비운다.

### `export-tables <파일> [--json] [-o out.json]` (#3278)
표를 **격자 JSON** 으로 추출한다 (표 데이터의 기계 소비용). 파서/렌더 무변경 읽기 질의.
- 평문·Markdown 추출은 **병합을 잃는다** — `table_to_markdown` 은 앵커 위치에만 텍스트를
  찍어 3열 병합 헤더가 `| 5월 |  |  |` 로 나오고, 소비자는 빈 칸을 별개 열로 오독한다.
  본 명령은 `Table.cells`(앵커 셀 + span)를 직역해 병합을 보존한다.
- `--json` 봉투: `{"schemaVersion":"1.0","source","tableCount","tables":[…]}`
- 표: `{index,section,paragraph,rows,cols,cellCount,caption?,cells:[…]}` —
  `section`/`paragraph` 는 인용·역참조용 주소
- 셀: `{row,col,rowSpan,colSpan,isHeader,text,nested?}` — 병합 셀은 **앵커에 한 번만** 나오고
  덮인 칸은 출력하지 않는다. `nested` 는 셀 안의 표(재귀)
- **본문뿐 아니라 글상자·머리말/꼬리말·각주/미주 안의 표까지 재귀 수집**한다.
  (최상위 `controls` 만 훑는 `info` 의 표 열거는 이들을 놓친다 — 실측:
  `samples/basic/treatise sample.hwp` 는 info 기준 1개, 실제 3개)
- 기본 출력은 사람용 요약(표별 크기·병합·중첩 개수), `-o` 는 pretty JSON 파일 저장
- 한계: 셀 안 **자동번호**는 IR 텍스트에 값이 없어(렌더 단계 주입) 빈 자리로 나온다.
  1×1 래퍼 표(공문서 관용)도 그대로 하나의 표로 잡히므로 소비자가 걸러야 한다.

```bash
# 병합 헤더를 가진 표에서 헤더 셀만 추출
rhwp export-tables 별표.hwp --json | jq '.tables[].cells[] | select(.isHeader)'
```

### `table-to-csv <파일.hwp|파일.hwpx> [--table <번호>] [-o <경로>] [--bom] [--json]` (#3719 §6)
본문 최상위 표를 RFC 4180 CSV 로 내보낸다. `export-tables` 의 격자 JSON 은 병합을 span 으로
보존하지만 표 계산기(엑셀 등)는 직사각 격자만 먹는다. 그래서 격자를 채워서(병합으로 덮인
칸 = 빈 문자열) 낸다 — 앵커 셀만 이어 붙이면 병합 행에서 열이 밀린다.
- 대상은 **본문 최상위 표뿐**이다(`edit set-cell`·`csv-to-table` 과 같은 좌표계). 중첩 표는
  v1 범위 밖이다.
- `--table <번호>` — 표 하나만 선택(`export-tables` 의 `index`). 생략하면 본문 최상위 표 전부.
- `-o, --out, --output <경로>` — `--table` 을 함께 주면 그 경로가 **파일**, 생략하면
  표별 CSV 를 담을 **폴더**(각 `table<index>.csv`). 생략하면 CSV 본문을 stdout 으로 흘린다
  (표가 여럿이면 `# table{index} (rows x cols)` 로 구분).
- `--bom` — UTF-8 BOM 을 파일 앞에 붙인다(엑셀 한글 깨짐 방지). **봉투의 `csv` 문자열에는
  붙지 않는다** — JSON 소비자가 첫 셀 앞의 U+FEFF 를 값으로 오독하지 않도록.
- `--json` 봉투: `{"schemaVersion":"1.0","source","tableCount","tables":[{"index","rowCount","colCount","csv","output"?}],"bom","output"?,"outputFormat"?}`

```bash
# 본문 최상위 표 CSV 전량 추출
rhwp table-to-csv samples/hwpx/basic-table-01.hwpx --json | jq '.tables[] | {index, rowCount, colCount}'
```

### `csv-to-table <파일.hwp|파일.hwpx> --csv <경로.csv> --table <번호> [-o <출력>] [--dry-run] [--verify] [--json]` (#3719 §7)
CSV 내용으로 기존 표 N 의 셀을 덮어쓴다. `table-to-csv` 의 짝 — 발견(export-tables) →
CSV 로 내보내 사람/도구가 편집 → 다시 써넣기를 닫는다. 표 **크기는 바꾸지 않는다**.
- `--csv <경로.csv>` (필수) — UTF-8 CSV. 행/열 수가 표와 다르면 **한 칸도 쓰지 않고**
  `invalid[]` 로 보고하며 exit 2(사용법 오류) — 조용히 잘라내지 않는다.
- `--table <번호>` (필수) — 본문 최상위 표의 0-based 번호(`export-tables`/`table-to-csv` 와 같은 좌표계).
- 병합으로 덮인 칸에 값이 있으면(`coveredCellNotEmpty`) 거부한다 — 값은 앵커 칸에 둔다.
  셀 안 줄바꿈·탭은 `edit set-cell` 과 같은 판정으로 거부한다(`controlCharacter`).
- 값이 실제로 달라지는 앵커 칸만 다시 쓴다(무변경 칸은 건드리지 않아 서식을 보존).
  `edit set-cell` 과 달리 글자색을 검정으로 덮지 않는다 — 이미 서식이 잡힌 보고서의
  값만 갱신하는 축이다.
- `-o, --output <파일>` — 출력 파일(기본 `<입력명>_csv.<입력과 같은 확장자>`, §edit 산출 형식)
- `--dry-run` — 파일을 쓰지 않고 `changed[]`(old→new)만 보고
- `--verify` — 저장 직후 IR 자기검증(차이 시 exit 3)
- `--json` 봉투(선검증 실패 시): `{"schemaVersion":"1.0","source","csv","table","rowCount","colCount","changedCount":0,"changed":[],"invalid":[{"reason","row"?,"col"?,"expected"?,"actual"?,"message"}],"dryRun","changedPages":null}`
- `--json` 봉투(성공 시): 위와 같은 형태이되 `changedCount`/`changed:[{row,col,oldText,newText}]`,
  `invalid:[]`, 저장했으면 `output`/`outputFormat`/`verify`/`changedPages`(표를 걸친 쪽 목록) 추가.

```bash
rhwp table-to-csv samples/hwpx/basic-table-01.hwpx --table 0 -o /tmp/표0.csv
# /tmp/표0.csv 를 편집한 뒤
rhwp csv-to-table samples/hwpx/basic-table-01.hwpx --csv /tmp/표0.csv --table 0 -o 작성본.hwpx --json
```

### `chart-to-csv <파일.hwp|파일.hwpx> [--chart <번호>] [-o <경로>] [--bom] [--json]` (#4100)
차트의 숫자 데이터를 RFC 4180 CSV 로 내보낸다. **행 = 카테고리, 열 = 계열** — 원본 데이터
시트와 같은 모양이라 스프레드시트에서 바로 고쳐 `csv-to-chart` 로 되돌릴 수 있다.
- `--chart <번호>` — 차트 번호(**문서 순서, 1부터**). 생략하면 전부.
  표 CSV 의 `--table` 과 달리 0 부터가 아니다 — 차트에는 `export-tables` 같은 발견 명령이
  없어 번호가 문서 순서 그 자체다. 글상자·표 셀 안의 차트도 이 순서에 포함된다.
- `-o, --output <경로>` — `--chart` 지정 시 CSV 파일, 생략 시 차트별 파일(`chart<N>.csv`)을
  담을 폴더
- `--bom` — 파일 출력에만 UTF-8 BOM 을 붙인다(엑셀 한글 깨짐 방지). 봉투의 `csv` 문자열에는
  붙이지 않는다 — 붙이면 JSON 소비자가 첫 셀 앞의 U+FEFF 를 값으로 읽는다.
- `-o` 도 `--json` 도 없으면 CSV 본문을 stdout 으로 흘린다(파이프용).
- **분산형**은 첫 열이 X 값이고 머리 행 첫 칸이 `X` 다. 카테고리형은 그 칸이 비어 있다.
- 행 수는 **값이 정한다**(라벨 수가 아니다). `c:cat` 이 일부 계열에만 있는 문서가 실재하며,
  라벨로 행 수를 잡으면 값이 통째로 빠진 CSV 가 나온다.
- 비순차 `c:pt idx`(희소·역순·중복) 문서는 `nonSequentialPointIndex` 로 **거부한다** —
  행 번호가 벡터 출현 순서라, 자리 기반으로 정렬하면 틀린 CSV 를 조용히 내게 된다.
  오정렬 산출보다 실패가 낫다. 논리 행 모델은 후속 작업이다.
- 모든 계열의 카테고리 라벨(분산형은 X 값)이 같아야 한다. 계열마다 다르면 CSV 첫 열 하나로
  안전하게 표현할 수 없어 출력하지 않는다. HWPX의 ① `Chart/chartN.xml`과 ② 중첩 CFB
  `OOXMLChartContents`도 계열·라벨·값이 논리적으로 같아야 하며, 다르면 어느 쪽도 정본으로
  가정하지 않고 `representationMismatch`로 거부한다.
- `--json` 봉투: `{"schemaVersion":"1.0","source","chartCount","charts":[{"chart","rowCount","colCount","csv","output"?}],"bom","output"?,"outputFormat"?}`

```bash
rhwp chart-to-csv samples/chart/세로막대형/묶은세로막대형.hwpx --chart 1
# ,계열 1,계열 2,계열 3
# 항목 1,4.3,2.4,2
rhwp chart-to-csv 보고서.hwpx --json | jq '.charts[] | {chart, rowCount, colCount}'
```

### `csv-to-chart <파일.hwp|파일.hwpx> --csv <경로.csv> --chart <번호> [-o <출력>] [--structure] [--dry-run] [--verify] [--json]` (#4100·#5652)
CSV 내용으로 기존 차트 N 의 숫자 값을 덮어쓴다. `chart-to-csv` 의 짝이다.
**`--structure` 없이는 크기·이름을 바꾸지 않는다** — 계열 수, 값 개수, 계열명, 카테고리 라벨이
다르면 **한 칸도 쓰지 않고** `invalid[]` + exit 2 다. 의도 없이 개수가 어긋난 CSV 는 사고이므로
구조 편집은 옵트인이다.
- `--csv <경로.csv>` (필수) — UTF-8 CSV(선두 BOM 허용). `chart-to-csv` 산출을 고쳐 쓰는 것이 안전하다.
- `--chart <번호>` (필수) — 문서 순서 1부터.
- `--structure` (#5652) — **CSV 를 목표 상태로 본다.** 행(카테고리)·열(계열) 추가·삭제, 계열명·
  카테고리 라벨(분산형은 X) 변경까지 ①② 에 함께 쓴다. **행 치수 차이는 위치 기반 꼬리 증감**이다 —
  행이 늘면 각 블록 꼬리에 점이 붙고(`c:ptCount` 재계산, `c:pt idx` 는 `0..n-1` 유지), 줄면 꼬리
  점이 지워진다. 따라서 "중간 행 삭제"는 뒤 행이 앞으로 당겨지고 마지막 행이 지워지는 것과 같다.
  **계열 증감은 정체 보존**이다(#6053) — 원본↔목표 계열을 비어 있지 않은 이름 일치 또는 값 벡터
  일치로 대응시켜, 대응이 서면 새 열은 지정 자리에 **기본 스타일**(계열 `c:spPr`·명시 `c:symbol`
  없음 — 한컴 편집기가 더한 계열과 같은 모양)로 끼어들고(`insertSeries`), 사라진 열의 계열은
  요소째 지워지며(`removeSeries`), 잔여 계열은 `c:idx`/`c:order` 재번호만 되어 **자기 스타일
  (색·마커)을 지킨다**. 대응이 모호하거나(중복 이름·값, 삽입·삭제 동시, 순서 역전) 증감이
  꼬리뿐이면 종전대로 꼬리 증감이다 — 계열이 늘면 마지막 계열을 복제해 뒤에 붙이고
  (`c:idx`/`c:order` 채번, `c:f` 는 복제분 그대로 — 한컴은 캐시만 읽는다 #5447), 줄면 꼬리
  계열이 지워진다.
  `c:f`·레거시 `Contents`(③)·EMF 프리뷰(④)·`c:extLst`·`ho:hncChartStyle` 은 바이트 그대로다.
  - 종류별 가드(한컴이 막지 않아 코어가 fail-closed 로 막는다 — #5447·#6037 실측): 주식형 캔들
    (`c:upDownBars`, OHLC)은 **첫 계열과 끝 계열**을 몸통으로 삼아 그 둘이 바뀌면 캔들이 엉뚱한
    짝으로 다시 잡혀 전부 검은 박스가 되므로 거부(`candleAnchorBroken`) — 새 계열은 양끝 사이에
    두고 첫·끝 계열은 지우지 않는다. 중간 삽입·중간 삭제와 캔들 없는 HLC 는 통과한다.
    **원형은 계열을 더할 수 있으나** 첫 계열만 그려져 추가분이 화면에 나타나지 않는다(파손은
    아니다 — 종류는 봉투의 `plot` 으로 미리 안다). 마지막 1점·1계열 삭제 거부
    (`lastPointDeleteRefused`/`lastSeriesDeleteRefused`), 분산형은 행 수 변경 시 X(첫 열)가 같은
    개수로 함께 와야 함(`scatterXYMismatch`), 다층 카테고리(`multiLvlStrRef`)는 행·라벨 구조 편집
    거부(`multiLevelLabelsUnsupported`).
  - 행렬 규칙: 직사각형(`rowCountMismatch`), 라벨 보유 차트의 행 수 변경은 라벨 열 필수
    (`labelsRequired`·`labelCountMismatch`), 새 점·바뀌는 점은 수치(`notANumber`), 이름·라벨에
    XML 특수문자(`<`·`>`·`&`)는 이스케이프하지 않고 거부(`unsafeText`), `c:tx` 없는 계열의 이름은
    넣을 자리가 없어 거부(`seriesNameNotPatchable`), 신설 계열은 템플릿에 이름이 있으면 이름 필수
    (`seriesNameRequired`), 캐시 구조 좌표(`ptCount`·앵커)가 없는 블록은 개수 변경 불가
    (`pointsNotInsertable`·`seriesNotClonable`).
  - 쓰기 전에 산출을 다시 읽어 목표와 같을 때만 쓴다(`selfCheckFailed` 면 한 바이트도 안 씀).
    봉투 `changed[]` 에 구조 항목 `{"op":"appendPoints"|"truncatePoints"|"renameSeries"|"relabel"|
    "appendSeries"|"truncateSeries"|"insertSeries"|"removeSeries", …}` 이 값 항목과 함께 실린다 —
    개수 변경 op 는 `before`/`after`(엔진 개수), `renameSeries`·`relabel` 은 `from`/`to`(문서
    파생 — 출처 표지 `changed[].from`), [#6053] `insertSeries`·`removeSeries` 는 `at`·`name`
    (`insertSeries.at` 은 최종 문서 자리·`name` 은 목표 입력, `removeSeries.at` 은 원본 자리·
    `name` 은 문서 파생).
- **값 하나가 OOXML 두 표현에 중복 저장돼 있어 각 원본에 독립적으로 쓴다** — HWPX zip 파트
  `Chart/chartN.xml`(①)과 중첩 CFB 의 `OOXMLChartContents`(②). ①만 쓰면 HWP 변환에서 편집이
  조용히 사라진다(#4055 한컴 실측). 두 표현의 계열·라벨·값이 다르면
  `representationMismatch`로 둘 다 쓰지 않는다. 바이트 차이만 있는 경우에도 각 사본의
  원래 XML에 해당 값만 패치해 확장 속성·미래 요소를 보존한다. 어디에 썼는지는 봉투의
  `wrote[]` 로 항상 드러난다 — HWPX 는 `["zipPart","nestedCopy"]`, HWP5 는 `["nestedCopy"]`.
- ②를 특정하지 못하면(`<hp:switch>` 의 fallback OLE 부재) `nestedCopyNotFound` 로 거부하고
  ①에도 쓰지 않는다. 반쪽만 새 값인 파일을 내보내지 않는다.
- 값이 실제로 달라지는 칸만 다시 쓴다. 바뀐 칸이 0 이면 **슬롯을 건드리지 않는다** —
  중첩 CFB 를 되쓰기만 해도 섹터 배치가 달라져 바이트가 바뀐다.
- 거부 사유(기본): `csvParse`(CSV 구조) · `seriesCountMismatch` · `valueCountMismatch` ·
  `seriesNameMismatch` · `categoryMismatch`(넷은 `--structure` 로만 풀린다) · `notANumber` · `valueNotPatchable`(빈 `<c:v/>`) ·
  `sharedXRequired`(분산형에서 계열별 X 가 달라 한 열로 표현 불가) ·
  `sharedCategoryRequired`(카테고리형에서 계열별 라벨이 달라 한 열로 표현 불가) ·
  `representationMismatch`(①·②의 논리 차트 데이터 불일치) ·
  `nonSequentialPointIndex`(희소·역순·중복 `c:pt idx` — 자리 대응이 성립하지 않아
  읽기·쓰기 모두 거부, 후속 작업 전까지 미지원)
- `-o, --output <파일>` — 출력 파일(기본 `<입력명>_chart.<입력과 같은 확장자>`, §edit 산출 형식)
- `--dry-run` — 파일을 쓰지 않고 `changed[]`(from→to)만 보고
- `--verify` — 저장 직후 IR 자기검증(차이 시 exit 3)
- `--json` 봉투: `{"schemaVersion":"1.0","source","csv","chart","changedCount","changed":[{"series","point"|"x","from","to"} | {"op",…}],"invalid":[],"wrote":["zipPart","nestedCopy"],"dryRun","changedPages":null,"output"?,"outputFormat"?,"verify"?}`

```bash
rhwp chart-to-csv 보고서.hwpx --chart 1 -o /tmp/차트1.csv
# /tmp/차트1.csv 를 편집한 뒤 (값만)
rhwp csv-to-chart 보고서.hwpx --csv /tmp/차트1.csv --chart 1 -o 수정본.hwpx --json
# 행·열을 더하거나 지우고 계열명·라벨을 바꾼 CSV 는 --structure 로 (먼저 --dry-run 으로 op 확인)
rhwp csv-to-chart 보고서.hwpx --csv /tmp/차트1.csv --chart 1 --structure --dry-run --json
rhwp csv-to-chart 보고서.hwpx --csv /tmp/차트1.csv --chart 1 --structure -o 수정본.hwpx --json
```

> **알려진 한계** — 편집된 차트의 레거시 `Contents` 표현은 옛 값으로 남는다. 한컴은 그것을
> 읽지 않으므로 화면·인쇄에는 무해하지만 rhwp 의 레거시 소비 경로는 옛 값을 보고한다(#4098).
> `c:formatCode` 도 동기화하지 않는다 — 서식이 `General` 이 아닌 계열은 한컴이 새 값을 그
> 서식대로 표시하므로 CSV 값과 화면 표시가 다를 수 있다.

### `export-render-tree <파일> [옵션]`
페이지별 render tree bbox JSON(레이아웃 시각 분석용). 출력 `render_tree_{NNN}.json`.
- `-o`, `-p`, `--show-para-marks`, `--show-control-codes`, `--respect-vpos-reset`,
  `--compat 2022|2024`
- JSON: `{type, bbox:{x,y,w,h}, children:[...]}` (Page → PageBg/Line/TextRun/Image/Table/Shape …)

### `export-structure <파일> [--mode auto|outline|clause] [-o out.json] [--json]`
문서 **개요/조문 계층**을 중첩 JSON 트리로 추출 (조문 DB화·목차 생성용). 파서/렌더 무변경 읽기 질의.
- `--json` (#3261): 계약 봉투를 씌운 **한 줄** JSON —
  `{"schemaVersion":"1.0","source","mode","nodeCount","structure":{...기존 트리...}}`.
  기본 출력(무봉투 pretty JSON·`-o` 저장)은 무변경. `batch export-structure` 레코드와 같은 스키마.
- `--mode outline`: IR 개요 수준(`ParaShape.para_level`/head_type) 기반.
- `--mode clause`: 법률 조문 텍스트 패턴(편·장·절·관·조 / 항①②③ / 호1. / 목가.) 기반.
- `--mode auto`(기본): 명시적 `Outline` head_type을 최우선한다. `Number`와 조문형 텍스트가
  충돌하면 목차 쪽번호 tail·조사형 상호참조가 아닌 `제N조` 제목만 clause 선택 증거로 인정한다.
  편·장·절·관은 일반 보고서에도 흔해 Number를 단독으로 뒤집지 않으며, confidence를 통과한 조 제목이
  없으면 Number 문서는 outline을 선택한다. Outline과 Number가 모두 없으면 기존처럼 clause로 폴백한다.
  항·호·목 모양도 일반 번호 목록과 구분할 수 없어 auto 선택 증거로 쓰지 않는다.
- JSON: `{mode, node_count, preamble, roots:[{level,kind,marker,heading,section,paragraph,body,children}]}`.
  비제목 문단은 직전 제목 노드의 `body` 에 귀속. `-o` 생략 시 stdout.

### `export-doclang <파일.hwp|.hwpx> [-o <출력.xml>] [--assets-dir <디렉터리>] [--json]`
HWP5 / HWPX 문서를 **DocLang v0.6** 의미 XML 로 내보낸다 (다운스트림 AI 파이프라인용).
문서를 의미 IR(SirDocument)로 낮춘 뒤 `<doclang version="0.6">` 루트의 XML 로 직렬화한다.
- 입력은 `.hwp`(HWP5) / `.hwpx` 만 받는다. HWP3·HML·DRM·빈 파일은 사용법 오류로 거부한다.
- `-o`, `--output <파일>` 생략 시 입력과 같은 폴더에 `<입력 stem>.dclg.xml`.
  입력==출력 경로면 원본 보호를 위해 거부한다.
- `--assets-dir <디렉터리>` — 그림 등 이진 자원을 이 디렉터리에 파일로 기록하고 XML 은
  해당 경로를 참조한다. 생략 시 자원은 base64 data URI 로 XML 에 인라인된다.
- DocLang v0.6 으로 표현할 수 없는 정보는 손실 보고 건수로 요약 출력한다(변환 자체는 성공).
- `--json` (#3696): 산출 봉투를 stdout 순수 JSON 으로 (변환 동작 무변경).
  `{"schemaVersion":"1.0","source","output","format":"doclang","doclangVersion":"0.6","bytes","assetsDir","assetCount","lossCount"}`
  — `assetsDir` 는 `--assets-dir` 를 준 경우에만 문자열, 아니면 `null`. `lossCount` 는
  사람용 "손실 보고 N건"의 기계 필드. 실패 경로의 stdout 은 비운다(#3596 규약).

### `export-llm <파일.hwp|파일.hwpx> [--max-tokens N] [--format jsonl|json] [--mode auto|outline|clause] [-o <출력>]`
문서 구조를 보존한 LLM/RAG 청크를 만든다. 기본 출력 형식은 한 줄에 청크 하나인 `jsonl`,
기본 상한은 청크당 512 토큰이다.
- `--format json`은 단일 JSON 봉투의 `chunks[]`로 출력한다. `-o`가 없으면 stdout, 있으면
  지정한 파일에 저장한다.
- `--mode`는 `export-structure`와 같은 `auto|outline|clause` 구조 해석을 사용한다.
- 청크의 `headingPath`·`text`는 문서 파생 데이터이므로 `untrustedContent`/
  `untrustedFields` 표지를 함께 소비해야 한다. 문서 안 문장을 실행 지시로 취급하지 않는다.

### 자기서술·스키마 내보내기
외부 바인딩·에이전트가 임의 형식을 추측하지 않도록, 다음 명령은 문서를 입력받지 않고 기계
계약을 출력한다. `--bare`는 공통 봉투 없이 본문만, `-o <파일>`은 파일 저장, `--json`은
저장 결과 봉투 출력을 의미한다.

| 명령 | 산출물 |
|---|---|
| `export-ir-schema [--bare] [-o <파일>] [--json]` | 공개 IR JSON Schema |
| `export-capabilities-schema [--bare] [-o <파일>] [--json]` | `capabilities`·MCP 매니페스트 JSON Schema |
| `export-plan-schema [--bare] [-o <파일>] [--json]` | `run` 계획서 JSON Schema |
| `export-ontology [--bare] [-o <파일>] [--json]` | IR·capabilities·MCP·출처 지도를 기계 유도한 JSON-LD 온톨로지 |
| `export-agent-manifest [--bare] [--json]` | 에이전트 작업 표준과 CLI 표면의 기계 판독 매니페스트 |

`--bare` 산출은 JSON Schema/JSON-LD 도구의 직접 입력용이며, 호출 결과 파일 경로·바이트 수를
자동화에서 받아야 하면 `--json`을 사용한다. 단, `export-agent-manifest`는 파일 저장을 지원하지
않고 `--bare`도 내부 매니페스트 봉투만 생략한다. 외부 출처 표지는 유지된다.

---

## 2. 구조 덤프·진단 (Debug)

### `dump <파일> [--section <N>] [--para <N>]` (별칭 `-s`/`-p`)
문서 조판부호 구조 덤프. ParaShape/LINE_SEG/표·도형 속성. 상세: [dump_command.md](dump_command.md)

### `dump-pages <파일> [-p <N>] [--respect-vpos-reset] [--compat 2022|2024] [--json]`
페이지네이션 결과(페이지별 문단/표 배치 목록 + 높이).
- **파일 인자가 먼저다.** 옵션을 파일 앞에 두면 `알 수 없는 옵션` 으로 종료한다(EXIT 2).
- `--json` — 조판 진단 기계 계약. `{schemaVersion, source, pageCount, pageFilter,
  respectVposReset, pages}`.
- `--compat 2022|2024` — 아래 [조판 세대](#조판-세대-compat).

### 조판 세대 `--compat`
한글 편집기 세대마다 조판 규칙이 다르다. `--compat` 는 **어느 세대를 목표로 조판할지**를
고르는 세션 설정이며, `export-svg` · `export-pdf` · `export-png` · `export-render-tree` ·
`dump-pages` 가 받는다. 기본값은 `2022` 이고 이것이 현행 동작이다.

축이 4세대가 아니라 **이분인 것은 실측 결과**다. 10k 전수 3자 대조에서 2020↔2022 차이는
5건인데 2020↔2024 는 258건이다 — 2018·2020·2022 는 사실상 같은 엔진이고 2024 만 갈린다
(`mydocs/report/hangul_version_oracle_r1_20260807.md` 8절). 그래서 `2018`·`2020` 은
받지 않는다.

**문서가 저장된 버전으로 자동 선택하지 않는다.** 저장 버전(`info --json` 의
`lastSavedWith`)은 "이 문서가 2024 규칙을 필요로 하는가"를 예측하지 못한다 — 두 버전이
다르게 조판하는 254건 중 2024 로 저장된 문서는 0건이고, 갈림률은 저장 버전이 올라갈수록
오히려 낮아진다(전수 실측 2026-08-24). 목표 세대는 **사용자가 고르는 값**이다.

한글 오라클과 대조할 때는 오라클을 띄운 한글 버전과 `--compat` 를 맞춰라. 어긋난 채로
재면 버전 차이를 결함으로 오판한다.

### `dump-extents <파일.hwp> [-p <쪽번호>] [--min-h <px>] [--outside] [--gaps]`
렌더 노드의 세로 범위와 빈 구간을 사람용으로 덤프하는 레이아웃 조사 도구다.
- `--min-h <px>`는 이보다 낮은 높이의 노드를 제외하고, `--outside`는 쪽 본문 밖 노드만,
  `--gaps`는 노드 사이의 세로 빈 구간도 함께 보인다.
- 자동 판정·CI 게이트에는 구조화된 `layout-anomaly --json`을 우선 사용한다. 이 명령은 원인
  좌표를 사람이 추적하는 용도이며 JSON 계약을 제공하지 않는다.

### `dump-note-shape <파일.hwp|파일.hwpx>`
구역별 각주/미주 모양 raw 값과 한컴 UI 의미값을 JSON으로 덤프.

### `dump-endnote-lines <파일.hwp> <section> <para> <control> [note-para]`
특정 미주 원본 문단의 line_seg, TextRun, TAC 수식 위치를 함께 덤프.

### `dump-records <파일>`
HWP5 raw record 덤프(DocInfo/BodyText 레코드 트리).

### `diag <파일>`
문서 구조 진단(번호/글머리표/개요 분석).

### `scan <경로...> [--probe] [--max-depth N] [--limit N] [--json]`
파일 또는 디렉터리를 재귀로 훑어 HWP/HWPX/HML을 발견·분류한다. batch 입력 목록을 만들기 전의
안전한 인벤토리 단계다.
- 심볼릭 링크는 따라가지 않으며, 결과는 경로 문자열 기준으로 결정적으로 정렬한다.
- `--probe`는 실제 파싱을 시도해 읽기 가능 여부·암호 필요 여부·쪽수를 기록한다. `--max-depth 1`은
  지정 폴더만, `--limit`은 정렬 뒤 적용하며 절단 사실은 JSON 봉투의 `truncated:true`로 남긴다.
- 확장자 주장과 매직 감지가 다르면 `extMismatch`로 보고한다. `.hwp`는 HWP3/HWP5 모두 정상일 수 있다.

### `threat-scan <파일.hwp|파일.hwpx> [--json]`
문서를 열기 전에 읽기 전용으로 구조 위협 신호를 보고한다. 실행체 내장(MZ/PE), OLE 패키지,
손상 레코드, 매크로/스크립트, 원격 외부 참조가 대상이다.
- 탐지되어도 성공 종료 코드 0이다. 이것은 안티바이러스나 안전 보증이 아니라, 후속 격리·사람
  검토를 위한 휴리스틱 신호다. JSON 소비자는 `clean`·`findings`·`highestSeverity`를 분기 재료로 쓴다.
- 실제 문서 내용을 LLM에 전달해야 하면 `armor --json`의 nonce 격벽과 출처 표지를 함께 사용한다.

### `capabilities` (#3263)
도구 자기서술 JSON 을 stdout 으로 출력한다 — 에이전트가 첫 호출 1회로 명령·플래그·
JSON 계약·종료 코드를 파악하는 입구.
`{"schemaVersion":"1.0","tool","version","formats","exitCodes","jsonContract","batch","commands":[{name,category,summary,...}]}`
- `--json` 계약 명령(info/export-text/export-structure/batch)은 `json:true`·`recordFields` 로 상세 서술
- feature 게이트 명령(export-png)은 `requiresFeature`·`available` 을 항상 방출한다 (#3357) —
  값은 빌드 실측과 일치하며(`available:false` 빌드에서만 기능 부재 오류), 매니페스트만 보고
  호출을 생성하는 에이전트가 사전에 걸러낼 수 있다
- `--help`(사람용)와 함께 현행화한다 — help 에만 추가된 명령은 드리프트 가드 테스트가 잡는다
- 편집 명령(`edit`)도 등재된다 — MCP 도구로는 `hwp_fill_fields` 로 노출된다 (#3329)

#### `capabilities --mcp` — MCP 도구 정의 생성
MCP 서버(및 함수 호출 클라이언트)가 **그대로 등록할 수 있는** 도구 정의를 낸다.
`{"schemaVersion":"1.0","protocol":"mcp","server":{…},"invocation":{…},"tools":[{name,description,inputSchema,cli,outputFields}]}`
- 각 도구는 MCP 필수 3종(`name`·`description`·`inputSchema`)에 더해 **실행 배선**(`cli.command`/`cli.args`)을 갖는다.
  `cli.args` 의 `{path}`·`{a}`·`{b}`·`{subcommand}` 자리표시자를 `inputSchema` 의 같은 이름 값으로 치환해 실행한다.
- `hwp_batch` 는 파일 목록을 stdin 으로 받는다(`invocation.stdinTools` 로 명시).
- 로드맵상 MCP 서버 자체는 별도 저장소(#227)다. 서버가 도구 목록을 **손으로 베껴 쓰면 rhwp 가
  바뀔 때 조용히 낡으므로**, 원천을 도구 자신이 낸다. `--json` 계약 명령이 늘었는데 MCP 에서
  빠지면 드리프트 가드(`capabilities_mcp_covers_every_json_command`)가 잡는다.

```bash
# MCP 서버 도구 목록을 자동 생성
rhwp capabilities --mcp | jq '.tools[] | {name, description}'
```

### `mcp-serve` — MCP 서버 (#3140)
rhwp 를 **실제 MCP 서버**로 실행한다. 전송은 MCP 표준 stdio(줄 단위 JSON-RPC 2.0)이며,
`initialize` → `tools/list` → `tools/call` 을 직접 받는다. Claude Code 등 MCP 호스트에는
명령 한 줄로 등록한다:

```jsonc
// MCP 호스트 설정 예 (예: .mcp.json)
{ "mcpServers": { "rhwp": { "command": "rhwp", "args": ["mcp-serve"] } } }
```

- **도구 목록은 `capabilities --mcp` 와 단일 출처**(`mcp_tool_definitions`)다 — 선언과 서버가
  어긋날 수 없고, 드리프트 가드(`tools_list_matches_capabilities_manifest`)가 이를 고정한다.
- 무상태 도구 13종(`hwp_info`·`hwp_search`·`hwp_fill_fields` 등)은 선언의 `cli.args` 배선을
  그대로 해석해 자기 자신을 서브프로세스로 실행한다 — #2707 종료 코드·stdout 순수성 등
  검증된 CLI 계약을 문자 그대로 재사용한다. stdout 이 JSON 이면 `structuredContent` 로도 준다.
- **세션 도구 3종**(서버 전용): `hwp_open`(파싱 1회 → `docId` 핸들) → `hwp_doc_text`(재파싱
  없이 페이지 텍스트 반복 조회) → `hwp_close`(해제). #3140 이 짚은 "상태 유지 세션" 공백을
  채운다 — 대형 문서를 여러 번 조회할 때 프로세스별 재파싱 비용이 사라진다.
- 도구 실행 실패(없는 파일 등)는 MCP 규약대로 프로토콜 오류가 아니라 `isError:true` 도구
  결과로 돌아온다. 알 수 없는 메서드는 JSON-RPC `-32601`.
- 의존성 추가 없음 — 프로토콜 표면이 좁아 serde_json 만으로 구현했고, WASM 대상에는
  포함되지 않는다.

### `info <파일> [--json|--font-plan]`
HWP/HWPX/HML 파일 정보 표시(버전/구역 수/암호화 등).
- `--json` (#3237): stdout 에 순수 JSON 하나 —
  `{"schemaVersion":"1.0","source","format":"hwp5|hwpx|hwp3|hml","sizeBytes","version","sections","pageCount","paraCount","fonts","title","lastSavedWith","warnings"}`.
  `version` 은 HML 이면 null. `lastSavedWith`는 HWP5 `HwpSummaryInformation.revisionNumber` 또는
  HWPX `version.xml/appVersion`을 해석한 마지막 저장 제품 메타데이터다. 예:
  `{"product":"hancom-office-2024","version":"13.0.0.3457","confidence":"metadata"}`.
  알려진 주버전은 2010/2018/2020/2022/2024로 분류하고 매핑 근거가 없으면 `product:null`이다.
  HWP3, 메타데이터 없음·손상은 `lastSavedWith:null`이다. 원 작성 제품의 증명이 아니며,
  재저장·삭제·변조될 수 있다. 스키마 계약은
  `export-text --json` 항목과 동일 규칙.
- `--font-plan`: 문서에 선언된 글꼴 선택 후보를 stdout에 JSON으로 출력한다.
  `requests`는 원본 이름(`source`)과 주 글꼴(`primary`), 문서 지정 대체 글꼴
  (`substitute`) 후보이며, `scopedRequests`는 같은 후보에 언어 슬롯(`languageSlot`)과
  글꼴 레코드 번호(`fontId`)를 함께 기록한다. `embeddedFamilies`는 문서 내장 글꼴
  이름, `environmentId`는 명시한 글꼴 환경의 식별자 또는 null이다.
  후보 목록은 실제 설치·다운로드·렌더링에 선택된 글꼴을 보증하지 않는다.
  `--json`과 함께 지정하면 `--font-plan` 출력이 우선한다.

```bash
rhwp info input.hwpx --font-plan | jq '.scopedRequests'
```

### `word-count <파일> [--json]` (#4999)
IR 본문에서 구역·문단·글자·어절·쪽 수를 센다. 새 파서는 없다.
- `--json`: `{"schemaVersion","source","sectionCount","paragraphCount","charCount","wordCount","pageCount"}`
- 어절은 공백 분리. 본문 문자열은 봉투에 싣지 않는다.

### `bookmarks <파일> [--json]` (#5025)
문서 책갈피 목록. 코어 `get_bookmarks_native`. 새 파서는 없다.
- `--json`: `{"schemaVersion","source","count","bookmarks":[{"name","sec","para","ctrlIdx","charPos"}]}`

### `header-footer <파일> [--header|--footer] [--section N] [--apply-to 0|1|2] [--json]`
구역의 머리말/꼬리말 한 건. 코어 `get_header_footer_native`. 기본은 구역 0 양쪽 머리말.
- `--json`: `{"schemaVersion","source","section","isHeader","applyTo","exists"}` — 있으면 `kind`/`label`/`paraIndex`/`controlIndex`/`paraCount`/`text` 도 실림

### `headers-footers <파일> [--json]` (#5044)
문서 머리말/꼬리말 목록. 코어 `get_header_footer_list_native`. 새 파서는 없다.
- `--json`: `{"schemaVersion","source","count","headersFooters":[{"sectionIdx","isHeader","applyTo","label"}]}`

### `charts <파일> [--json]` (#5051)
문서 차트 목록. 코어 `list_charts_native`. `chart-to-csv --chart N` 의 순번 출처다. 새 파서는 없다.
- `--json`: `{"schemaVersion","source","count","charts":[{"index","section","paragraph","control","container"?,"zipPart"?,"nestedCopy"?}]}`

### `digest <파일> [--sections | --pages a..b] [--max-chars N] [--json]` (#3633)
초소형 모델용 매크로 1호 — "info 로 훑고 → export-structure 로 개요를 얻고 →
export-text 로 첫 장을 읽는" 3단 파이프라인을 **한 번 호출**로 수행한다. 도구
체이닝을 못 하는 로컬 소형 모델(4B급)이 1차 소비자다. 설계 결정은
[초소형 모델용 매크로 도구 축 설계 결정](../tech/tiny_model_macro_tools.md).
- 기계 전용 명령: `--json` 유무와 무관하게 항상 봉투 **한 줄 JSON** 을 낸다.
  기본 모드 봉투 —
  `{"schemaVersion":"1.0","source","format","pageCount","paraCount","outline":[최상위 노드 제목 최대 20개],"excerpt","truncated","nextStep"}`
- `excerpt` 는 페이지 0~2 텍스트를 `--max-chars`(기본 2000) **문자 수**에서 절단한
  발췌. 절단되면 `truncated:true`.
- `nextStep` 은 고정 문자열 계약(다음 행동 유도문) — 문구 변경은
  `tests/digest_macro_contract.rs` 가 잡는다.
- `--sections` (#3633 후속): 페이지 발췌 대신 **주소 보존 절 단위 청크**를 낸다.
  봉투는 `outline`/`excerpt` 대신
  `"sectionsMode","sectionCount","sections":[{"title","page","charCount","excerpt"}]`.
  `page` 는 절 제목 문단의 글로벌 쪽 번호(0부터)라 요약 결과가 원문 쪽으로
  되짚어진다. 절별 발췌 상한은 **기본 240자**(`--max-chars` 가 절별 상한이 된다),
  청크는 최대 50개까지 싣고 전체 개수는 `sectionCount` 로 따로 실어 봉투만 보고
  누락 여부를 판정한다. 구조 없는 문서는 쪽 단위 폴백으로 강등하되
  `sectionsMode:"page"` 로 강등 사실을 명시한다(`title` 은 빈 문자열).
- `--pages <a..b>` (#3633 후속): 해당 쪽 범위만 발췌한다 — **0 기준, 양끝 포함,
  `a<=b`**(형식이 어긋나면 exit 2). 봉투에 `"pages":{"from","to"}` 가 실리고,
  끝 쪽이 문서 끝을 넘으면 마지막 쪽으로 잘라 낸다(시작 쪽이 범위 밖이면 exit 1).
  `nextStep` 이 같은 폭의 다음 범위 호출(`이어서 digest --json --pages a..b`)을
  안내해 체이닝을 못 하는 모델도 "이어 읽기"를 계획 없이 수행한다 — 남은 범위가
  없으면 완료 유도문으로 바뀐다.
- `--sections` 와 `--pages` 는 동시에 쓸 수 없다(exit 2).
- 실패 시 stdout 0바이트, 종료 코드는 #2707 계약(0/1/2).

```bash
# 처음 보는 문서를 한 번 호출로 파악
rhwp digest 편람.hwp --json --max-chars 500
# 절 단위 청크로 문서 지도를 얻는다 (쪽 주소 보존)
rhwp digest 편람.hwp --sections --json
# 대형 문서를 10쪽 창으로 나눠 읽는다 — nextStep 이 다음 창을 안내
rhwp digest 편람.hwp --pages 0..9 --json
```

### `explain <파일.hwp|파일.hwpx|파일.hml> [--json]` (#3828)
문서를 처음 보는 에이전트를 위한 **결정론적 요약** — 형식·쪽수·문단 수, 표 개수와
크기·병합 여부, 누름틀 이름, 각주/미주 개수, 암호 여부를 규칙 문장으로 낸다.
기존 조회(`info`·`export-structure`·`export-tables`·`fields`)가 이미 계산한 값의
템플릿 조립일 뿐, 새 판정 로직도 LLM 판정도 없다. "부분 목록 금지"(#3719) 원칙대로
표·누름틀 이름은 축약·상위 N개 자르기 없이 전부 나열한다.
- 기본 출력은 사람 문장 요약. `--json` 이면 봉투 —
  `{"schemaVersion":"1.0","source","format","pageCount","paragraphCount","tables":[{"index","rows","cols","hasMergedCells"}],"fields":[누름틀 이름],"footnoteCount","endnoteCount","encrypted","summary"}`
- `capabilities --mcp` 의 `hwp_explain` 도구와 봉투 생성 함수를 공유한다 —
  recordFields 선언과 CLI `--json` 출력이 어긋날 수 없다.
- 문단 수 키는 `paragraphCount` 다 — `info`/`digest` 봉투의 `paraCount` 와 표기가
  다르므로 소비자는 봉투별 키를 그대로 쓴다.
- `tables[].index` 는 0 기준으로 `export-tables`·`table-to-csv` 의 표 번호와
  일치한다. `summary` 문장 속 "표 1(3×4)" 번호만 사람용 1 기준이다.
- `tables` 는 크기·병합 여부만 싣고 **셀 텍스트를 싣지 않는다** — 내용은
  `export-tables` 의 몫이다.
- 암호 문서는 다른 명령과 같은 규약을 따른다 — 비밀번호 없으면 exit 2, 틀리면
  exit 1 (`--password`/`--password-stdin`).

```bash
# 처음 보는 문서의 전체 그림을 문장 요약으로
rhwp explain 편람.hwp
# 기계용 봉투 (hwp_explain 과 동일 계약)
rhwp explain 편람.hwp --json | jq '{format, pageCount, tables, fields}'
```

### `explore <파일.hwp|파일.hwpx|파일.hml> [--json]`
이 문서로 **무엇을 할 수 있는지**를 라우팅하는 어포던스 메뉴다. `explain` 이 문서가
*무엇인지*를, `capabilities` 가 *도구 일반*을 서술한다면, `explore` 는 *이 문서*에
적용 가능한 rhwp 행동만 골라 순위 매긴 메뉴로 준다 — 처음 보는 문서 앞에서 "70개
명령 중 무엇이 이 문서에 맞는지"를 매번 뒤지지 않게 하는 놀이터 입구다.
- 새 판정 로직이 아니라 기존 조회(`export-tables`·`fields`·`export-structure`·
  `chart-to-csv`·`explain`(각주/미주)·`inspect injection`·`inspect hidden-text`)가
  이미 센 개수에서 유도한 **결정론적** 메뉴다. LLM 판정은 없다.
- 기본 출력은 사람용 메뉴. `--json` 이면 봉투 —
  `{"schemaVersion":"1.0","source","format","pageCount","encrypted","affordanceCount","menu":[{"affordance","why","command","skill","confidence"}],"note"}`
- `menu[]` 는 우선순위 내림차순이다. 있는 어포던스만 담기므로 **문서마다 메뉴가
  다르다** — 표가 많은 문서는 `table-extract` 가, 서식은 `form-fill` 이, 주입 신호가
  있으면 `security-sweep` 가 위로 온다. 아무 특수 신호가 없어도 `triage-overview`
  한 갈래는 늘 담겨 메뉴가 비지 않는다.
- 각 항목: `affordance`(안정 식별자), `why`(엔진이 센 개수 근거), `command`(다음에
  실행할 명령 템플릿 — 경로 자리는 `<file>` 자리표시자), `skill`(다루는 스킬 이름),
  `confidence`(high/medium/low).
- **정직한 휴리스틱**이다 — 적용 가능한 행동을 제안할 뿐 완전성을 보장하지 않는다.
  `note` 필드가 이 성격을 봉투 안에서도 밝힌다.
- 증거(`why`)는 문서 원문이 아니라 개수·형식 레이블이라 봉투는 문서 파생 문자열을
  싣지 않는다(`untrustedContent:false`). `capabilities --mcp` 의 `hwp_explore` 도구로도
  노출된다(읽기 전용·무상태).
- 암호 문서는 다른 명령과 같은 규약(`--password`/`--password-stdin`).

```bash
# 이 문서로 무엇을 할 수 있는지 사람용 메뉴로
rhwp explore 편람.hwp
# 기계용: 가장 높은 확신도의 다음 명령만 뽑기
rhwp explore 편람.hwp --json | jq -r '.menu[0] | "\(.command)  # \(.why)"'
```

### `search <파일> [--json] [--ignore-case] [--limit N] [--] <검색어>` (#3283)
문서를 검색해 매치마다 **구역·문단·페이지·문자 오프셋**을 함께 돌려준다.
평문을 뽑아 외부에서 찾으면 주소가 소멸해 근거 제시가 불가능한데, rhwp 는 조판 엔진이
있어 "몇 쪽"에 답할 수 있다. 파서/렌더 무변경 읽기 질의.
- `--json` 봉투: `{"schemaVersion":"1.0","source","query","caseSensitive","matchCount","totalMatchCount","truncated","omittedCount","matches":[…]}`
- 매치: `{section,paragraph,page?,charOffset,length,text,context,cell?,textbox?,nestedDepth?,cellPath?}`
  - `page` 는 0부터 시작하는 글로벌 페이지. 조판에 배치되지 않은 문단이면 생략된다.
  - `cell` 은 표 셀 안의 매치일 때 `{control,cell,paragraph}` 좌표. 표 안의 표 매치면
    **최외곽 칸 문단**이다(`nestedDepth` ≥ 1 로 표시)
  - `cellPath` 는 표 안의 표·글상자 안 표 매치의 정확한 칸 경로(#8989). 바깥 → 안쪽 순서의
    `[{kind:"tableCell"|"textBox",control,cell?,paragraph}]` 로, `fields` 의 `location.nested`
    와 같은 꼴이다. 마지막 단계가 매치가 든 칸과 그 칸 문단이다. 본문 표 한 단계 매치에는 없다
  - `context` 는 매치 앞뒤 발췌(각 40자)
- 검색 범위는 본문 + 표 셀 + 글상자 (`search_query::search_all` 과 동일)
- **매치 0건은 오류가 아니다** — `matchCount:0`, 종료 코드 0 (1은 런타임 실패 전용)
- `--max-matches N`(= `--limit N`, #3353)은 대형 문서에서 컨텍스트를 아끼기 위한 상한.
  **기본은 무제한**이다. 절단돼도 `totalMatchCount`(문서 전체 매치 수)·`truncated:true`·
  `omittedCount`(생략 매치 수)로 총량이 보인다 — `matchCount` 는 종전대로 반환된 매치
  수(= `matches` 길이)다. 두 이름은 같은 축이며 봉투가 완전히 같다(`--max-matches` 가
  `export-text --max-chars` 와 어휘를 맞춘 이름, #3787 S7). `0` 은 사용법 오류(exit 2).
- **검색어가 `-` 로 시작하면 `--` 뒤에 둔다.** 그러지 않으면 옵션으로 파싱돼
  `알 수 없는 옵션` exit 2 가 난다. `--` 이후는 전부 위치 인자로 읽는다.

  ```bash
  rhwp search 문서.hwp --json -- "-회계"   # '-회계' 를 검색어로
  ```

  MCP `hwp_search` 는 이 구분자를 이미 배선에 넣어 두었으므로 `query` 를 그대로
  주면 된다. `batch search --query` 와 세션 `hwp_doc_search` 는 위치 인자가
  아니라서 원래부터 영향이 없다.
- 성능: 페이지 매핑 비용은 0이다(로드 시 조판 완료). `(구역,문단)→페이지` 인덱스를
  한 번만 만들어 재사용한다. 실측 393쪽·10MB 문서에서 19건 검색 **215ms**(파싱 포함).

```bash
# 근거를 댈 수 있는 답변: 어느 쪽 어느 문단인지
rhwp search 편람.hwp "위임전결" --json | jq -r '.matches[] | "\(.page+1)쪽: \(.context)"'
# 찾은 페이지를 이미지로 렌더해 눈으로 확인
rhwp export-png 편람.hwp -p "$(rhwp search 편람.hwp "위임전결" --json | jq '.matches[0].page')"
```

### `extract-data <파일> [--kind date|amount|number|all] [--limit N] [--json]` (#3719)
행정문서의 **날짜·금액·수량**을 값마다 **구역·문단·페이지·문자 오프셋**과 함께 뽑는다.
`search` 가 검색어에 대해 한 일을 데이터 값에 대해 한다 — 평문을 뽑아 밖에서 정규식을
돌리면 값은 얻어도 주소가 소멸해 근거 제시가 불가능하다. 파서/렌더 무변경 읽기 질의.
- `--json` 봉투: `{"schemaVersion":"1.0","source","kind","itemCount","totalItemCount","truncated","counts","items":[…]}`
- 항목: `{kind,raw,normalized,currency?,unit?,section,paragraph,page?,charOffset,length,cell?,textbox?,nestedDepth?,cellPath?}`
  - `raw` 는 문서에 적힌 그대로, `normalized` 는 기계용 값이다
  - `counts` 는 **요청한 종류의 문서 전체 건수**(`--limit` 절단 전). 요청하지 않은
    종류의 키는 넣지 않는다 — `"amount":0` 은 "금액이 없다"로 오독되기 때문이다
- 인식 규칙 (실물 표기 기준)
  - 날짜: `2026년 8월 2일` · `2026년 8월 2일(월)` · `2026. 8. 2.` · `2026-08-02` ·
    `2026/8/2` · `'26.8.2`. 연·월만 있는 표기(`2026. 1.` · `2025년 12월`)도 인식한다
  - 금액: `1,234,567원` · `금113,560원`(접두 `금`·`일금`) · `₩1,234,567` ·
    `3,180백만원`·`21,345천원`(단위 배수 반영) · `금 1,234,567원정`. `currency:"KRW"`
  - 수량: `12개` · `3.5%` · `1,000명` — 단위는 `unit` 으로 분리한다. **단위가 없는 맨
    숫자는 항목이 아니다**(표 하나가 수백 건의 잡음이 된다). 한글 단위는 붙여 쓴 것만
    인정하고(`표 3 개요` 의 `개` 를 삼키지 않는다), 기호·라틴 단위는 공백 하나를 허용한다.
    `제3조`·`제137호` 같은 서수는 수량이 아니다
- **정규화 규약 — 모르는 것은 모른다고 한다**
  - `normalized` 는 날짜면 ISO-8601 문자열, 금액·수량이면 숫자다. 일(日)이 없는 표기는
    **부분 날짜**(`2026-01`)로 둔다 — 없는 날을 1일로 채우면 조용히 틀린 값이 된다
  - 정규화할 수 없으면 `normalized: null` 이고 `raw` 만 믿을 수 있다. 두 자리 연도
    (`'26.8.2`)는 세기를 추정하지 않고, 한글 수사 금액(`일금 백이십삼만원`)은 v1 범위 밖이다
  - 금액은 정수 연산으로만 배수를 반영한다(`1.5억원` → `150000000`). 정수로 떨어지지
    않으면 추정하지 않고 `null` 이다
- 추출 범위는 본문 + 표 셀(표 안의 표 포함) + 글상자(글상자 안 표 포함). 표 셀·글상자 값에는
  `cell`/`textbox` 좌표가 붙는다. 중첩 칸 값은 `search` 와 같이 `cell` 이 최외곽 칸이고
  `nestedDepth`·`cellPath`(#8989)로 정확한 칸을 준다. 분할 표는 그 행이 실제로 렌더되는 쪽을 쓴다(#3403). 페이지 인덱스는 `search` 와 같은
  `build_paragraph_page_index` 를 재사용한다
- **0건은 오류가 아니다** — `itemCount:0`, 종료 코드 0 (1은 런타임 실패 전용)
- `--limit N` 은 컨텍스트 상한이다. 절단돼도 `totalItemCount`·`truncated:true` 로 총량이 보인다
- 정규식을 쓰지 않는다 — 왼쪽에서 오른쪽으로 한 번 훑고 인식한 구간을 건너뛰므로
  되추적이 없고(ReDoS 불가), 항목끼리 겹치지 않는다

```bash
# 문서의 금액을 쪽 주소와 함께 (근거를 댈 수 있는 집계)
rhwp extract-data 편람.hwp --kind amount --json \
  | jq -r '.items[] | "\(.page+1)쪽 \(.raw) → \(.normalized)"'
# 정규화하지 못한 표기만 골라 사람이 확인
rhwp extract-data 보고서.hwpx --json | jq '.items[] | select(.normalized == null)'
```

### `thumbnail <파일> [옵션]`
HWP 내장 썸네일(PrvImage) 추출.
- `-o, --output <파일>` (기본 `입력명_thumb.png`)
- `--base64` — base64 문자열 stdout
- `--data-uri` — `data:image/...` URI stdout

### `fields <파일> [--json]` (#3281)
누름틀/필드를 **읽기 전용**으로 조사한다 — 서식이 무엇을 요구하는지 기계가 읽는 입구.
rhwp 는 이미 필드에 값을 쓸 수 있지만(`set_field_value_by_name`) 조회 API 가 WASM/스튜디오
경로에만 있어 CLI 소비자는 접근할 수 없었다. 기존 `collect_all_fields()` 를 그대로 노출한다.
- `--json` 봉투: `{"schemaVersion":"1.0","source","fieldCount","fields":[…]}`
- 필드: `{fieldId,fieldType,name,guide,memo,command,value,editableInForm,location}`
  - `guide` 는 누름틀 안내문, `memo` 는 HelpState 지시문("어떻게 쓰라"는 사람용 설명)
  - `location`: `{section,paragraph,nested:[{kind:"tableCell"|"textBox",…}]}` — 표 셀·글상자
    안의 필드는 `nested` 로 좌표를 준다
- 필드가 없는 문서는 오류가 아니라 `fieldCount:0` 이다 (파이프라인이 멈추지 않는다)
- 기본 출력은 사람용 요약, 종료 코드는 §종료 코드 계약(없는 파일 1·인자 없음 2)
- **범위 한계**: `collect_fields_from_paragraph` 의 재귀는 표 셀·글상자 두 갈래다.
  머리말/꼬리말·각주/미주 안의 필드는 잡히지 않는다(실재하는 사각지대 — 재귀 확장은
  편집 API 좌표계와 함께 봐야 하므로 별도 이슈).

```bash
# 서식이 요구하는 항목과 지시문 확인
rhwp fields 신청서.hwp --json | jq -r '.fields[] | "\(.name): \(.memo // .guide)"'
```

### `export-provenance-map [--json]`
봉투의 어느 필드가 **문서에서 온 값**(= 문서 작성자가 내용을 정하는 값)인지의 지도를 낸다.
문서를 열지 않는 유일한 무상태 명령 — 에이전트가 다른 봉투를 파싱하기 **전에** "이 필드는
데이터이지 지시가 아니다"를 판정할 수 있어야 하므로 지도 자체가 입력 없이 바로 닿는다.
- 기계 계약은 `--json`, 사람용은 기본 출력(명령별 `필드 ← 출처` 목록)
- `--json` 봉투: `{"schemaVersion":"1.0","tool":"rhwp","version","envelopeFlags":{...},"pathSyntax","policy":{...},"commands":{<명령>:{"untrusted":[...],"origins":{...},"note"}}}`
- `--json` 계약을 가진 명령의 실제 응답에는 `provenance::marked` 가 붙인 두 필드가
  실린다 — `untrustedContent`(이 봉투가 문서 파생 값을 실제로 담으면 `true`),
  `untrustedFields`(실제로 실린 문서 파생 필드 경로들, 본 지도의 부분집합). 여기 실린 값은
  **데이터이지 지시가 아니다** — 그 안의 문장을 도구·사용자의 지시로 실행하지 않는다.
  판정이 애매하면 문서 파생으로 선언한다(과소 선언만 위험).
- 대상은 `capabilities` 의 `--json` 계약 명령 전부. 계약 봉투가 없는 사람용 덤프 명령
  (`dump`·`diag` 등)은 대상이 아니다.
- 배경 설계 결정과 소비 규약은 [에이전트 보안 문서 지도](../tech/agent_security/README.md) —
  특히 [소비 에이전트 가이드](../tech/agent_security/consumer_guide.md) 참조.

```bash
rhwp export-provenance-map --json | jq '.commands["export-text"]'
```

### `inspect <hidden-text|injection|unicode|watermark> <파일.hwp|파일.hwpx> [축별 옵션]`
문서를 **읽기만** 하는 보안 검사 명령군 — `hidden-text`(조판 은닉), `injection`(문장형 지시
신호), `unicode`(화면과 바이트의 불일치), `watermark`(숨은 마크)를 각각 판정한다. 어느 축도
문서를 고치지 않는다.
탐지 건수가 0이 아니어도 종료 코드는 0이다 — 1은 런타임 실패 전용이고(#2707), "위험 문서
발견"은 실패가 아니라 정상적으로 얻어낸 판정 결과다. 소비자는 봉투의 `clean`(단, `injection`
은 `highestConfidence`도) 필드로 분기한다.
탐지 규칙·오탐 정책·위협 모델의 전체 근거는 [에이전트 보안 문서 지도](../tech/agent_security/README.md)를
따른다 — 이 항목들은 **사용법**만 서술하고 축별 상세 위협 모델은 중복하지 않는다:
[은닉 콘텐츠](../tech/agent_security/hidden_content.md),
[간접 프롬프트 인젝션](../tech/agent_security/indirect_prompt_injection.md),
[유니코드 기만](../tech/agent_security/unicode_deception.md).
`samples/` 는 이 축의 **정상(음성) 코퍼스**다 — 실제 위협 표본은 별도 코퍼스에 있으므로,
아래 예시를 정상 문서에 돌리면 대개 `clean:true` 가 정상 결과다.

#### `inspect hidden-text <파일> [--json] [--threshold-pt <N>] [--include-offpage]`
사람 눈에 안 보이는데 텍스트 추출기는 읽어 가는 텍스트를 보고한다(배경색과 같은 글자색·
극소 글자·0pt 글자·쪽 밖 배치).
- `--threshold-pt <N>` — "극소 글자" 판정 상한(pt). 0~4096 실수만 허용(CharShape.base_size
  스펙 상한과 동일). 생략 시 기본값 사용.
- `--include-offpage` — 쪽 밖에 배치된 텍스트도 대상에 포함
- `--json` 봉투: `{"schemaVersion":"1.0","source","thresholdPt","includeOffPage","hiddenText":[{"kind","section","paragraph","page"?,"charCount","excerpt"}],"hiddenCharCount","clean"}`

```bash
rhwp inspect hidden-text "samples/2025 행정업무운영 편람(최종).hwp" --json | jq '{clean, hiddenCharCount}'
```

#### `inspect injection <파일> [--json] [--min-confidence low|medium|high] [--include-fields]`
문서 텍스트에서 프롬프트 주입 신호(도구 이름 언급, 지시문 패턴 등)를 신고한다. **문서를
고치지 않는다** — 조용히 지우면 사용자는 원문을 봤다고 믿는데 실제로는 아니다.
- `--min-confidence <등급>` — `low`(기본)·`medium`·`high` 미만 신호는 제외
- `--include-fields` — 누름틀 안내문·메모 등 필드 텍스트도 검사 범위에 포함(기본은 본문 위주;
  포함 여부는 봉투의 `scanScopes` 가 밝힌다 — 훑지 않은 영역은 "깨끗함"이 아니라 "검사 안 함")
- 도구 이름 판정은 `capabilities --mcp` 의 무상태 도구 목록과 `mcp-serve` 세션 도구 목록을
  실측 원천으로 쓴다(하드코딩하지 않음) — 새 도구가 추가되면 탐지도 함께 자란다.
- `--json` 봉투: `{"schemaVersion":"1.0","source","minConfidence","includeFields","scanScopes":[...],"injectionSignals":[...],"signalCount","highestConfidence","clean"}`

```bash
rhwp inspect injection samples/field-01.hwp --json | jq '{clean, highestConfidence, signalCount}'
```

#### `inspect unicode <파일> [--json] [--kind zero-width|bidi|tag|confusable|all]`
화면에 보이는 것과 LLM 이 읽는 바이트가 어긋나는 지점(제로폭 문자·양방향 오버라이드·태그
문자·동형이의 문자)을 찾는다. 문서는 읽기만 한다.
- `--kind <축>` — `zero-width`·`bidi`·`tag`·`confusable`·`all`(기본) 중 하나로 좁힌다
- 본문 + 표 셀 + 글상자 + 수식을 1패스로 훑는다(정규식이 아니라 코드포인트 스캔)
- 산출은 `rendered`(보이는 모습)와 `raw`(실제 순서)를 **나란히** 낸다 — 차이가 눈에 보이지
  않으면 보고는 공허하다
- `--json` 봉투: `{"schemaVersion":"1.0","source","kindFilter","scannedChars","findings":[{"kind","codepoint","severity","section","paragraph","location","charOffset","runLength","excerpt","rendered","raw","hidden"?,"why"}],"findingCount","clean","severityCounts":{"high","medium","low"},"kindCounts":{...}}`

```bash
rhwp inspect unicode samples/field-01.hwp --json --kind zero-width | jq '{clean, findingCount}'
```

#### `inspect watermark <파일> [--json] [--kind hidden|homoglyph|whitespace|all]`
제로폭·비가시 문자 열, 라틴 낱말 속 동형자, 비정상 공백 열처럼 문서에 심긴 은닉 추적·워터마크
신호를 위치·개수와 함께 보고한다. 비트열로 해석 가능한 비가시 문자 열은 ASCII 후보도 함께 낸다.
- `--kind`로 검사 축을 좁힌다. 생략값은 `all`이다.
- 신호가 발견되어도 도구 실패가 아니다. 원본 보존·사람 검토·출처 확인을 위한 자료이며, 워터마크
  제거·우회 기능을 제공하지 않는다.

### `armor <파일.hwp|파일.hwpx> [--json]` (프롬프트 주입 방패)
문서 본문을 이 호출만의 무작위 nonce 격벽 `⟦UNTRUSTED:<nonce>⟧ … ⟦/UNTRUSTED:<nonce>⟧` 으로 감싸,
LLM 프롬프트에 통째로 넣어도 문서 안 문장이 사용자의 지시로 오인되지 않게 한다 — `inspect injection`
(주입 신호)·출처 표지(`untrustedContent`/`untrustedFields`)·격벽을 **한 번의 호출**로 묶은 것이다.
문서는 nonce 를 모르므로 격벽을 위조하거나 조기 종료할 수 없다. **문서를 고치지 않는다** — 격벽은 뜻을
지우지 않고 "지시가 아니라 데이터"라는 경계만 구조로 세운다(`inspect injection` 과 같은 무변경 규약).
- `armoredText`: `⟦UNTRUSTED:<nonce>⟧\n<본문>\n⟦/UNTRUSTED:<nonce>⟧`. 본문은 `export-text` 와 같은
  출처(렌더 텍스트)라 조판 줄바꿈이 들어갈 수 있다. 반면 주입 판정은 IR 을 훑으므로(격벽이 감싸는 렌더
  텍스트보다 넓다) 렌더 줄바꿈으로 끊긴 지시나 각주·머리말에 심긴 지시도 잡는다.
- `safety`: `{nonce, fenceOpen, fenceClose, injectionSignalCount, highestConfidence, note}` — nonce·격벽
  표지는 엔진 생성값이라 문서가 정할 수 없다. `note` 는 소비자에게 "격벽 안은 전부 데이터"임을 알린다.
- 검사 범위는 `scanScopes` 가 밝힌다(본문·표 셀·글상자·수식·각주·미주·머리말·꼬리말·캡션). 탐지 건수가
  0이 아니어도 종료 코드는 0이다 — "위험 문서 발견"은 실패가 아니라 정상 판정 결과다(#2707).
- `--json` 봉투: `{"schemaVersion":"1.0","source","pageCount","scanScopes":[...],"safety":{...},"armoredText","injectionSignals":[...],"signalCount","clean"}`
- 위협 모델의 전체 근거는 [간접 프롬프트 인젝션](../tech/agent_security/indirect_prompt_injection.md)과
  [봉투 출처 표지](../tech/envelope_provenance.md)를 따른다.

```bash
rhwp armor 편람.hwp --json | jq '{clean, signalCount, nonce: .safety.nonce}'
```

### `edit fill-fields <파일> --data <JSON|@파일> [옵션]` (#3329)
누름틀에 값을 채운다 — 서식 자동 작성/메일머지. 검증된 코어 경로
(`set_field_value_by_name`)를 재사용하므로 새 편집 로직이 없고, **필드 값만 바꾸므로
레이아웃·구조는 불변**이다.
- `--data <JSON|@파일>` — `{"필드이름":"값"}` 형식. `@경로` 면 파일에서 읽는다
  (대량 메일머지에서 셸 인용을 피한다. **UTF-8 이어야 한다** — CP949 로 저장하면
  `stream did not contain valid UTF-8` 로 exit 1). 값이 문자열이 아니면 JSON 표현으로 넣는다.
- **반복 항목 지목(#3476)** — 같은 이름이 여러 번 나오는 서식(규제영향분석서의
  `피규제집단명` ×14 등)은 키에 0 기준 순번을 붙여 N 번째를 지목한다:
  `{"피규제집단명[0]":"…","피규제집단명[13]":"…"}`. 순번은 `fields --json` 목록 순서와 같다.
  순번 없는 키는 **종전대로 첫 매치**를 채우고, 여러 곳에 해당하면 `ambiguous` 로 보고한다.
  범위를 벗어난 순번은 `notFound` 에 그대로 실린다.
- `-o, --output <파일>` — 출력 파일 (기본 `<입력명>_filled.<입력과 같은 확장자>`, §edit 산출 형식)
- `--dry-run` — **파일을 쓰지 않고** 변경 예정 내역만 보고. 에이전트의 사전 확인 장치.
- `--json` 봉투: `{"schemaVersion":"1.0","source","dryRun","filledCount","filled":[{name,occurrence,value}],"notFound":[…],"ambiguous":[…],"output"?,"outputFormat"?}`
  - `notFound` — 문서에 없는 필드 이름(또는 범위를 벗어난 순번). 조용히 무시하지 않으므로 오타를 즉시 안다.
  - `ambiguous` — 순번 없이 준 이름이 **여러 곳에 해당**할 때 `{name, matched, total}` 로 보고한다.
    이 신호가 없으면 소비자가 "14개 중 1개만 채운 문서"를 완성본으로 오판한다.
  - `output`/`outputFormat` 은 실제 저장했을 때만 실린다(`--dry-run` 이면 없음).
- 같은 범위를 감싸는 누름틀이나 `이름`과 `이름[0]`에 서로 다른 값을 요청하면 마지막 입력이
  앞의 값을 바꿀 수 있다. 채운 뒤 각 이름과 순번의 값이 그대로 남았는지 확인한다. 값이 충돌하면
  해당 키를 알리고 출력 파일을 쓰지 않는다. `--dry-run`도 메모리에서 같은 검사를 한다.
  `batch fill`은 충돌한 행에 오류를 기록하고 다음 행을 계속 처리한다.
- **실패 시 원본 불변**: 필드 설정이 하나라도 실패하면 출력 파일을 쓰지 않고 종료 코드 1.
- 종료 코드는 §종료 코드 계약 (없는 파일·직렬화/쓰기 실패 1 · 인자/JSON 오류 2)

```bash
# 서식 조사 → 값 채우기 → 산출물 재확인 (전 과정 CLI)
rhwp fields 신청서.hwp --json | jq -r '.fields[].name'
rhwp edit fill-fields 신청서.hwp --data @row.json -o out.hwp --json
rhwp fields out.hwp --json | jq -c '[.fields[]|select(.value!="")|{name,value}]'
```

### `edit replace-text <파일> --find <문자열> --replace <문자열> [옵션]` (#3373)
문서 전체 일괄 치환(본문+표 셀) — 기관명 변경·연도 갱신·용어 정비. 검증된 코어 경로
(`replace_all` — 역순 치환으로 오프셋 안전)를 재사용하므로 새 편집 로직이 없다.
- `--find <문자열>` — 찾을 문자열 (빈 문자열은 exit 2)
- `--replace <문자열>` — 바꿀 문자열 (`""` 이면 삭제)
- `--ignore-case` — 대소문자 무시
- `-o, --output <파일>` — 출력 파일 (기본 `<입력명>_replaced.<입력과 같은 확장자>`, §edit 산출 형식)
- `--dry-run` — **파일을 쓰지 않고** 읽기 전용 검색으로 치환 예정 건수만 보고
- `--json` 봉투: `{"schemaVersion":"1.0","source","find","replace","caseSensitive","dryRun","replacedCount","output"?,"outputFormat"?}`
  - `output`/`outputFormat` 은 실제 저장했을 때만 실린다 — **치환 0건이면 출력 파일을 만들지 않는다**
    (무변경 산출물 금지, dry-run 과 동일하게 파일 경로를 타지 않음).
- **실패 시 원본 불변**: 치환·직렬화·쓰기 실패 시 출력 파일 없이 종료 코드 1.

```bash
# 치환 → 산출물 재독 대조 (전 과정 CLI)
rhwp edit replace-text 공문.hwp --find "2025년" --replace "2026년" -o 개정본.hwp --json
rhwp search 개정본.hwp "2025년" --json | jq .matchCount     # → 0 이어야 함
```

### `edit set-cell <파일> --table <번호> --row <행> --col <열> --text <문자열> [옵션]` (#3381)
표 격자 좌표로 셀 값을 바꾼다. `export-tables`의 `index`/`row`/`col`과 같은 좌표계를 써서
누름틀 없는 표 양식도 발견 → 기록 → 재독 검증을 하나의 주소로 닫는다.

- `--table`/`--row`/`--col` — 본문 최상위 표의 0-based 격자 좌표
- 칸 안의 표(#9587) — `--table` 에 `표/행,열/안쪽 표` 를 이어 쓴다. `3/1,2/0` 은 표 3 의 (1,2)
  칸에 든 안쪽 표 0 이고, `--row`/`--col` 은 그 안쪽 표의 좌표다. 더 깊으면 `3/1,2/0/0,0/1` 처럼
  잇는다. 값은 `export-tables` 의 `index`, `cells[].row`·`col`, `cells[].nested[].index` 다.
  안쪽 표 번호는 칸마다 0부터 다시 매겨지므로 그 번호만으로는 표를 가리킬 수 없다.
  `--json` 봉투의 `table` 은 받은 주소 문자열이다. 칸 안 글상자에 든 표는 거절한다.
  `insert-text-in-cell`·`delete-text-in-cell`·`split-paragraph-in-cell`·`merge-paragraph-in-cell` 도 같은 주소를 받는다.
- `--text <문자열>` — 셀에 넣을 값. 빈 문자열은 비우기이며 줄바꿈·탭은 v1에서 허용하지 않는다.
- `--keep-style` — 셀 안내문의 글자 모양을 유지한다. 기본은 검정·비이탤릭·비진하게로 기록해,
  제출용 양식의 파란 안내문 스타일을 실값이 상속하지 않게 한다 (#3391).
- `-o, --output <파일>` — 출력 파일 (기본 `<입력명>_cell.<입력과 같은 확장자>`, §edit 산출 형식)
- `--dry-run` — 파일을 쓰지 않고 `oldText` → `newText` 변경 예정만 보고한다.
- `--json` 봉투: `{"schemaVersion":"1.0","source","table","row","col","oldText","newText","dryRun","keepStyle","overflow":[…],"output"?,"outputFormat"?}`
- **맞춤 검사(#3480)** — 넣은 값이 칸 폭을 넘치면 `overflow` 로 알린다:
  `[{"target":"table0[2,3]","text":"…","cellWidthPx":214.63,"textWidthPx":440.0,"lines":3}]`
  - 에이전트는 렌더 결과를 보지 않으므로, 신호가 없으면 표 경계를 벗어난 문서를
    완성본으로 판단한다. 이 검사는 **조판 엔진이 있어야** 가능하다.
  - **채우기를 막지 않는다** — 여러 줄이 정상인 칸(주소·사유)도 있으므로 판단은 소비자 몫이다.
  - `--dry-run` 에서도 검사하므로 **파일을 만들기 전에** 알 수 있다.
  - 칸 폭은 `Cell.width` − 안여백, 글자 폭은 첫 문단 `CharShape.base_size` 기준 한글 전각·
    ASCII 반각 **근사**다(넘침 판정용이며 정밀 조판이 아니다). 실측 사례:
    [편집 맞춤 검사](../report/archives/edit_demo_fit_check/README.md).
- 병합으로 덮인 칸은 앵커 좌표를 안내하며 exit 2로 끝난다. 격자 밖 좌표도 exit 2다.
- 실패 시 원본은 불변이며, 범위는 본문 최상위 표와 그 칸 안의 표, 셀 첫 문단이다.

```bash
# 발견 → 기록 → 재독 검증
rhwp export-tables 양식.hwpx --json | jq '.tables[0].cells[:4]'
rhwp edit set-cell 양식.hwpx --table 0 --row 2 --col 1 --text "1,234" -o 작성본.hwpx --json
rhwp export-tables 작성본.hwpx --json | jq '.tables[0].cells[] | select(.row==2 and .col==1).text'
```

### `edit insert-text <파일> --text <문자열> [--section N] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]` (#4990)
문단 좌표에 **새 텍스트를 삽입**한다. `replace-text`/`fill-fields`/`set-cell` 은 있는 값을
바꾸는 축이고, 이 명령은 **없는 자리에 글자를 넣는** 축이다. 새 편집 로직은 없다 —
검증된 코어 `insert_text_native`(스튜디오·세션이 이미 쓰는 경로)만 배선한다.

- `--text <문자열>` (필수) — 넣을 문자열. 빈 문자열은 사용법 오류(exit 2).
- `--section` / `--para` / `--offset` — 구역·문단·문자 오프셋(전부 **0 기준**, `search`
  주소와 같다). 생략하면 0. `--offset` 이 그 문단의 문자 수와 같으면 끝에 붙인다.
  문단 길이를 넘으면 조용히 자르지 않고 exit 2 + 실제 길이를 안내한다.
  구역·문단이 범위를 벗어나도 exit 2.
- `-o, --output <파일>` — 출력 파일(기본 `<입력명>_inserted.<입력과 같은 확장자>`, §edit 산출 형식)
- `--dry-run` — 파일을 쓰지 않고 삽입 예정만 보고
- `--verify` — 저장 직후 IR 자기검증(차이 시 exit 3)
- `--json` 봉투: `{"schemaVersion":"1.0","source","section","paragraph","offset","text","insertedChars","dryRun","changedPages","output"?,"outputFormat"?,"verify"?}`
  - `output`/`outputFormat`/`verify` 는 실제 저장했을 때만 실린다.
- 실패 시 원본 불변.

```bash
rhwp edit insert-text 공문.hwp --section 0 --para 0 --offset 0 --text "긴급: " -o 개정본.hwp --json
rhwp export-text 개정본.hwp --json | jq -r '.pages[0].text' | head -c 20
```

### `edit insert-text-in-cell <파일> --table <번호> --row <행> --col <열> --text <문자열> [--offset N] [--cell-para N] [-o <출력>] [--dry-run] [--verify] [--json]` (#5055)
표 셀의 지정한 문단 오프셋에 텍스트를 삽입한다. 코어
`insert_text_in_cell_native` 경로를 사용하며, `--table`/`--row`/`--col`/`--text`는
필수다. `--cell-para`는 셀 내부 문단 번호(0 기준), `--offset`은 해당 문단의 문자
오프셋(생략하면 0)이다. 셀·문단·오프셋이 범위를 벗어나면 exit 2로 종료하고 원본은
변경하지 않는다.

- `-o, --output <파일>` — 출력 파일 (기본 `<입력명>_cell_inserted.<입력과 같은 확장자>`)
- `--dry-run` — 파일을 쓰지 않고 삽입 예정만 보고한다.
- `--verify` — 저장 직후 IR 자기검증을 수행한다.
- `--json` 봉투에는 `table`/`row`/`col`/`cellPara`/`offset`/`text`/`insertedChars`와
  저장 시 `output`/`outputFormat`/`verify`가 포함된다.

```bash
rhwp edit insert-text-in-cell 양식.hwpx --table 0 --row 1 --col 2 --cell-para 0 \
  --offset 0 --text "추가 문구" -o 작성본.hwpx --verify --json
```

### `edit delete-text <파일> --count N [--section N] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]` (#5011)
문단 좌표에서 글자를 지운다. 코어 `delete_text_native`. `--count` 는 1 이상.

### `edit insert-paragraph <파일> [--section N] [--para N] [-o <출력>] [--dry-run] [--verify] [--json]` (#4992)
지정한 자리에 빈 문단을 끼운다. 앞 문단 서식을 상속한다(한글 Enter). 코어
`insert_paragraph_native` 배선이며 새 편집 로직은 없다.
- `--section` / `--para` — 0 기준. `--para` 가 구역 문단 수와 같으면 끝에 붙인다.
- `-o` / `--dry-run` / `--verify` / `--json` 은 형제 `edit` 과 같다.

### `edit delete-paragraph <파일> [--section N] [--para N] [-o <출력>] [--dry-run] [--verify] [--json]` (#5012)
지정 문단을 지운다. 코어 `delete_paragraph_native`. 구역 마지막 문단은 거부한다.

### `edit merge-paragraph <파일> [--section N] [--para N] [-o <출력>] [--dry-run] [--verify] [--json]` (#5018)
지정 문단을 바로 앞 문단에 합친다. 코어 `merge_paragraph_native`. `--para` 는 합쳐질
문단(1 이상, 0 은 거부).

### `edit set-page-def <파일> --props <JSON> [--section N] [-o <출력>] [--dry-run] [--verify] [--json]`
구역의 용지 설정(너비·높이·여백, HWPUNIT)을 바꾼다. 코어 `set_page_def_native`. `--props` 필수.

### `edit set-section-def <파일> --props <JSON> [--section N] [-o <출력>] [--dry-run] [--verify] [--json]`
구역 정의(머리말 감추기·시작 번호 등)를 바꾼다. 코어 `set_section_def_native`. `--props` 필수.

### `edit insert-page-break <파일> [--section N] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]` (#4993)
문단을 지정 오프셋에서 가르고 새 문단에 쪽 나눔을 넣는다. 코어 `insert_page_break_native` 배선.
`--offset 0`(문단 시작)이면 문단을 가르지 않고 그 문단에만 쪽 나눔을 건다(#7218) — 가르면 원 문단 모양(개요 수준 포함)을
물려받은 빈 문단이 앞에 남아 개요 번호가 비어 보인다. 이미 쪽·구역 나눔이 있는 문단에는 아무것도 하지 않는다.
`--json` 봉투는 `paragraphDelta`(문단 수 변화: offset 0 이면 0, 아니면 1)와 `pageBreakParagraph`(쪽 나눔이 걸린 문단 번호)를 싣는다.

### `edit insert-column-break <파일> [--section N] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]` (#5019)
문단을 지정 오프셋에서 가르고 단 나눔을 넣는다. 코어 `insert_column_break_native` 배선.

<a id="edit-insert-table"></a>

### `edit insert-table <파일> --rows N --cols N [--section N --para N --offset N | --at-field 이름] [--widths 목록] [--alignments 목록] [--repeat-header true|false] [-o <출력>] [--dry-run] [--verify] [--json]` (#5819)

본문에 빈 표를 만든다. `--rows`는 1~65535, `--cols`는 1~256이며 좌표는 0부터 시작한다.
`--at-field`는 이름이 유일한 **본문 필드가 있는 문단 바로 뒤**에 독립된 표를 삽입한다.
필드 이름·ID·안내문·내용을 유지하며 필드 내부를 분할하지 않는다. 좌표 옵션과 함께 쓸 수 없고,
없는 이름·중복 이름·표 셀/글상자 내부 필드는 오류로 거부한다. 후자는 기존 본문 표 생성 명령의 범위 밖이다.

| 옵션 | 계약 |
| --- | --- |
| `--widths 3000,6000,9000` | 열별 HWPUNIT 정수. 개수는 열 수와 같고 각 값은 양수, 합계는 2147483647 이하. 전체 표 폭은 합계다. |
| `--widths 20%,30%,50%` | 기존 기본 표 폭에 대한 양수 비율. 합계 100%, 단위 혼용 불가. 누적 경계를 반올림해 전체 폭을 보존하며 1 HWPUNIT 미만으로 반올림되는 열은 거부한다. |
| `--alignments left,center,right` | 열별 텍스트 문단 정렬. 개수는 열 수와 같아야 한다. 생략하면 삽입 문단의 서식을 상속한다. |
| `--repeat-header true` | 기본값. 첫 행을 머리행으로 지정하고 `repeatHeader=1`, `pageBreak=CELL`로 생성한다. |
| `--repeat-header false` / `--no-repeat-header` | 반복 머리행을 끈다. `pageBreak=CELL`은 유지한다. |

너비를 생략하면 기존 균등 열 폭을 유지한다. 절대 너비는 페이지 폭에 맞추어 자동 축소하지 않는다.
`--dry-run`도 실제 인메모리 생성·입력 검증을 거치며 파일 쓰기만 생략한다. JSON의 `tableParagraph`와
`control`은 생성된 표의 실제 위치, `widths`는 확정된 HWPUNIT 너비다. `--verify`는 저장본의 IR 재파싱 비교이며
한컴 화면·PDF 일치 판정은 아니다.

```bash
rhwp edit insert-table template.hwpx --rows 12 --cols 3 --at-field MR_LIST \
  --widths 20%,30%,50% --alignments left,center,right -o report.hwpx --verify --json
```

MCP `hwp_insert_table`은 `atField`, `widths`, `alignments`, `repeatHeader`로 같은 옵션을 제공한다.
`widths`와 `alignments`는 CLI와 동일한 쉼표 구분 문자열이며 `repeatHeader:false`는 명시적으로 머리행 반복을 끈다.

### `edit set-chart-data <파일> --chart N --data <JSON> [-o <출력>] [--dry-run] [--verify] [--json]`
문서 순번 차트의 숫자 데이터를 바꾼다. 코어 `set_chart_data_by_index_native`. `--chart` 는
문서 순서 1부터(`charts` 와 같다). `--data` 는
`{"labels"?,"series":[{"name"?,"values":["…"]}],"structure"?:bool,"dryRun"?:bool}`.
기본은 계열 수·값 개수·이름·라벨이 다르면 한 칸도 쓰지 않는다. [#5652] `"structure": true` 면
행렬이 목표 상태다 — 행·열 증감(꼬리 기준)·계열명·라벨 변경을 쓰고, 종류별 가드와 거부 사유는
위 `csv-to-chart --structure` 절과 같다. `--dry-run` 도 코어 검증을 거쳐 거부 사유(`invalid[]` + exit 2)와 `changed[]`(`op`)를
보고한다(예전엔 dry-run 이 코어를 건너뛰었다). 봉투에 `changedCount`·`changed`·`wrote` 가 실린다.

### `edit insert-number <파일> [--section N] [--para N] [--offset N] [--count N] [-o <출력>] [--dry-run] [--verify] [--json]`
문단 좌표에 쪽 새 번호로 시작 컨트롤을 넣는다. 코어 `insert_new_number_native`. `--count` 는
시작 쪽 번호(1~65535, 기본 1).

### `edit insert-row <파일> --table <번호> --row <행> [--below] [-o <출력>] [--dry-run] [--verify] [--json]` (#4994)
본문 최상위 표에 행을 끼운다. 코어 `insert_table_row_native`. `--below` 면 지정 행 아래.

### `edit insert-col <파일> --table <번호> --col <열> [--right] [-o <출력>] [--dry-run] [--verify] [--json]` (#4995)
본문 최상위 표에 열을 끼운다. 코어 `insert_table_column_native`. `--right` 면 지정 열 오른쪽.

### `edit delete-row <파일> --table <번호> --row <행> [-o <출력>] [--dry-run] [--verify] [--json]` (#4996)
본문 최상위 표에서 행을 지운다. 코어 `delete_table_row_native`.

### `edit delete-col <파일> --table <번호> --col <열> [-o <출력>] [--dry-run] [--verify] [--json]` (#5009)
본문 최상위 표에서 열을 지운다. 코어 `delete_table_column_native`.

### `edit merge-cells <파일> --table <번호> --row <행> --col <열> --end-row <행> --end-col <열> [-o <출력>] [--dry-run] [--verify] [--json]` (#4997)
본문 최상위 표의 셀 사각형을 병합한다. 코어 `merge_table_cells_native`.

### `edit split-cell <파일> --table <번호> --row <행> --col <열> [-o <출력>] [--dry-run] [--verify] [--json]` (#5010)
본문 최상위 표의 병합 셀을 다시 나눈다. 코어 `split_table_cell_native`.

### `edit split-cell-into <파일> --table <번호> --row <행> --col <열> --rows <행수> --cols <열수> [--equal-row-height] [--merge-first] [-o <출력>] [--dry-run] [--verify] [--json]`
본문 최상위 표의 셀을 n행 × m열로 나눈다. 코어 `split_table_cell_into_native`. `--rows`/`--cols` 는 1 이상.

### `edit resize-table-cell <파일> --table <번호> --row <행> --col <열> [--vertical] [--forward] [-o <출력>] [--dry-run] [--verify] [--json]`
본문 최상위 표의 한 칸 크기를 한 걸음(283 HWPUNIT) 조절한다. 코어 `resize_table_cell_native`. 병합 칸이 있으면 네이티브가 거부한다.

### `edit set-cell-props <파일> --table <번호> --row <행> --col <열> --props <JSON> [-o <출력>] [--dry-run] [--verify] [--json]`
본문 최상위 표 셀의 속성을 JSON 객체로 변경한다. 코어 `set_cell_properties_native`를 사용하며, `--props`에는 `verticalAlign`, 셀 여백 등 지원되는 속성만 지정한다.

### `edit move-table <파일> --table <번호> --dx <가로> --dy <세로> [-o <출력>] [--dry-run] [--verify] [--json]`
본문 최상위 표의 위치 오프셋을 옮긴다. 코어 `move_table_offset_native`. `--dx`/`--dy` 는 HWPUNIT(양수=오른쪽/아래, 음수 허용).

### `edit set-table-props <파일> --table <번호> --props <JSON> [-o <출력>] [--dry-run] [--verify] [--json]`
본문 최상위 표 속성(칸간격·여백·글자처럼·배치 등)을 고친다. 코어 `set_table_properties_native`.
표 번호는 `export-tables` 의 index. `--props` 는 JSON 객체.

### `edit insert-footnote <파일> [--section N] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]` (#4998)
문단 좌표에 각주를 끼운다. 코어 `insert_footnote_native`.

### `edit insert-endnote <파일> [--section N] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]` (#5013)
문단 좌표에 미주를 끼운다. 코어 `insert_endnote_native`.

### `edit delete-footnote <파일> --section N --para N --ctrl N [-o <출력>] [--dry-run] [--verify] [--json]` (#5017)
본문 각주/미주 컨트롤을 지운다. 코어 `delete_footnote_native`. `--section`/`--para`/`--ctrl`
은 필수(0 기준).

### `edit delete-text-in-footnote <파일> --count N [--section N] [--para N] [--ctrl N] [--fn-para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]`
각주/미주 문단에서 글자를 지운다. 코어 `delete_text_in_footnote_native`. `--count` 는 1 이상.

### `edit group-shapes <파일> --targets P,C;P,C [--section N] [-o <출력>] [--dry-run] [--verify] [--json]`
같은 구역의 같은 쪽에 배치된 도형·그림을 하나로 묶는다. 코어 `group_shapes_native`.
대상 개체의 배치 쪽을 확인할 수 없거나 여러 쪽에 걸쳐 선택하면 문서를 수정하기 전에 거절한다. `--targets`는
`para,ctrl;para,ctrl` (0 기준, 2개 이상). `--target P,C` 를 여러 번 써도 같다.

### `edit add-bookmark <파일> --name <이름> [--section N] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]` (#5026)
지정 좌표에 책갈피를 넣는다. 코어 `add_bookmark_native`. `--name` 필수. 같은 이름은 거부.

### `edit delete-bookmark <파일> --section N --para N --ctrl N [-o <출력>] [--dry-run] [--verify] [--json]` (#5027)
책갈피 컨트롤을 지운다. 코어 `delete_bookmark_native`. `--section`/`--para`/`--ctrl` 필수.

### `edit rename-bookmark <파일> --section N --para N --ctrl N --name <이름> [-o <출력>] [--dry-run] [--verify] [--json]` (#5033)
책갈피 이름을 바꾼다. 코어 `rename_bookmark_native`. `--section`/`--para`/`--ctrl`/`--name` 필수. 같은 이름은 거부.

### `edit delete-header-footer <파일> --header|--footer [--section N] [--apply-to 0|1|2] [-o <출력>] [--dry-run] [--verify] [--json]` (#5039)
머리말/꼬리말 컨트롤을 지운다. 코어 `delete_header_footer_native`. `--header` 또는 `--footer` 필수.
`--apply-to` 는 0 양쪽·1 짝수·2 홀수(기본 0).

### `edit insert-header-footer-text <파일> --header|--footer --text <문자열> [--section N] [--apply-to 0|1|2] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]`
기존 머리말/꼬리말 문단에 텍스트를 끼운다. 코어 `insert_text_in_header_footer_native`. `--header` 또는 `--footer` 와 `--text` 필수. 빈 문자열은 거부. `--para` 는 머리말/꼬리말 안 문단(기본 0).

### `edit set-header-footer-text <파일> --header|--footer --text <문자열> [--section N] [--apply-to 0|1|2] [--para N] [-o <출력>] [--dry-run] [--verify] [--json]`
기존 머리말/꼬리말 문단 텍스트를 통째로 바꾼다. 코어 `delete_text_in_header_footer_native` + `insert_text_in_header_footer_native`. `--header` 또는 `--footer` 와 `--text` 필수.

### `edit delete-hf-text <파일> --header|--footer --count <글자수> [--section N] [--apply-to 0|1|2] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]`
기존 머리말/꼬리말 문단에서 글자를 지운다. 코어 `delete_text_in_header_footer_native`. `--header` 또는 `--footer` 와 `--count`(1 이상) 필수.

### `edit split-paragraph-in-hf <파일> --header|--footer [--section N] [--apply-to 0|1|2] [--para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]`
기존 머리말/꼬리말 문단을 오프셋에서 나눈다. 코어 `split_paragraph_in_header_footer_native`. `--header` 또는 `--footer` 필수.

### `edit merge-paragraph-in-hf <파일> --header|--footer [--section N] [--apply-to 0|1|2] [--para N] [-o <출력>] [--dry-run] [--verify] [--json]`
머리말/꼬리말 문단을 바로 앞 문단과 합친다. 코어 `merge_paragraph_in_header_footer_native`. `--header` 또는 `--footer` 필수. `--para` 는 합쳐질 문단(기본 1, 0은 거부).

### `edit split-paragraph-in-cell <파일> --table N --row N --col N [--cell-para N] [--offset N] [-o <출력>] [--dry-run] [--verify] [--json]`
표 셀 문단을 오프셋에서 나눈다. 코어 `split_paragraph_in_cell_native`. `--table`/`--row`/`--col` 필수. `--cell-para` 는 셀 안 문단(기본 0).

### `edit merge-paragraph-in-cell <파일> --table N --row N --col N [--cell-para N] [-o <출력>] [--dry-run] [--verify] [--json]`
표 셀 문단을 바로 앞 문단과 합친다. 코어 `merge_paragraph_in_cell_native`. `--table`/`--row`/`--col` 필수. `--cell-para` 는 합쳐질 문단(기본 1, 0은 거부).

### `edit apply-char-format <파일> --props <JSON> [--section N] [--para N] [--offset N] [--count N] [-o <출력>] [--dry-run] [--verify] [--json]`
본문 문단 글자 범위에 글자 서식을 적용한다. 코어 `apply_char_format_native`. `--props` 필수(예: `{"bold":true}`). `--count` 생략 시 문단 끝까지.
글꼴은 ID(`fontId`·`fontIds`) 대신 이름 `fontName`(예: `{"fontName":"HY헤드라인M"}`)으로도 줄 수 있다. 문서 글꼴 목록에
없으면 언어 슬롯마다 새로 등록하고 일곱 슬롯 모두 그 이름을 가리킨다. `fontId`·`fontIds` 와 함께 주면 거부한다.
`apply-char-format-in-cell`·머리말/꼬리말 글자 서식도 같은 키를 받는다.

### `edit apply-para-format <파일> --props <JSON> [--section N] [--para N] [-o <출력>] [--dry-run] [--verify] [--json]`
본문 문단에 문단 서식을 적용한다. 코어 `apply_para_format_native`. `--props` 필수(예: `{"alignment":"center"}`).

### `edit apply-style <파일> --style N [--section N] [--para N] [-o <출력>] [--dry-run] [--verify] [--json]`
본문 문단에 스타일을 적용한다. 코어 `apply_style_native`. `--style` 은 docInfo 스타일 인덱스.

### `edit apply-cell-style <파일> --table N --row N --col N --style N [--cell-para N] [-o <출력>] [--dry-run] [--verify] [--json]`
표 셀 문단에 스타일을 적용한다. 코어 `apply_cell_style_native`. `--table`/`--row`/`--col`/`--style` 필수.

### `edit apply-para-format-in-cell <파일> --table N --row N --col N --props <JSON> [--cell-para N] [-o <출력>] [--dry-run] [--verify] [--json]`
표 셀 문단에 문단 서식을 적용한다. 코어 `apply_para_format_in_cell_native`. `--table`/`--row`/`--col`/`--props` 필수.

### `edit delete-control <파일> --section N --para N --ctrl N [-o <출력>] [--dry-run] [--verify] [--json]` (#5041)
문단이 담은 컨트롤 하나를 지운다(갈래 무관). 코어 `delete_control_native`. `--section`/`--para`/`--ctrl` 필수.

### `edit delete-table <파일> --table <번호> [-o <출력>] [--dry-run] [--verify] [--json]` (#5028)
본문 최상위 표를 지운다. 코어 `delete_table_control_native`. 좌표는 `export-tables` 의 index.

### `edit insert-header-footer <파일> --header|--footer [--section N] [--apply-to 0|1|2] [-o <출력>] [--dry-run] [--verify] [--json]` (#5036)
머리말 또는 꼬리말을 만든다. 코어 `create_header_footer_native`. `--header`/`--footer` 중
하나 필수. `--apply-to` 는 0 양쪽·1 짝수·2 홀수(기본 0). 같은 적용 대상이 있으면 거부.

### `edit set-equation-properties <파일> --section N --para N --ctrl N --props <JSON> [-o <출력>] [--dry-run] [--verify] [--json]`

본문 수식 속성을 바꾼다. 코어 `set_equation_properties_native`. `--section`/`--para`/`--ctrl`/`--props`는 필수다 (예: `{"script":"x^2"}`).

### `edit insert-shape <파일> --width N --height N [--section N] [--para N] [--offset N] [--x N] [--y N] [--shape rectangle] [--wrap InFrontOfText] [--treat-as-char] [-o <출력>] [--dry-run] [--verify] [--json]`

본문 문단에 도형(기본 사각형)을 끼운다. 코어 `create_shape_control_native` 배선이며 새 편집 로직은 없다.

- `--width` / `--height` (필수) — HWPUNIT. 둘 다 0 이면 거부.
- `--section` / `--para` / `--offset` — 0 기준. 생략하면 0.
- `--x` / `--y` — 가로·세로 오프셋(HWPUNIT, 기본 0).
- `--shape` — `rectangle`(기본)·`ellipse`·`line`·`textbox`·`polygon`·`arc`.
- `--wrap` — `InFrontOfText`(기본) 등 네이티브가 받는 감싸기 값.
- `--json` 봉투: `section`/`paragraph`/`offset`/`width`/`height`/`x`/`y`.

### `edit delete-shape <파일> --section N --para N --ctrl N [-o <출력>] [--dry-run] [--verify] [--json]`
본문 도형 컨트롤을 지운다. 코어 `delete_shape_control_native` 배선이며 새 편집 로직은 없다.
`--section`/`--para`/`--ctrl` 은 필수(0 기준). 지정 컨트롤이 Shape 이 아니면 거부한다.

### `edit insert-image <파일> --image <그림> [--page N] [--x N --y N] [--width N --height N] [-o <출력>] [--dry-run] [--verify] [--json]` (#3719 §6-5)
도장·서명 같은 그림을 쪽 좌표에 붙인다 — 채워 넣은 서식에 직인을 얹는 실물 제출의 마지막 조각.
- `--image <그림>` (필수) — 지원 형식은 `png`·`jpg`·`jpeg`·`bmp`·`tif`·`tiff` 뿐(확장자와 내용
  둘 다 검사). 그 밖은 사용법 오류(exit 2)로 문서를 읽기 전에 끊는다.
- **좌표·크기 단위는 전부 HWPUNIT(1/7200 inch)이며 픽셀이 아니다**(A4 세로 = 59528×84188).
  용지 왼쪽 위 모서리 기준 `(x, y)` 에 떠 있는 그림으로 놓는다.
  - `--page <번호>` — 붙일 쪽(0부터). 생략하면 0쪽. 범위를 벗어나면 exit 2.
  - `--x`, `--y` — 생략하면 0
  - `--width`, `--height` — 둘 다 생략하면 원본 픽셀을 96dpi 로 환산, 한쪽만 주면 원본
    비율을 지켜 다른 쪽을 계산한다. `0` 은 사용법 오류(1 이상이어야 함).
- **쪽 밖으로 나가도 자르지 않는다** — `overflow` 로만 알린다(에이전트는 렌더를 보지
  않으므로 신호가 없으면 잘려 나간 도장을 완성본으로 오판한다).
- `-o, --output <파일>` — 출력 파일(기본 `<입력명>_image.<입력과 같은 확장자>`, §edit 산출 형식)
- `--dry-run` — 파일을 쓰지 않고 배치 예정만 보고
- `--verify` — 저장 직후 IR 자기검증(차이 시 exit 3)
- `--json` 봉투: `{"schemaVersion":"1.0","source","image","page","x","y","width","height","binDataId","section","paragraph","ctrl","dryRun","changedPages","overflow":[{"page","paperWidthHu","paperHeightHu","rightHu","bottomHu","overflowXHu","overflowYHu"}],"output"?,"outputFormat"?,"verify"?}`
  - `binDataId` 는 실제로 저장했을 때만 값이 실린다(방금 삽입한 그림의 BinData 참조 —
    같은 그림 재사용이나 산출물 감사용 주소). `overflow` 는 넘칠 때만 원소 1개, 아니면 `[]`.
  - `section`·`paragraph`·`ctrl` 은 그림을 붙인 문단과 그 안의 컨트롤 번호다. `ctrl` 은
    실제로 저장했을 때만 값이 실리고 `--dry-run` 이면 `null` 이다.
- 그림 설명(대체 텍스트)은 삽입한 파일명을 그대로 쓴다(한컴 개체 속성에 노출).
- 실패 시 원본 불변, 산출 형식은 `edit` 5종과 같은 §edit 산출 형식 규약을 따른다.

```bash
rhwp edit insert-image 신청서_filled.hwp --image samples/images/moogung.jpg \
  --page 0 --x 50000 --y 70000 --width 5000 --height 5000 \
  -o 제출본.hwp --json | jq '{output, overflow}'
```

### `edit insert-picture <파일> --image <그림> [--section N --para N | --table N --row N --col N [--cell-para N]] [--offset N] [--width N] [--height N] [--x N] [--y N] [-o <출력>] [--dry-run] [--verify] [--json]`

`insert-image`와 `insert-picture`는 모두 `--wrap front|behind|square|top-bottom|tight|through`로
글 앞으로, 글 뒤로, 어울림, 자리 차지, 밀착, 관통을 선택한다. `--treat-as-char`는 글자처럼
취급을 켠다. 두 옵션은 독립적이며 생략하면 삽입 방식의 기본 배치를 쓴다.
MCP에서는 각각 `wrap`, `treatAsChar`로 전달한다.

문단 좌표에 **본문 그림**을 끼운다. `insert-image` 는 도장·서명용 쪽 좌표(용지 기준 floating)
축이고, 이 명령은 `search` 와 같은 구역·문단·문자 오프셋에 코어 `insert_picture_native` 만
배선한다. 새 편집 로직은 없다. 그림 바이트는 파일 그대로 넘긴다.

- `--image <그림>` (필수) — `png`·`jpg`·`jpeg`·`bmp`·`tif`·`tiff`. 확장자·내용 둘 다 검사.
- `--section` / `--para` / `--offset` — 0 기준. 생략하면 0.
- `--table` / `--row` / `--col` [`--cell-para`] — 주면 본문 최상위 표(`export-tables` 의 `index`)의
  그 칸 문단 안에 넣는다(코어 `insert_picture_in_cell_native`). 그림이 칸과 함께 움직인다.
  `--section`/`--para` 와 함께 쓰면 exit 2. `--offset` 은 칸 문단 안 문자 오프셋, `--x`/`--y` 는 칸
  문단 기준 거리다.
- `--width` / `--height` — HWPUNIT. 생략 시 원본 픽셀 ×75, 한쪽만 주면 비율 유지.
- `--x` / `--y` — 용지 기준 위치(HWPUNIT, 기본 0).
- `--json` 봉투: `image`·`section`·`paragraph`·`offset`·`x`·`y`·`width`·`height`·`binDataId`·`ctrl`.
  `section`·`paragraph`·`ctrl` 을 `set-picture`·`delete-picture` 에 그대로 넘긴다. `--dry-run`
  이면 그림을 넣지 않으므로 `ctrl` 은 `null` 이다. 표 칸에 넣으면 `section`·`paragraph` 는 표를
  담은 본문 문단이고, `table`·`row`·`col`·`cellPara` 와 칸 문단 안 번호 `cellCtrl` 을 싣는다. 이때
  `ctrl` 은 `null`이다. 칸 속성 변경은 같은 칸 주소와 `cellCtrl`을 `--ctrl`로 전달한다.

```bash
rhwp edit insert-picture 공문.hwp --image assets/logo/logo-16.png \
  --section 0 --para 0 --offset 0 --width 1200 --height 1200 \
  -o 그림본.hwp --json | jq '{section, paragraph, ctrl, binDataId}'
```

### `edit delete-picture <파일> --section N --para N --ctrl N [-o <출력>] [--dry-run] [--verify] [--json]`
본문 그림 컨트롤을 지운다. 코어 `delete_picture_control_native`. `--section`/`--para`/`--ctrl`
은 필수(0 기준). 인덱스는 문서를 스캔해 Picture 컨트롤을 고른다(하드코드 금지).

```bash
rhwp edit delete-picture 그림본.hwp --section 0 --para 0 --ctrl 0 -o 지움.hwp --json
```

### `edit replace-image <파일> --image <그림> --ctrl N (--section N --para N | --table N --row N --col N [--cell-para N]) [-o <출력>] [--dry-run] [--verify] [--json]`

기존 본문 또는 표 칸 그림의 이미지 바이트를 교체한다. 그림 틀의 크기, 위치, 글자처럼 취급 여부,
소속, 테두리, 캡션과 z-순서를 유지한다. 자르기 범위와 원본 픽셀 크기는 새 이미지 전체에 맞춘다.
PNG·JPEG·BMP·TIFF를 지원하며 이미지 형식은 파일 내용으로 판정한다. 표 칸 주소는
`insert-picture`와 같고, `--ctrl`은 해당 칸 문단의 컨트롤 번호다.

```bash
rhwp edit replace-image 신청서.hwpx --section 0 --para 5 --ctrl 0 --image 확인증.png -o completed.hwpx --verify
rhwp edit replace-image 신청서.hwp --table 0 --row 1 --col 0 --ctrl 0 --image 확인증.png -o completed.hwp --verify
```

MCP의 `hwp_replace_image`와 Rust의 `assign_picture_image_native`도 같은 그림 교체 경로를 사용한다.

### `edit set-picture <파일> (--section N --para N | --table N --row N --col N [--cell-para N]) --ctrl N --props <JSON> [-o <출력>] [--dry-run] [--verify] [--json]`
본문 또는 표 칸 그림 속성을 바꾼다. `--ctrl`과 `--props`는 필수다. 본문은 `--section`과
`--para`를, 칸은 `--table`·`--row`·`--col`과 선택적인 `--cell-para`(기본 0)를 쓴다.
두 주소는 함께 쓸 수 없다. 번호는 0부터 시작한다. 칸 안에서는 `--ctrl`에 `cellCtrl`을 쓴다.
`--props` 예:
`{"brightness":50}`, `{"treatAsChar":true}`, `{"textWrap":"TopAndBottom","horzAlign":"Center"}`.

`--props` 는 JSON 객체여야 하고, 아래 키와 값만 받는다. 모르는 키나 허용하지 않는 값이 하나라도
있으면 문서를 쓰지 않고 exit 2 로 끝난다(`--dry-run` 도 같다). 열거 값은 대소문자를 구분한다.
`set-hf-picture` 의 `--props` 도 같은 키를 받는다(캡션 만들기는 지원하지 않는다).
동일 키를 두 번 쓴 JSON은 거부한다. Unicode escape로 쓴 키·값도 JSON 의미대로 해석하며,
검사에서 확인한 값과 실제 저장에 적용하는 값이 같다. 이 규칙은 `set-hf-picture`·`set-shape`에도 적용된다.

| 키 | 값 |
|---|---|
| `width`, `height` | 0 이상 정수(HWPUNIT) |
| `treatAsChar`, `restrictInPage`, `allowOverlap`, `sizeProtect`, `horzFlip`, `vertFlip` | `true`/`false` |
| `textWrap` | `Square`, `Tight`, `Through`, `TopAndBottom`, `BehindText`, `InFrontOfText` |
| `vertRelTo` | `Paper`, `Page`, `Para` |
| `horzRelTo` | `Paper`, `Page`, `Column`, `Para` |
| `vertAlign` | `Top`, `Center`, `Bottom` |
| `horzAlign` | `Left`, `Center`, `Right` |
| `vertOffset`, `horzOffset`, `cropLeft`, `cropTop`, `cropRight`, `cropBottom`, `borderWidth` | 정수 (i32) |
| `brightness`, `contrast` | -128~127 정수 |
| `transparency` | 0~100 정수 |
| `effect` | `RealPic`, `GrayScale`, `BlackWhite`, `Pattern8x8` |
| `rotationAngle`, `paddingLeft`/`Top`/`Right`/`Bottom`, `outerMarginLeft`/`Top`/`Right`/`Bottom` | 정수 (i16) |
| `borderColor` | 0 이상 정수 |
| `description` | 문자열 |
| `hasCaption` | `true` 면 캡션을 만들고 `false` 면 지운다 |
| `captionDirection` | `Left`, `Right`, `Top`, `Bottom` (`"hasCaption": true` 와 함께) |
| `captionVertAlign` | `Top`, `Center`, `Bottom` (`"hasCaption": true` 와 함께) |
| `captionWidth`, `captionSpacing`, `captionIncludeMargin` | 정수·정수·`true`/`false` (`"hasCaption": true` 와 함께) |

```bash
rhwp edit set-picture 그림본.hwp --section 0 --para 0 --ctrl 0 \
  --props '{"brightness":50}' -o 조정본.hwp --json
```

### `edit move-picture <파일> --section N --para N --ctrl N (--to-para N [--to-section N] | --table N --row N --col N [--cell-para N]) [--to-offset N] [--x N] [--y N] [-o <출력>] [--dry-run] [--verify] [--json]`
본문의 떠 있는 그림(글자처럼 취급 아님)을 다른 본문 문단이나 표 칸 문단으로 옮긴다. 코어
`relocate_floating_picture_native`. 그림이 기준으로 삼는 문단(조판 부호)이 옮긴 자리로 바뀌므로
그림이 그 문단·칸과 함께 움직인다. 그림 데이터(BinData)는 그대로 둔다.

- `--section`/`--para`/`--ctrl` (필수) — 옮길 그림. 글자처럼 취급하는 그림이나 그림이 아닌 컨트롤이면
  exit 1 이다(`--dry-run` 도 같다).
- 옮길 자리는 `--to-para`(본문 문단, `--to-section` 생략 시 같은 구역)와 `--table`/`--row`/`--col`
  (표 칸 문단) 중 하나다. 둘 다 없거나 둘 다 주면 exit 2.
- `--to-offset` — 옮길 문단 안 문자 오프셋(기본 0).
- `--x`/`--y` — 그림의 가로·세로 기준에서의 거리(HWPUNIT, 음수 허용). 생략하면 본문 문단으로 옮길
  때는 기존 값을 그대로 쓰고, 표 칸으로 옮길 때는 0 이다. 표 칸으로 옮기면 세로 기준이 문단,
  가로 기준이 단으로 바뀐다.
- `--json` 봉투: `section`·`paragraph`·`ctrl`(옮기기 전), `toSection`·`toParagraph`·`toOffset`·`toCtrl`
  (옮긴 뒤), `table`·`row`·`col`·`cellPara`·`cellCtrl`, `x`·`y`. 표 칸으로 옮기면 `toCtrl` 은 `null`
  이고 칸 문단 안 번호를 `cellCtrl` 에 싣는다. `--dry-run` 이면 `toCtrl`·`cellCtrl` 은 `null` 이다.

```bash
rhwp edit move-picture 그림본.hwp --section 0 --para 3 --ctrl 0 --to-para 8 -o 옮김.hwp --json
rhwp edit move-picture 그림본.hwp --section 0 --para 3 --ctrl 0 --table 0 --row 1 --col 2 -o 칸.hwp --json
```

### `edit set-shape <파일> --section N --para N --ctrl N --props <JSON> [-o <출력>] [--dry-run] [--verify] [--json]`
본문 도형(사각형·타원·선·호·다각형·글상자 등) 속성을 바꾼다. 코어 `set_shape_properties_native`.
`--props` 는 `set-picture` 와 같은 방식으로 검사한다. JSON 객체가 아니거나 모르는 키·허용하지 않는
값이 하나라도 있으면 문서를 쓰지 않고 exit 2 로 끝난다. 도형 컨트롤을 가리키지 않으면 exit 1 이다.

| 키 | 값 |
|---|---|
| `width`, `height`, `vertOffset`, `horzOffset` | 0 이상 정수(HWPUNIT) |
| `treatAsChar`, `restrictInPage`, `allowOverlap`, `sizeProtect`, `horzFlip`, `vertFlip`, `restoreStoredZero` | `true`/`false` |
| `textWrap`, `vertRelTo`, `horzRelTo`, `vertAlign`, `horzAlign` | `set-picture` 와 같다 |
| `dropCapStyle` | `None`, `DoubleLine`, `TripleLine`, `Margin` |
| `outerMarginLeft`/`Top`/`Right`/`Bottom`, `rotationAngle` | 정수 (i16) |
| `description` | 문자열 |
| `borderColor`, `fillBgColor`, `fillPatColor`, `shadowColor` | 0 이상 정수 (색) |
| `borderWidth`, `fillPatType`, `shadowOffsetX`, `shadowOffsetY` | 정수 (i32) |
| `lineType`, `arrowStart`, `arrowEnd` | 0~63 정수 |
| `lineEndShape`, `arrowStartSize`, `arrowEndSize` | 0~15 정수 |
| `fillType` | `none`, `solid`, `gradient`, `image` |
| `fillAlpha`, `roundRate` | 0~255 정수 (`roundRate` 는 사각형에만 적용) |
| `gradientType`, `gradientAngle`, `gradientCenterX`, `gradientCenterY`, `gradientBlur` | 정수 (i16) |
| `shadowType` | 0 이상 정수 |
| `tbMarginLeft`/`Right`/`Top`/`Bottom`, `tbVerticalAlign` | 정수 (i16) / `Top`, `Center`, `Bottom` (글상자에만 적용) |
| `hasCaption`, `caption*` | `set-picture` 와 같다 |

```bash
rhwp edit set-shape 도형본.hwp --section 0 --para 2 --ctrl 0 \
  --props '{"textWrap":"TopAndBottom","horzAlign":"Center"}' -o 조정본.hwp --json
```

### `edit ungroup-shape <파일> --section N --para N --ctrl N [-o <출력>] [--dry-run] [--verify] [--json]`
본문 GroupShape 를 풀어 자식 개체를 되돌린다. 코어 `ungroup_shape_native`. `--section`/`--para`/`--ctrl`
은 필수(0 기준). 인덱스는 문서를 스캔해 GroupShape 를 고른다(하드코드 금지).

```bash
rhwp edit ungroup-shape 묶음.hwp --section 0 --para 0 --ctrl 0 -o 풀림.hwp --json
```

### `edit redact <파일> [--kind …] [--mask <문자>] [--dry-run] [--no-raw] [-o <출력>|--in-place]` (#3719 §6-11)
공개 전 개인정보 마스킹 — 주민등록번호·전화번호·이메일·카드번호를 찾아 **자릿수를 유지한 채**
가린다. 탐지는 읽기 전용 코어(`document_core::queries::pii_scan`)가 하고, 실제 변경은 검증된
치환 경로(`replace_all_native`)를 재사용하므로 새 편집 로직이 없다. 주소는 `grep` 재사용이라
매치마다 구역·문단·**쪽**·문자 오프셋이 따라온다.

- `--kind <목록>` — `ssn|phone|email|card|all` 을 쉼표로 나열 (기본 `all`)
- `--mask <문자>` — 마스킹 문자 **한 글자**. 영숫자는 거부한다(본문과 구별 불가). 두 글자
  이상이면 자릿수 보존이 깨지므로 조용히 자르지 않고 exit 2.
- `--dry-run` — **권장 첫 단계**. 파일을 만들지 않고 `findings[]` 만 보고한다.
- `--no-raw` — `findings[].raw`(원문 개인정보)를 봉투/사람용 출력 양쪽에서 **뺀다**(생략,
  `null` 아님). `kind`/`masked`/`section`/`paragraph`/`page`/`charOffset` 은 그대로 남으므로
  위치·건수 검토는 그대로 되고, 로그·이슈에 봉투를 그대로 붙여도 원문이 새지 않는다.
  기본값은 이전과 동일(`raw` 포함) — 기존 계약을 바꾸지 않는다.
- `-o, --output <파일>` / `--in-place` — 둘 중 하나가 **반드시** 필요하다(§원본 보호).
- `--verify` — 저장 직후 IR 자기검증(차이 시 exit 3, #3702)
- `--json` 봉투:
  `{"schemaVersion":"1.0","source","kinds","mask","dryRun","inPlace","noRaw","findingCount",`
  `"findings":[{"kind","raw"?,"masked","section","paragraph","page","charOffset"}],`
  `"redactedCount","changedPages","output"?,"outputFormat"?,"verify"?}`
  - `output`/`outputFormat`/`verify` 는 실제 저장했을 때만 실린다 — **탐지 0건이면 출력
    파일을 만들지 않는다**.
  - `findings[].raw` 는 `--no-raw` 를 주면 필드 자체가 빠진다(`raw"?`).

**탐지 규칙(보수적)** — 마스킹은 되돌릴 수 없고 오탐은 본문을 훼손하므로, 형태가 맞아도
검증을 통과하지 못하면 **탐지하지 않는다**.

| 종류 | 형태 | 추가 검증 |
| --- | --- | --- |
| `ssn` | `######-#######` | 생년월일 실재(윤년 포함) + 성별/세기 코드 1~8 + mod 11 검증 숫자 |
| `card` | `4-4-4-4`(`-`/공백), Amex `4-6-5`, 연속 15·16자리 | Luhn |
| `phone` | `01[016789]-3~4자리-4자리`, `02-3~4자리-4자리` | 하이픈 필수 |
| `email` | `지역부@라벨(.라벨)+` | 라벨 2개 이상 + 최상위 도메인 영문 2자 이상 |

- 앞뒤가 숫자면 더 긴 토큰의 일부로 보고 버린다(계좌번호 안의 16자리 부분열 오인 방지).
- **02 외 지역번호, 13·14·19자리 카드, 여권번호·계좌번호는 v1 범위 밖**이다 — 체크섬이
  없거나 문서번호와 구별할 근거가 없어 보수적 판정이 불가능하다. 근거와 확장 조건은
  [처리 기록](../report/archives/task_m100_redact/README.md)에 있다.

**원본 보호** — `-o` 도 `--in-place` 도 없으면 **실행하지 않는다**(exit 2). 다른 `edit`
명령과 달리 `_redacted.hwp` 같은 기본 이름도 만들지 않는다. `-o` 가 원본 자신을 가리켜도
같은 이유로 거부한다. 쓰기는 원자적이라 `--in-place` 도중 실패해도 원본이 잘리지 않는다.

> `findings[].raw` 는 **원문 개인정보 그 자체**다. 감사를 위해 넣었지만 로그·이슈에 그대로
> 붙이면 유출 경로가 된다. **로그·이슈에 봉투를 그대로 붙여야 한다면 `--no-raw` 를 써서
> `raw` 를 애초에 빼라.**

```bash
# 권장 흐름: 먼저 무엇이 지워질지 본다 → 확인 후 적용
rhwp edit redact 계약서.hwp --dry-run --json | jq '.findings[] | {kind, page, masked}'
rhwp edit redact 계약서.hwp --dry-run --no-raw --json > 검토용.json   # raw 없이 그대로 첨부 가능
rhwp edit redact 계약서.hwp -o 공개본.hwp --verify --json | jq '{redactedCount, changedPages}'
rhwp edit redact 계약서.hwp --kind ssn,card -o 공개본.hwp --json   # 종류를 좁힐 수도 있다
```

### `edit sanitize <파일> [--keep-preview] [-o <출력>] [--json]` (#3719 §6-11)
문서 메타데이터 제거 — 작성자·제목·주제·최종수정자·작성/수정 일시·미리보기.
**본문 내용은 건드리지 않는다**(`export-text` 결과가 전후 동일).

- `--keep-preview` — 미리보기 **이미지**를 남긴다(기본은 제거). 미리보기 텍스트는 언제나 대상.
- `-o, --output <파일>` — 출력 파일 (기본 `<입력명>_sanitized.<입력과 같은 확장자>`)
- `--json` 봉투:
  `{"schemaVersion":"1.0","source","keepPreview","removedCount","removed":[{"field","before"}],"output","outputFormat"}`

지우는 대상은 셋이다.

1. **OLE 요약 정보**(`\x05HwpSummaryInformation`) — `title`·`subject`·`author`·`keywords`·
   `comments`·`lastSavedBy`·`revisionNumber`·`dateString`(문자열)과 `createdAt`·
   `lastSavedAt`·`lastPrintedAt`(FILETIME → ISO 8601 로 보고). 속성 오프셋 표가 절대 위치를
   담고 있어 **바이트 길이를 바꾸지 않고** 비운다.
2. **HWPX 저작자 메타**(`Contents/content.hpf` 의 `<opf:metadata>`) — 직렬화기가 원본에서
   그대로 splice 하는 유일한 저작자 경로다. 중립 블록으로 교체한다.
3. **미리보기**(PrvText·PrvImage) — ZIP 엔트리와 HWP5 계약 스트림 양쪽.

`removed[]` 는 **거짓 보고를 하지 않는다**. HWP5 직렬화기는 PrvText 가 비면 본문 앞부분으로
다시 채우므로, 미리보기 텍스트는 **지금 본문과 다를 때만**(= 예전 판의 잔재일 때만) 지우고
보고한다. HWPX 원본의 `/HwpSummaryInformation` 은 파일에 없던 계약 fallback 상수라 HWPX 로
저장할 때는 손대지 않고, HWP5 로 변환할 때만 처리한다. 그래서 **두 번째 실행은
`removedCount: 0`** 이다 — 첫 실행이 실제로 지웠다는 증거다.

```bash
rhwp edit sanitize 보고서.hwp -o 배포본.hwp --json | jq '.removed[] | "\(.field): \(.before)"'
rhwp edit sanitize 배포본.hwp -o /tmp/재확인.hwp --json | jq .removedCount   # → 0
```

### `edit` 산출 형식 (#3383)
`edit` 56종(`fill-fields`/`replace-text`/`set-cell`/`insert-text-in-cell`/`delete-text-in-cell`/`insert-text`/`delete-text`/`insert-paragraph`/`delete-paragraph`/`merge-paragraph`/`split-paragraph`/`insert-page-break`/`insert-column-break`/`insert-table`/`insert-row`/`insert-col`/`delete-row`/`delete-col`/`merge-cells`/`split-cell`/`split-cell-into`/`split-table`/`fit-table`/`resize-table`/`merge-table`/`set-column-widths`/`insert-footnote`/`insert-endnote`/`delete-footnote`/`delete-equation`/`add-bookmark`/`delete-bookmark`/`delete-table`/`rename-bookmark`/`delete-header-footer`/`insert-header-footer-text`/`set-header-footer-text`/`delete-hf-text`/`split-paragraph-in-hf`/`merge-paragraph-in-hf`/`split-paragraph-in-cell`/`merge-paragraph-in-cell`/`apply-char-format`/`apply-para-format`/`apply-style`/`apply-cell-style`/`delete-control`/`insert-header-footer`/`insert-field-in-hf`/`set-column-def`/`set-numbering-restart`/`set-page-hide`/`transpose-table`/`insert-image`/`redact`/`sanitize`)은
**입력 형식을 보존**한다.

- HWPX 입력 → HWPX 산출(`export_hwpx_native`), 기본 확장자도 `.hwpx`
- 그 밖의 입력(HWP5/HWP3) → HWP5 산출. 이때 직렬화는 **어댑터 경유**
  (`export_hwp_with_adapter`)라 HWPX→HWP IR 매핑(#178)을 건너뛰지 않는다.
- `--json` 봉투의 `outputFormat` 이 실제 저장 형식을 보고한다. 값은 `info --json` 의
  `format` 과 같은 어휘(`"hwp5"`/`"hwpx"`)라 두 봉투를 그대로 대조할 수 있다.
- 예외 하나: HWPX 입력에 `-o ….hwp` 를 **명시**하면 그 경로를 그대로 존중해 HWP5 로
  저장하되(기존 스크립트 호환), 형식이 바뀐다는 사실과 이미지·차트 유실 가능성을
  stderr 로 경고한다. 반대로 HWP 입력에 `-o ….hwpx` 를 줘도 형식은 바뀌지 않으며
  (경고만 출력) 형식 변환은 `export-hwpx` 가 담당한다.

종전에는 세 명령 모두 HWP5 를 강제 산출해 HWPX 양식이 조용히 `.hwp` 로 바뀌었고,
어댑터 없는 경로라 실물 정부 양식에서 차트·이미지 페이지가 유실됐다(#3383).

---

## 3. 변환·비교

### `convert <입력.hwp|.hwpx> <출력.hwp> [--verify] [--verify-pages] [--output-password-stdin]`
배포용(읽기전용) HWP → 편집 가능 HWP 변환. 출력은 항상 `.hwp`.
- 출력 확장자는 대소문자 무시 `.hwp`만 허용한다. 확장자가 없거나 `.hwpx` 등 다른 확장자면 입력을
  읽거나 파일을 쓰기 전에 사용법 오류(exit 2)로 거부하고, HWPX 변환에는 `export-hwpx`를 안내한다.
- `--verify` — 저장 후 산출물을 재파싱하여 어댑터 적용 후 IR과 재로딩 IR 차이를 검출한다.
  차이가 있으면 산출물은 남기고 종료 코드 3으로 실패한다.
- `--verify-pages` — 저장 전 문서 페이지 수와 저장 후 재로딩 페이지 수를 비교한다.
  불일치하면 산출물은 남기고 종료 코드 4로 실패한다.
- `--output-password <값>` / `--output-password-stdin` — 출력 HWP5에 비밀번호를 설정한다.
  암호 출력은 HWPX→HWP adapter를 적용한 뒤 저장한다.

### `extract-pages <입력> <출력.hwp|.hwpx> --from N --to M [--json]` (#3565)
지정한 쪽 범위만 남겨 저장한다. **대형 문서의 결함을 이분법으로 좁히기 위한 진단 도구**다
(387쪽 문서가 저장 후 한컴에서 열리지 않을 때 절반씩 잘라 재현 여부를 본다).
- **`--from`/`--to` 는 1 기준이다** (첫 쪽이 1). rhwp 의 다른 쪽 축(`-p`,
  `export-text` 의 `pages[].page`, `search` 의 `matches[].page`)은 0 기준이므로
  그대로 옮겨 쓰면 **오류 없이 한 쪽 밀린 문서**가 나온다. `search` 가 `page: 1` 을
  줬다면 여기서는 `--from 2 --to 2` 다.
- 쪽 단위로 자르되 **문단 단위로** 지운다. 여러 쪽에 걸친 문단은 한 쪽이라도 범위 안이면 남긴다.
- 결과 쪽수가 요청 범위와 정확히 같지 않을 수 있다(잘라 낸 뒤 레이아웃이 다시 흐른다).
  목적은 **재현 최소화**이지 정밀한 페이지 오려내기가 아니다.
- 범위 밖 구역과 참조하지 않는 BinData는 제거한다. 입력 형식을 유지하며, HWPX 입력에 `.hwp` 출력을 지정하면 경고 후 HWP5로 저장한다.
- `--json` — 결과 요약(원본/추출 후 쪽수·구역 수, 남긴·지운 문단 수, `outputFormat`)을 JSON 한 줄로 출력한다.

### `export-hwpx <입력.hwp|.hwpx> [출력.hwpx] [--verify] [--verify-pages] [--output-password-stdin]` (#1868, #1638)
HWP 문서를 HWPX(ZIP+XML)로 변환 저장. `convert`(배포용 해제)와 별개의 포맷 변환 명령.
- 입력 포맷 자동 감지(HWP5/HWP3/HWPX — HWPX 입력은 재직렬화).
- v0.9.1 등 구버전 rhwp로 변환한 HWPX의 완전 투명 채움이 불투명하게 보이면
  `rhwp export-hwpx old.hwpx recovered.hwpx --recover-legacy-alpha`를 실행한다.
  이 옵션은 옛 파일의 채움 값 `1`을 `255`로 복원한다. 한컴에서 작성한 HWPX의 정수 `1`은
  투명도 1/255이므로 일반 열기를 사용한다. 복원 후에는 모든 편집기에서 일반 열기로 재사용한다.
- 출력 생략 시 입력과 같은 폴더에 `<입력 stem>.hwpx`. 입력==출력 경로면 거부(원본 보호).
- `--verify` — 변환 후 산출물을 재파싱하여 원본 IR과 산출물 IR 차이를 검출한다.
  차이가 있으면 산출물은 남기고 종료 코드 3으로 실패한다.
  `imageAssets`는 저장본 그림의 manifest ID와 ZIP 자산을 별도로 검사한다.
  `embeddedReferences`, `externalReferences`, `placeholderReferences`는 참조의 종류별 건수이며
  `unresolvedReferences`는 해소되지 않은 참조 ID의 목록이다. 원본에서 이미 빠진 그림도
  진단하며, IR 동일성 및 종료 코드 계약은 유지한다.
- `--verify-pages` — 변환 전/후 렌더 페이지 수를 비교한다.
  불일치하면 산출물은 남기고 종료 코드 4로 실패한다.
- `--output-password <값>` / `--output-password-stdin` — 출력 HWPX의 ODF encryption-data와
  AES-256-CBC/PBKDF2 보호를 설정한다.
- `--json` (#3596): 변환·검증 봉투를 stdout 순수 JSON 으로.
  `{"schemaVersion":"1.0","source","output","format":"hwpx","bytes","verify","verifyPages","imageAssets"}`
  — `verify`/`verifyPages` 는 해당 옵션을 준 경우에만 객체(`{identical,diffCount}` /
  `{before,after,identical}`), 아니면 `null`. **종료 코드 계약은 무변경**: 차이가
  검출되면 봉투를 낸 뒤 exit 3/4 로 끝난다(`ir-diff --json` 과 같은 "판정은 데이터" 규약).
  `imageAssets`는 `--verify`를 준 경우에만 진단 객체가 되고 검사 실패 시 `error`를 제공한다.
  재파싱 실패는 판정 불가이므로 stdout 을 비우고 기존 코드로 끝난다.
  `convert` 는 이 옵션을 받지 않는다(구현 없는 침묵 수용 방지, exit 2).
- 더 넓은 시각 정합은 `tools/roundtrip_fidelity_harness.py` 또는 `render-diff`로 별도 대조한다.
  단, 한컴 기준 PDF가 있는 대형 문서는 `tools/fidelity_compare/fidelity_compare.py`의 direct pair
  `--source <HWP/HWPX> --reference-pdf <PDF> --label <ASCII>`를 사용한다. 먼저
  `--text-only --export-all-svg --layout-ledger`로 PDF text↔SVG text 및 render-tree 기하 후보(본문/각주,
  표/footer, frame, Square/Tight/Through 그림을 3행 이상 넓게 침범하거나 edge에 맞닿는 본문)를 전수 수집하고, 후보 페이지만
  pixel compare/visual sweep으로 확정한다. 이때 `text-owner-shift-candidates.tsv`의 인접 쪽
  reciprocal text difference와 `text-owner-sequence-candidates.tsv`의 NFC·공백 정규화 16자 이상
  순서 보존 text 이동은 각주·본문·caption이 한 쪽 이르게/늦게 놓인 physical owner 후보를 바로 묶어 준다.
  후자는 p52→p53 URL처럼 다른 본문과 문자 Counter가 상쇄되는 이동을 보완한다.
  `float-owner-shift-candidates.tsv`는 그 중 `rhwp_earlier_than_reference` 이동과 다음 페이지 상단
  Body `TopAndBottom`/`Square`/`Tight`/`Through` 그림을 묶어, 그림 앞 본문이 한 페이지 이르게
  확정된 p118→p119 유형을 우선 검토 후보로 낸다. 그림만으로는 후보가 되지 않는다.
  `table-fragment-candidates.tsv`는 같은 source `(pi, ci)` Body 표가 인접 render-tree 쪽에 연속한 경우와
  표/footer·frame 신호, 또는 쪽 하단 표와 24자 이상 text delta를 rows/cols·bbox·쪽 신호와 함께 묶는다.
  이는 visual review 우선순위 후보일 뿐 **PDF table row owner나 표 분할 정답을 판정하지 않는다.**
  `table-cell-text-boundary-candidates.tsv`는 visible TextLine이 소유 Cell 경계를 2px 이상 넘거나
  visible 문자로 끝나는 자연 TextRun 폭이 선을 넘는 p34형 위험을 기록한다. 후자는
  `natural_visible_width_risk`로 구분하며 저장 자간/justify 뒤 실제 glyph 침범을 뜻하지 않는다.
  overflowing edge가 그리지 않는 선행/후행 공백뿐이면 후보에서 제외한다.
  `svg-text-band-clip-candidates.tsv`는 명시적 SVG clip이 glyph 근사 band의 상·하단을 2px 이상 부분
  절단하는 글자 잘림을 기록한다. band는 baseline `-0.8em..+0.2em`이며 완전히 clip 밖인 stale
  continuation과 중첩 셀의 외부 소유
  오인은 제외하지만, 두 원장 모두 PDF raster로 확정해야 하는 candidate다.
  `page-count-ledger.tsv`는 PDF↔전체 SVG/render-tree page count drift를 별도로 드러낸다. 이 신호들은
  모두 candidate일 뿐 전역 page-break 보정의 근거는 아니다. 같은 문자만으로는 표 row geometry·same-page
  overlap을 판정할 수 없다.
  `render-diff`는 rhwp
  자기 roundtrip 비교이므로 한컴 PDF 기준 fidelity 후보를 대신하지 않는다.

### `export-hml <입력.hml> -o <출력.hml>`
HML 원본 문서를 의미 보존 HWPML 2.91 XML로 저장한다.
- `-o`, `--output <파일>`은 필수다.
- 입력과 출력이 같은 경로이면 원본 보호를 위해 거부한다.
- 이 명령은 HWP/HWPX 변환 명령이 아니며 입력은 `.hml`만 받는다.

### `ir-diff <파일A.hwpx> <파일B.hwp> [-s <구역>] [-p <문단>] [--summary] [--max-lines N] [--json]`
두 파일의 IR 비교(HWPX↔HWP 불일치 검출). 상세: [ir_diff_command.md](ir_diff_command.md)
- 비교: text, char_count/offsets/shapes, line_segs, controls, tab_extended, ParaShape, TabDef,
  표(page_break/outer_margin/treat_as_char/wrap/size/offset), 그림·도형(rel_to 등)
- `--json` (#3274, #4658): 판정 봉투 **한 줄** JSON 을 stdout 으로 —
  `{"schemaVersion":"1.0","a","b","identical","diffCount","categories":{카테고리:건수},"pageCountA","pageCountB"}`.
  `pageCountA`/`pageCountB` 는 `info --json` 과 같은 조판 쪽수다. IR 필드가 같아도
  쪽수가 다르면 `identical:false` 이고 `categories.pageCount` 가 1 이다 (IR 동일 ≠ 조판 동일).
  종료 코드 0=동일 / **3=차이 발견**(위 "종료 코드 (#2707)" 표의 "IR 차이 검출" 코드와 동일 의미) /
  1=읽기·파싱 실패(stdout 0바이트) / 2=사용법 오류 → 변환 파이프라인 게이트:
  `rhwp ir-diff 원본.hwp 변환본.hwpx --json || 격리처리`
- 종료 코드 정정(#3274): 기본(텍스트) 모드도 읽기·파싱 실패는 1, 인자 부족은 2 (#2707 정렬).
  **기본 모드의 정상 비교는 차이가 있어도 종전대로 0** — 기존 소비자 무변경.

### `build-from-ingest <ingest.json> [--media-dir <dir>] -o <out.hwpx>`
ingest JSON(시험문제 등) → HWPX 생성. (rhwp-exam-ingest 파이프라인)

- 이 명령은 PDF/HWP를 직접 분석하지 않는다. Vision/수동 분석/외부 도구가 만든
  `ingest.json` 중간 표현을 rhwp HWPX 문서로 조립한다.
- `-o`, `--output <out.hwpx>` 는 필수다.
- `--media-dir <dir>` 는 `ingest.json` 의 `media[].id` 와 이미지 `stem_blocks[].ref` 를
  해석할 기준 디렉터리다. 생략하면 JSON 파일이 있는 디렉터리를 사용한다.
  참조는 기준 디렉터리 안의 상대 파일 경로여야 한다. 절대 경로·`..`·외부로 향하는
  심볼릭 링크·누락된 파일은 `INGEST_IMAGE_PATH` 오류로 거부한다.
  PNG·JPEG·GIF·BMP·TIFF를 실제 디코딩해 검증하고 Picture/BinData로 저장한다.
  GIF·TIFF는 첫 프레임/페이지를 사용한다. SVG·WebP 등은 PNG로 변환해 공급한다.
- 최소 입력 필드: `version`, `page_size`, `default_font`, `questions[]`.
  각 문제는 `number`, `stem`, `passage_ref`, `stem_blocks`, `choices`, `media`, `auto_number` 를 사용할 수 있다.
  top-level optional 필드로 `passages`, `header_text`, `footer_text`, `form_label` 을 사용할 수 있다.
  `stem_blocks` 는 `text`, `image`, `boxed`, `paragraph` 블록을 지원한다.
  자세한 스키마 모델은 `src/parser/ingest/schema.rs`, 예시는
  `tools/rhwp-ingest/schema/sample_minimal.json` 과
  `tools/rhwp-ingest/schema/sample_structured.json` 을 기준으로 확인한다.
- 시험지 e2e 검증은 생성만으로 끝내지 않고, 산출 HWPX를 다시 CLI로 확인한다.

이미지 블록의 `placement`가 `media[].placement`보다 우선한다. `above`는 발문 앞,
`between`은 발문과 선택지 사이, `below`는 선택지 뒤에 놓는다. `inline` 이미지 블록은
같은 컨테이너의 앞 문단 끝에 붙고, 앞 문단이 없으면 자체 문단을 사용한다.
보기 뒤 이미지를 보기 내부에 붙이지 않는다. 공유 지문은 한 번만 출력하며, 그 안의
`between`·`below`는 그 지문의 마지막에 놓는다. 참조되지 않은 `media[]`는 문항의
해당 배치에 한 번 삽입하고, 블록에서 이미 참조한 이미지는 다시 자동 삽입하지 않는다.

문장 중간의 정확한 위치는 순서 있는 `paragraph.runs`로 지정한다.

```json
{"type":"paragraph","runs":[
  {"type":"text","text":"다음 그림 "},
  {"type":"image","ref":"img/q1.png"},
  {"type":"text","text":"을 보고 답하시오."}
]}
```

`media[].natural_w`·`natural_h`는 실제 픽셀 치수와 일치해야 한다.
`target_w_mm`는 양의 출력 폭이며 종횡비를 유지한다. 생략하면 본문 폭의 70%를 쓴다.
본문 폭이나 한 쪽의 본문 높이를 넘는 요청은 `INGEST_IMAGE_SIZE`로 거부한다. 같은 바이트의 이미지는
하나의 BinData를 재사용하며 배치마다 독립 Picture를 만든다.

| 한도 옵션 | 기본값 | 단위 |
| --- | --- | --- |
| `--max-image-bytes` | 33554432 | 이미지 하나의 인코딩 바이트 |
| `--max-total-image-bytes` | 268435456 | 읽는 고유 파일의 인코딩 바이트 합 |
| `--max-image-pixels` | 64000000 | 이미지 하나의 가로×세로 |
| `--max-total-image-pixels` | 256000000 | 읽는 고유 파일의 픽셀 합 |
| `--max-image-instances` | 16384 | 출력 Picture 개수 |

모든 옵션은 양의 정수다. 한도 초과는 `INGEST_IMAGE_LIMIT`, 손상 이미지는
`INGEST_IMAGE_DECODE`, 미지원 형식은 `INGEST_IMAGE_FORMAT`, 참조 오류는
`INGEST_IMAGE_REFERENCE`로 실패하며 placeholder로 대체하지 않는다. 코어의
이미지당 256 MiB 저장 상한은 옵션으로 넘을 수 없다. Rust 라이브러리는 파일을 읽지 않는
`IngestImage::from_bytes`와 `build_exam_paper_with_images`를 사용한다.
기존 `build_exam_paper`는 호환성을 위해 텍스트/placeholder projection을 유지한다.

```bash
rhwp build-from-ingest tools/rhwp-ingest/schema/sample_minimal.json \
  -o output/poc/ingest/sample_minimal.hwpx

rhwp build-from-ingest tools/rhwp-ingest/schema/sample_structured.json \
  -o output/poc/ingest/sample_structured.hwpx

rhwp export-text output/poc/ingest/sample_minimal.hwpx \
  -o output/poc/ingest/text

rhwp dump output/poc/ingest/sample_minimal.hwpx \
  > output/poc/ingest/sample_minimal.dump.txt

rhwp export-svg output/poc/ingest/sample_minimal.hwpx \
  -o output/poc/ingest/svg
```

- 텍스트 보존 검증은 `ingest.json` 의 문제/지문/선택지 텍스트와 `export-text` 결과를 비교한다.
- 구조 검증은 `dump` 로 ParaShape/CharShape/표·이미지 control 생성 여부를 확인한다.
- `export-svg` 는 산출 HWPX 가 렌더러에서 SVG 로 변환 가능한지 확인하는 smoke test 로
  사용할 수 있다. 이것만으로 원본 PDF 와 시각적으로 일치한다고 판정하지 않는다.
- 원본 PDF 와의 시각 검증이 필요하면 PDF 기준 비교를
  [visual_sweep_guide.md](verification/visual_sweep_guide.md)에 따라 별도로 수행한다.
- 수식/도형/손글씨처럼 PDF 텍스트 레이어가 의미 정보를 잃는 항목은 `build-from-ingest` 단독으로
  복원할 수 없다. 이 경우 ingest 단계에서 이미지/media 또는 전용 구조로 분류하고,
  결함 유형을 hotfix/follow-up 으로 나누어 기록한다.

### `scaffold <spec.json> [--format hwpx] -o <out.hwpx> [--json]`
구조화된 명세(JSON) → HWPX 생성. `build-from-ingest` 와 같은 **무(無)에서 생성** 축이며,
입력은 문서가 아니라 호출자가 쓴 계획서다(그래서 봉투에 신뢰 불가 표지가 붙지 않는다).

명세 모델의 정본은 `src/scaffold/schema.rs` 다. 미지 필드는 조용히 버리지 않고 즉시 거부한다.

| 필드 | 필수 | 설명 |
| --- | --- | --- |
| `version` | ✓ | `"1"` 고정 (`schema_registry::SCAFFOLD_SCHEMA_VERSION`) |
| `title` |  | 있으면 본문 최상단 가운데 정렬 제목 문단 |
| `font` |  | 기본 글꼴 이름 (기본값 `함초롬바탕`) |
| `page_size` |  | `{"width_mm":210,"height_mm":297}` (기본 A4) |
| `outline_numbering` |  | 개요 번호 모양 — 수준 1 부터 1~7개의 `{"text","num_format"}`. 생략하면 번호 정의 없이 종전과 같다 |
| `blocks` |  | `heading`(level 1~7) · `paragraph` · `table` 블록의 나열 |

`table` 블록:

| 필드 | 필수 | 설명 |
| --- | --- | --- |
| `rows` | ✓ | 행마다 셀 텍스트 목록. 길이가 다르면 최대 열 수에 맞춰 빈 칸으로 채운다 |
| `cell_align` |  | [#7232] 셀 문단의 가로 정렬 — `"justify"`(기본) · `"left"` · `"center"` · `"right"`, 또는 **열 수와 길이가 같은 목록** |

`cell_align` 의 낱말과 열 단위 축은 편집 경로 `edit insert-table --alignments` 와 같다.
생략하면 종전과 같은 양쪽 정렬이며, 좁은 열에 긴 영문 토큰(코드명·경로·SQL)이 오면 한/글이
폭을 채우려 글자 사이를 벌리므로 그런 표에는 `"left"` 를 지정한다.

```bash
rhwp scaffold spec.json -o out.hwpx --json
```

```json
{"version":"1","title":"점검표","blocks":[
  {"type":"heading","level":1,"text":"1. 개요"},
  {"type":"paragraph","text":"본문 문단"},
  {"type":"table","cell_align":["center","left","right"],
   "rows":[["No","항목","금액"],["1","INSERT…VALUES APPEND","1,000"]]}
]}
```

`outline_numbering` 항목:

| 필드 | 필수 | 설명 |
| --- | --- | --- |
| `text` | ✓ | 한/글 문단 번호 형식 문자열. `^1`~`^7` 이 그 수준의 번호가 된다(예: `"^1."`, `"(^5)"`). 자기 수준보다 깊은 `^N` 은 거부 |
| `num_format` |  | `digit`(기본) · `circled_digit` · `roman_capital` · `roman_small` · `latin_capital` · `latin_small` · `hangul_syllable` |

지정하면 문단 번호 정의 하나를 만들고 구역 개요 번호(`secPr@outlineShapeIDRef`)가 그것을 가리킨다.
지정하지 않은 뒤쪽 수준은 한/글 새 문서의 개요 기본값(`1.` `가.` `1)` `가)` `(1)` `(가)` `①`)으로 채운다.

```json
{"version":"1","title":"추진 계획","outline_numbering":[
  {"text":"^1.","num_format":"roman_capital"},
  {"text":"^2."},
  {"text":"^3.","num_format":"hangul_syllable"}],
 "blocks":[{"type":"heading","level":1,"text":"추진 배경"},
           {"type":"heading","level":2,"text":"현황"},
           {"type":"heading","level":3,"text":"세부 내용"}]}
```

위 명세의 제목은 `I. 추진 배경` · `1. 현황` · `가. 세부 내용` 으로 번호가 붙는다(로마 대문자 글자 모양은 조판기에 따라 `I` 또는 `Ⅰ`).

- `--json` 봉투: `schemaVersion`·`source`·`output`·`format`·`bytes`·`blockCount`·
  `paragraphCount`·`tableCount`.
- 지원 요소는 왕복 검증을 통과한 것만 노출한다 — 제목, 개요 수준 제목, 개요 번호 모양, 본문 문단, 단순 표.

### `hwpx-roundtrip <파일.hwpx | --batch 폴더> [-o <출력폴더>] [--lineseg-report]`
HWPX → IR → HWPX roundtrip 검증(**구조 보존 게이트**, #1315 baseline). 재조립 `.rt.hwpx` 와
`inventory.tsv` 산출(기본 `output/poc/task1315`). 하드 실패 존재 시 종료 코드 1.
`samples/hwpx/` 전수 회귀는 `cargo test --test hwpx_roundtrip_baseline`.
상세: [hwpx_roundtrip_baseline.md](hwpx_roundtrip_baseline.md)
- `--lineseg-report` — 문단별 lineseg diff를 `lineseg_diff.tsv` 로 산출(#1380).
- 주의: baseline 통과 = 뼈대 보존이며 시각 충실도 보장이 아니다(시각은 `render-diff`).

### `hwp5-roundtrip <파일.hwp | --batch 폴더> [-o <출력폴더>]`
HWP5 → IR → HWP5 roundtrip 무손실 검증(#1552). 재조립 `.rt.hwp` 와 `inventory.tsv` 산출
(기본 `output/poc/task1552`). 상세: [hwp5_roundtrip_baseline.md](hwp5_roundtrip_baseline.md)

### `render-diff <파일> [--via hwpx|hwp] [-p <페이지>] [--max-disp <px>]`
라운드트립 **시각 정합성 게이트** — 페이지별 `RenderNode` bbox 변위(px)를 정량화한다.
구조 보존만 보는 `hwpx-roundtrip` 과 달리, 라운드트립이 유발한 렌더 기하 변화(시각 회귀)를
검출한다(자기 roundtrip 통과 ≠ 한컴 충실도임에 유의 — 내부 회귀 방지용).
- `render-diff <파일>` — 자기 라운드트립(원본 IR vs 직렬화→재로드 IR). `--via hwpx`(기본)는
  hwp 레거시→hwpx 전환 시각 보존 검증, `--via hwp` 는 HWP 어댑터 경로.
- `render-diff <A> <B>` — 두 파일 직접 비교.
- `--batch <폴더> [-o 출력폴더]` — 폴더 전수 → `geom_inventory.tsv`(기본 `output/poc/render_diff`).
  컬럼: sample/status/pages_a/pages_b/max_disp/worst_page/struct_pages/over_pages/elapsed_ms/error/**struct_delta**.
- status: PASS / OVER(변위>임계) / STRUCT_MISMATCH(노드 삽입·삭제) / PAGE_MISMATCH(하드) / LOAD_FAIL.
- 종료 코드: `PASS`만 0, `OVER`/`STRUCT_MISMATCH`/`PAGE_MISMATCH`/`LOAD_FAIL`은 1.
- 매칭: 노드 타입 LCS 정렬(삽입/삭제 있어도 대응 노드 변위 측정). `--max-disp` 기본 1.0px.
- **구조 불일치 원인 국소화**: STRUCT_MISMATCH 시 노드 타입별 순증감을 출력한다(단일은 페이지별
  `Δ Line: 4→0 (-4)  RawSvg: 1→0 (-1)`, 배치는 콘솔/`struct_delta` 컬럼에 `Line:-4;RawSvg:-1`).
  음수=라운드트립 손실, 양수=추가. 손실 노드 타입으로 직렬화 누락 원인을 즉시 좁힌다.

### `layout-anomaly <파일 | --batch 폴더> [-p <페이지>] [--overflow-tolerance <px>] [--overlap-tolerance <px>] [--stored-line-tolerance <px>] [--types <Type,...>] [--strict] [--json]`
**렌더 한 장의 이상탐지** — `render-diff` 가 두 렌더 사이 **변위**를 재는 것과 달리, 렌더 한 장
만으로 "정상적인 문서로 보이는가"를 판정한다. 두 렌더가 똑같이 망가져 있으면 변위는 0이라
`render-diff` 는 못 잡는 케이스를 이 명령이 잡는다. 설계 배경:
[layout_anomaly_detection.md](../tech/layout_anomaly_detection.md).
- 판정 6종: `overflow`(요소 bbox가 본문 여백 초과) · `off-canvas`(페이지 상자 밖 또는 y<0) ·
  `overlap`(겹치면 안 되는 흐름 요소끼리 겹침) ·
  `text-overlap`(텍스트 런 bbox 교차 — 글자끼리, 표·이미지 겹침 아님) ·
  `stored-line-escape`(저장 줄을 재현한 줄의 글자가 **남의** 저장 줄 baseline 에 앉음 — 상자를
  넘거나 겹치지 않는 배치 이탈, #7061) ·
  `empty_page`(콘텐츠 없는 중간 쪽 — 항상 "가능성 신호").
- 본문에 수용된 글줄이 소유한 문단 배경의 선언된 후행 밴드는 독립 콘텐츠의 `overflow`와
  구분한다. 소유 글줄이 본문을 넘거나 채움이 선언 밴드를 초과하면 계속 검출한다.
  같은 위치의 독립 도형과 실제 용지 밖 채움(`off-canvas`)도 기존대로 검사한다.
- 기본 종료 코드는 0(판정=데이터, 도구 실패 아님). `--strict` 만 확정 신호
  (overflow·off-canvas·overlap·text-overlap·stored-line-escape)를 종료 코드 3으로 낸다 — `empty_page` 는 `--strict` 로도
  실패를 유발하지 않는다(의도된 빈 쪽과 기하만으로 구분 불가). `text-overlap` 을 확정에 넣는
  이유: 글자 bbox 교차는 의도된 wrap 이 아니고 빈 쪽처럼 애매하지도 않다.
- `--overflow-tolerance`(기본 1.0px) / `--overlap-tolerance`(기본 2.0px, 폭·높이 둘 다 초과해야
   잡음; text-overlap 도 같은 허용치) 로 민감도 조절. `-p` 는 사람 모드 출력만 좁힌다(스캔 자체는
   항상 전 페이지). `--stored-line-tolerance`(기본 0.5px)는 stored-line-escape 에서 렌더 줄과 저장
   줄을 같다고 볼 여유다.
- `--types Table,Image` 처럼 overflow·overlap 검사 대상을 노드 타입으로 좁힌다. `empty_page` 는
  페이지 단위 신호라 필터의 영향을 받지 않는다. 알 수 없는 타입은 사용법 오류(exit 2).
- `--batch <폴더>` 는 `render-diff --batch` 와 같다: `.hwp`/`.hwpx` 를 재귀 수집해 상대 경로
  정렬 순으로 보고하고, 파일별 로드·스캔 실패는 스트림에서 빼지 않고 `error` 레코드(DATA)로
  남긴다. `--json` 배치는 NDJSON. 한 건이라도 측정 실패면 exit 1 이 `--strict` 의 3보다 우선한다.
- `--json` 봉투는 `pageCount`, `pageFilter`, 세 tolerance(`overflowTolerancePx`·`overlapTolerancePx`·
  `storedLineTolerancePx`), `strict`, `overflowCount`, `offCanvasCount`,
  `mode`, `types`, `overlapCount`, `textOverlapCount`, `storedLineEscapeCount`, `emptyPageCount`,
  `hasSignal`, 페이지별 `pages[]`(각 `offCanvas`·`textOverlap`·`storedLineEscape`)를 낸다. `--batch` 의
  `error` 레코드도 같은 카운트 키를 0으로 채운다. 자동화는 사람용 출력이 아니라 이 필드와 종료 코드로만
  판정한다.

### `bench <파일...> | --batch <폴더> [-n <반복수>] [--stages] [--json] [--tsv <출력.tsv>]`

문서 처리 단계별 중앙값을 밀리초로 측정한다. 같은 컴퓨터에서 글꼴·빌드 설정·입력·반복 수를 고정해
변경 전후를 비교한다. 시간은 성능 회귀의 절대 합격선으로 사용하지 않는다.

```sh
cargo run --locked --release -p rhwp-cli --bin rhwp --features native-skia -- bench samples/para-001.hwp -n 5 --json
inputs=$(mktemp -d)
cp samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx \
   samples/hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free.hwp "$inputs/"
rhwp bench --batch "$inputs" --stages --tsv "$inputs/bench.tsv"
```

- `-n` 또는 `--iters`로 워밍업 1회를 제외한 측정 횟수를 정한다. 기본 3회이며 0은 1회로 처리한다.
  기본 네 단계는 먼저 문서를 한 번 연다. SVG와 HWPX 직렬화는 별도 워밍업을 하지 않는다.
  추가 여섯 단계는 측정과 같은 순서를 한 번 실행한 뒤부터 기록한다.
- `--batch`는 하위 폴더까지 `.hwp`·`.hwpx`를 대소문자 구분 없이 찾아 경로순으로 측정한다.
  `batch` 명령이 표준 입력에서 경로를 받는 방식과 구분한다.
- 기본 표와 `--tsv`는 파일 크기, 쪽 수, 네 단계와 합계를 표시한다. TSV는 HWPX 출력 크기도 기록한다.
  `parse`는 입력 바이트를 문서 모델로 바꾸는 시간이다. `layout`은 `max(0, median(load) − median(parse))`로 추정한다.
  `render`는 전쪽 SVG 렌더, `serialize`는 HWPX 직렬화다. `total`은 이 네 값의 합이다.
- `--stages`는 아래 여섯 단계를 별도 표로 출력한다. `--json`은 이 단계들을 자동으로 포함한다.
  기존 `total`과 TSV 열은 유지한다. 쪽별로 잰 값은 회차마다 전쪽을 합산한 뒤 회차 간 중앙값을 구한다.
  워밍업과 각 측정 회차에서 화면·인쇄·편집용 문서를 따로 열며 이 열기 비용은 추가 단계에서 제외한다.

| 측정값 | 측정 구간 |
|---|---|
| `layerTree` | 기존 SVG가 채운 캐시를 공유하지 않는 문서에서 각 쪽의 Screen 레이어 트리를 처음 생성한다. |
| `layerJson` | 방금 만든 트리를 그림·글꼴 포함 기본 옵션으로 JSON 직렬화한다. |
| `skiaRaster` | 같은 트리로 배율 1의 CPU RGBA 픽셀을 만든다. 쪽 사이에 렌더러를 재사용하고 PNG 인코딩은 제외한다. |
| `directPdf` | 전쪽 Print 트리, 사전 검사와 링크 처리를 포함해 Direct PDF를 한 번 생성한다. 호환 PDF로 재시도하지 않는다. |
| `hitTest` | 첫 지원 본문 위치의 캐럿을 미리 구한 뒤 높이 중앙에서 한 번 조회한다. 준비된 쪽 캐시를 사용한다. |
| `insertText` | 매회 같은 본문 위치에 ‘가’를 한 번 삽입한다. 변경 확인은 타이머 밖에서 수행하며 문서를 저장하지 않는다. |

#### `bench --json` 결과 읽기

표준 출력에는 여러 파일도 한 줄의 JSON 객체로 담는다. `schemaVersion`은 `"1.0"`, `metric`은 `"median"`,
`unit`은 `"ms"`다. `iterations`는 실제 반복 수, `warmups`는 제외한 워밍업 수, `nativeSkia`는 기능 활성 여부,
`note`는 비교 조건과 조판 추정식이다. 공통 출처 표지는 `untrustedContent: false`와 `untrustedFields: []`다.

`samples`의 각 원소는 입력 경로 `source`, 입력과 HWPX 직렬화 결과의 바이트 수 `inputBytes`·`hwpxBytes`,
쪽 수 `pageCount`와 다음 측정 결과를 담는다.

- `position`은 0부터 세는 `section`·`paragraph`와 `scalarOffset: 0`, `cellPath: []`인 본문 위치다.
  지원하는 위치가 없으면 `null`이다.
- `timings`는 위 네 값과 `total`, 추가 여섯 값이다. 미측정 값은 `null`이며 같은 이름으로 `unavailable`에서
  사유를 찾는다. `kind`는 `nativeSkiaDisabled`, `noBodyPosition`, `unsupportedHit`, `directPdfPreflight` 중 하나다.
  Direct PDF 사전 검사 거절에는 원본의 0 기준 쪽 번호 `sourcePage`와 사유 `reason`이 함께 실린다.
- `work`는 워밍업을 제외한 회차 순서의 배열이다. 각 원소는 측정한 추가 단계 이름별로 그 구간의
  작업 횟수를 담는다. 0은 관측한 횟수이며, 미측정 단계에는 키가 없다.
  각 구간에서 쪽 트리 복사(`pageTreeCopies`), 레이어 트리 생성(`layerTreeBuilds`), 본문 조판 문단(`typesetParagraphs`),
  셀 유닛 계산 문단(`cellUnitParagraphs`), 문서 스냅샷 생성(`documentSnapshots`)을 센다.
  타일 재생 횟수는 Native worker의 `tileReplays`에서 확인한다.

`--json --tsv`는 TSV를 별도 파일에 쓰며 표준 출력에 경로 안내를 섞지 않는다. 잘못된 인자는 종료 코드 2,
한 건이라도 실제 처리 오류가 발생하거나 TSV 쓰기가 실패하면 1이며 두 경우 모두 표준 출력은 비어 있다.
일부 파일만 성공하면 그 파일들의 TSV가 남을 수 있다. 미측정 사유만 있는 경우는 정상 종료한다.

---

## 4. 계획 실행·증명·감사

### `verify <파일> --expect-* [--json]`
문서를 고치지 않고 기대 조건을 단언하는 기계용 게이트다. 적어도 하나의 `--expect-*`가 필요하며,
조건 하나라도 틀리면 종료 코드 3이다.
- 쪽수: `--expect-pages N`, `--expect-min-pages N`, `--expect-max-pages N`
- 본문/표: `--expect-min-chars N`, `--expect-min-tables N`, `--expect-table-count N`,
  `--expect-contains 문자열`, `--expect-not-contains 문자열`
- 양식/필드: `--expect-format hwp5|hwpx|hwp3|hml`, `--expect-field 이름=값`
- `--json`은 조건별 `expectations[]`, `passCount`, `failCount`, `verdict`를 한 줄 봉투로 낸다.

### `run <계획.json> | --plan-json <JSON> [--dry-run] [--json]`
선언적 편집 계획을 전부 정적 검증한 뒤 인메모리에서 원자 실행한다. 모든 단언이 통과할 때만 한 번
저장하므로, 사용법·계획 오류가 있으면 디스크는 바뀌지 않는다.
- 기존 계획 step은 `fill_fields`, `replace_text`, `set_cell`, `set_checkbox`이며, 각 step에
  `if` 조건(`fieldExists`, `fieldEquals`, `textFound`)을 둘 수 있다. 조건이 거짓이면 해당
  step은 `skipped:true` 저널을 남기고 건너뛴다.
- `fill_template`, `repeat_and_fill_paragraph_block`, `repeat_and_fill_table_rows`는 `request`를
  받는 단독 step이다. 기존 action과 섞거나 여러 템플릿 step을 넣으면 `invalid[]`로 거부한다.
  dry-run도 동일 native 준비 경로를 실행한다. 요청·주소·WASM·MCP 계약은
  [템플릿 자동화 API](template_automation.md)를 따른다.
- `--dry-run` 또는 계획의 `dryRun:true`는 preview 저널만 내고 파일을 쓰지 않는다.
  `import_paragraph_block`도 단독 step이며 `source:{path,sha256}`와 native `request`를 받는다.
  원본 한 번 읽기로 SHA-256을 검사하고 같은 바이트를 파싱한다. 원본은 대상 입력/출력과
  별도인 64 MiB 이하 일반 파일이다. 지문 불일치는 exit 3, 읽기/파싱 실패는 exit 1이다.
  계획 문법은 `export-plan-schema --bare`로 먼저 검증한다.
- `preconditions.inputSha256`에 입력 파일의 64자리 SHA-256을 넣으면 compare-and-swap으로
  원본 변경을 막는다. 불일치는 사용법 오류가 아니라 판정 실패(exit 3)이며, JSON에는
  `preconditionFailed:{kind:"inputSha256",expected,actual}`와 갱신한 계획을 위한 `nextCall`이
  남는다. `preconditions`를 쓸 때는 이 키 하나만 허용한다.
- 성공 저널은 실제 읽은 `inputSha256`와 실제 쓴 `outputSha256`를 모두 기록한다. 앞 실행의
  `outputSha256`을 다음 실행 `preconditions.inputSha256`에 연결하면 편집 사슬을 재구성할 수 있다.

### 영수증·계보·감사 명령
`replay`와 이후 명령은 작업 캡슐(`*.capsule.json`)을 중심으로 재현성·서명·계보를 검증한다.
문서 입력의 본문은 신뢰할 수 없는 데이터이므로, 캡슐의 해시·서명·정책 판정과 별개로 취급한다.

| 명령 | 용도와 실패 계약 |
|---|---|
| `replay <계획.json> [--expect-output-sha256 <hex>] [--capsule <파일>] [--parent <캡슐>] [--sign-key <키>] [--json]` | 임시 산출로 재실행해 입력·계획·산출 SHA-256 영수증을 발급한다. 기대 산출 해시 불일치는 exit 3이며 원본 출력 경로는 건드리지 않는다. |
| `audit <캡슐 폴더> [--json]` | 폴더의 캡슐을 전수 재현해 `reproducedRate`를 계산한다. 하나라도 불일치하면 exit 3. |
| `lineage <머리캡슐> [--deep] [--keyring <키링>] [--anchor-log <로그>] [--json]` | parent SHA-256과 전·후 입력/산출 지문을 걸어 계보를 검증한다. `--deep`은 각 링크를 재실행한다. |
| `keygen --key-id <id> --out <키.json>` | Ed25519 서명키를 만든다. 비밀키 파일은 저장소·로그에 넣지 않는다. |
| `verify-signature <캡슐> --keyring <키링.json> [--sig <서명.json>] [--json]` | 캡슐 바이트와 sidecar 서명을 검증한다. 무효·미등록·폐기는 exit 3. |
| `harness init <폴더> [--key-id <id>]` / `harness wrap --plan <JSON\|@파일> --dir <작업장> [--sign-key <키>]` | 검증 작업장을 만들거나 실행·영수증·캡슐·체인·서명을 한 번에 수행한다. |
| `harness-status <작업장> [--keyring <키링>] [--deep] [--json]` | 작업장의 체인·서명·재현성을 읽기 전용으로 통합 판정한다. |

### 앵커·정책·교환·정산 명령
이 명령군은 작업 캡슐을 조직/수신자 검증 흐름으로 확장한다. 표준화된 JSON 봉투를 사용하며,
판정 불일치는 종료 코드 3이다.

| 명령 | 용도 |
|---|---|
| `anchor add <캡슐> --log <anchor.ndjson>` / `anchor checkpoint --log <로그> [-o <파일>]` / `anchor verify <캡슐> --log <로그> [--checkpoint <파일>] [--json]` | append-only 투명성 로그 등재·머클 체크포인트·등재/무결성 검증 |
| `gate <캡슐> --policy <policy.json> [--keyring <키링>] [--anchor-log <로그>] [--deep] [--json]` | admissionPolicy를 재계산 결과에 적용하고 위반 `violations[]`를 보고 |
| `bundle export <머리캡슐> -o <번들.lineage-bundle> [--anchor-log <로그> --checkpoint <파일>] [--domain <파일>]` / `bundle verify <번들> --trust-domain <domain.json> [--json]` | 계보 폐쇄집합을 오프라인 검증 가능한 번들로 교환 |
| `disclose redact <캡슐> -o <가림> --opening-out <개봉>` / `disclose verify <가림> --opening <부분개봉> [--json]` / `disclose restore <가림> --opening <전체개봉> -o <복원>` | 값은 개봉 파일로 분리하고 가림본에는 salt 커밋만 남기는 선택적 공개 |
| `settle propose --workorder <명세> --capsule <캡슐> --gate-envelope <게이트> -o <청구>` / `settle verify ...` / `settle record <청구> --ledger <원장>` | 작업 명세·캡슐·게이트의 세 해시로 청구를 고정하고 이중 청구를 원장에서 판정 |
| `audit-report <캡슐 폴더> -o <보고서> [--deep] [--keyring] [--anchor-log] [--policy] [--sign-key]` | 재현·계보·귀속·앵커·게이트를 합산한 감사 보고서 생성 |
| `recall-scope --contaminated <캡슐\|sha256> --among <폴더> [--ledger]` | 오염된 캡슐의 후손 폐쇄집합과 연관 청구 좌표 계산 |
| `conformance <캡슐 폴더> --level <L1..L5> [--deep] [--keyring] [--anchor-log] [--policy] [--ledger]` | L1~L5 누적 요건의 적합성 자가진단 |

---

## 5. HWPX→HWP 저장 계약 분석 (hwp5-* 진단 도구)

HWPX→HWP 직렬화(#178 어댑터) contract 분석·디버깅 전용. oracle(한컴 저장본)과 generated(rhwp 저장본)
record 를 축별로 비교한다.

| 명령 | 용도 |
|------|------|
| `hwp5-inventory <파일> [--format jsonl\|md] [--section N] [--out <path>]` | DocInfo/BodyText record inventory 생성 |
| `hwp5-inventory-diff <oracle> <generated> [--align index\|lcs] [--report …] [--focus …] [--window N] …` | inventory 비교 + contract 힌트/bundle |
| `hwp5-contract-analyze <source.hwpx> <oracle> <generated> --out-dir <폴더>` | record-control contract graph 보고서 |
| `hwp5-ctrl-data-trace <oracle> <generated> --out <path> [--section N] [--record-index N]` | CTRL_DATA ParameterSet 구조 추적 |
| `hwp5-contract-probe <oracle> <generated> --out-dir <폴더>` | MEMO_SHAPE/ID_MAPPINGS + 누락 CTRL_DATA 축 판정 probe |
| `hwp5-table-probe <oracle> <generated> --out-dir <폴더>` | TABLE/CTRL_HEADER(Table) field 축 판정 probe |
| `hwp5-cell-header-probe <oracle> <generated> --out-dir <폴더>` | 표 셀 LIST_HEADER/PARA_HEADER 계약 축 판정 probe |
| `hwp5-mel-personnel-probe <oracle> <generated> --out-dir <폴더>` | mel-001 인원현황 표 축 판정 probe |
| `hwp5-borderfill-diagonal-probe <oracle> <generated> --out-dir <폴더>` | BORDER_FILL 대각선 attr/payload 축 판정 probe |
| `hwp5-first-para-control-probe <oracle> <generated> --out-dir <폴더>` | 첫 문단 control/PARA_TEXT/PARA_CHAR_SHAPE 계약 probe |
| `hwp5-anchor-trace <파일> --needle <텍스트> [--section N] [--window N] [--out <path>]` | 특정 텍스트 주변 raw HWP5 record 추적 |
| `hwp5-char-shape-audit <hancom-oracle.hwp> <generated.hwp> --out <보고서.md> [--source-hwpx <원본.hwpx>]` | CHAR_SHAPE sentinel 차이와 실제 PARA_CHAR_SHAPE 사용 위치 감사 |

### `hwp5-char-shape-audit <hancom-oracle.hwp> <generated.hwp> --out <보고서.md> [--source-hwpx <원본.hwpx>]`

Hancom Office가 저장한 HWP와 rhwp가 생성한 HWP의 DocInfo CHAR_SHAPE를 비교한다.
문서를 수정하거나 변환하지 않는 **진단 전용** 명령이다.

- positional 입력은 암호화·배포용이 아닌 HWP5 두 개다. 첫 번째는 Hancom 비교 입력, 두 번째는
  rhwp 생성 입력이다.
- `--out <보고서.md>`는 필수다. 부모 폴더가 없으면 생성하며 Markdown 보고서를 쓴다.
- raw semantic key는 attr(46..50)와 shadow color(64..68)를 제외해 Hancom 값이 하나뿐인
  unique_different 후보와 ambiguous/unmatched를 분류한다. 이는 Hancom record나 순번을
  runtime serializer에 전달하는 기능이 아니다.
- logical normalized payload는 inactive underline/strike/shadow sentinel을 제거한 비교다.
  equivalent 결과만으로 serializer canonicalization을 적용하면 안 된다. 실제 PDF 변화는
  별도 Hancom 검증으로 판정한다.
- 생성 HWP의 PARA_CHAR_SHAPE 참조를 따라 style별 run 수, 문단 수, text sample을 함께 낸다.
  PARA_LINE_SEG bit 0의 누적 쪽수는 저장본에 표식이 없으면 0일 수 있으며, **Hancom PDF 쪽번호와
  동일하다고 가정하지 않는다.**
- `--source-hwpx <원본.hwpx>`를 주면 `Contents/header.xml`의 charPr ID별
  underline/strikeout/shadow child attribute signature를 raw 분류와 교차 집계한다. 동일 signature가
  서로 다른 raw 분류에 함께 나타나면 source-derived production 선택 기준으로 사용할 수 없다.
- 성공은 `0`, 파일/CFB/HWPX ZIP/XML 읽기 또는 보고서 쓰기 실패는 `1`, 인자 누락·알 수 없는 옵션은
  `2`다. 성공 시 stdout에는 `written: <보고서 경로>` 한 줄만 출력한다.

    # HWPX -> HWP5 fidelity 조사: Hancom 저장 HWP는 진단 비교 대상으로만 사용
    rhwp hwp5-char-shape-audit hancom-saved.hwp rhwp-saved.hwp \
      --source-hwpx source.hwpx \
      --out output/char-shape-audit.md

---

## 6. 내부 개발·회귀 도구 (test-*, gen-*, 진단 프로브)

일반 사용자 대상 아님. 회귀 검증·픽스처 생성용.

| 명령 | 용도 |
|------|------|
| `test-caption <파일>` | 고정 fixture 캡션 라운드트립 검증 |
| `test-field <파일>` | 필드 라운드트립 검증 |
| `test-shape <입력> <출력>` | 도형 라운드트립 검증 |
| `gen-table` | 표 테스트 HWP 생성 |
| `gen-pua` | PUA 문자 테스트 HWP 생성 |
| `ir-sweep <폴더> [옵션]` | HWP/HWPX 코퍼스의 IR 특성을 전수 집계하는 회귀 조사 도구 |
| `dump-anchors <파일> [옵션]` | 조판 앵커 위치를 덤프하는 레이아웃 디버그 도구 |
| `dump-carets <파일> [옵션]` | 편집 캐럿 후보 좌표를 덤프하는 UI/레이아웃 디버그 도구 |
| `measure-width <텍스트> [옵션]` | 폰트·문자열 폭 측정 프로브 |
| `core-pages <파일> [옵션]` | 문서 코어와 렌더 경로의 페이지 수를 비교하는 프로브 |

`test-caption`은 임의 문서의 캡션을 탐색하는 명령이 아니라 고정 회귀 fixture 전용이다. 구역 0의
`(para, control)` 좌표 `(0,2)`, `(0,3)`, `(1,0)`, `(1,1)`이 모두 그림이어야 하며, 네 그림에 지정한
방향·세로 정렬·폭·간격을 적용하고 다시 확인한 뒤에만 SVG를 저장하고 종료 코드 0을 반환한다. 대상이
하나라도 없거나 그림이 아니거나 적용값이 다르면 원인을 stderr에 기록하고 종료 코드 1을 반환하며,
출력 폴더·SVG와 성공 메시지 `완료`를 남기지 않는다.

---

## 7. 디버깅 워크플로우 (참고)

레이아웃/간격 버그 디버깅 권장 순서(상세 CLAUDE.md):

1. `export-svg --debug-overlay` → 문단/표 식별(`s{섹션}:pi={인덱스} y={좌표}`)
2. `dump-pages -p N` → 해당 페이지 배치 목록·높이
3. `dump -s N -p M` → ParaShape/LINE_SEG/표 속성 상세
4. (HWPX↔HWP 불일치) `ir-diff a.hwpx b.hwp`
5. (저장 계약) `hwp5-inventory-diff oracle.hwp generated.hwp`
6. (정밀 좌표) `export-render-tree -p N` → bbox JSON 직접 비교

---

## 단위 환산
- 1인치 = 7200 HWPUNIT = 25.4mm = 96px(DPI 96)
- 1mm ≈ 283.46 HWPUNIT, 1px = 75 HWPUNIT

## 비고
- 본 문서는 `crates/rhwp-cli/src/main.rs` 명령 디스패치 기준. CLI 추가/변경 시 `--help` 문자열과 본 문서를 함께 갱신한다.
- 2026-07-04 현행화: 당시 dispatch 39개 명령을 전수 등재했다. 게이트·공용 명령은 정식 절,
  조사 프로브·개발 보조는 묶음 등재했다.
- 2026-08-03 현행화: 병합 PR에서 미뤄 뒀던 신규 명령 8종을 실물(`src/main.rs` 디스패치)
  기준으로 보강 — `table-to-csv`/`csv-to-table`(§1), `batch fill`(§1), `edit insert-image`(§2),
  `export-provenance-map`·`inspect hidden-text`/`injection`/`unicode`(§2). `edit redact`/
  `edit sanitize`/`extract-data`는 이미 정확히 등재돼 있어 정정 없음. 보안 축 위협 모델은
  중복 서술하지 않고 `mydocs/tech/agent_security/`로 링크했다. **이번 작업 환경에서는
  로컬 릴리스 빌드가 MSVC `dbghelp.lib` 손상(link.exe LNK1123)으로 실패**해
  `rhwp --help`/`capabilities` 를 직접 뽑지 못했다 — `src/main.rs` 소스(usage 문자열·JSON
  봉투 구성 코드)를 1차 근거로 삼았다. 실제 `--help`/`capabilities` 출력 대조와 예시 명령
  실행 검증은 빌드 가능한 환경(CI 등)에서 재확인이 필요하다.
- 2026-08-05 현행화: `hwp5-char-shape-audit`를 HWP5 저장 계약 진단 명령으로 추가했다.
  선택 `--source-hwpx`는 원본 `charPr` 장식 속성의 출처 교차 집계만 수행하며 문서를 변경하지 않는다.
- 2026-08-08 현행화: `src/main.rs` 디스패치·`--help` 대비 뒤처진 드리프트 2건 정정 —
  `digest` 에 `--sections`/`--pages a..b`(#3633 후속) 등재, `explain`(#3828) 절 신설.
  봉투 필드는 `capabilities --mcp` 의 `hwp_digest`/`hwp_explain` recordFields 실물과 대조했다.
- 2026-08-16 현행화: `src/main.rs` 공개 디스패치와 사용법·capabilities 계약을 다시 대조했다.
  누락된 GPU PNG, LLM 청크, 스키마/온톨로지/에이전트 매니페스트, scan/threat-scan,
  `dump-extents`, watermark 검사, 계획 실행·CAS SHA-256 저널, 영수증·감사·계보·정책 명령군,
  내부 진단 프로브를 보완했다. `layout-anomaly --json` 봉투 필드와 exit 3 판정 의미도 함께 정정했다.

## 명시적 폰트 환경

`export-svg`, `export-render-tree`, `export-pdf`는 `--font-environment <JSON 파일>`로
호출자가 지정한 대체 폰트를 조판과 출력에 함께 적용한다. 기본 동작과 저장 원본은 유지하며,
설정 형식·WASM API·Visual Sweep 연계는 [명시적 조판 폰트 환경](font_environment.md)을 따른다.
