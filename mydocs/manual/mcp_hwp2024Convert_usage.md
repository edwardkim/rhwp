---
kind: guide
status: active
canonical: mydocs/manual/mcp_hwp2024Convert_usage.md
last_verified: 2026-11-25
---

# HWP 2024 변환 MCP client 사용법

이 문서는 macOS, Linux, Windows 작업 PC의 HWP/HWPX 파일을 원격 Windows Hancom HTTP MCP
service로 보내고 변환 결과를 다시 같은 client PC에 저장하는 방법을 설명한다. 변환 service는
Windows에서 HOffice110과 HOffice130 profile을 선택해 실행하지만 client OS에는 종속되지 않는다.

한컴오피스 2024 저장본은 `engine: 2024`, 2022 이하 저장본은 `engine: 2020`을 사용한다. PR review 기준
PDF 산출에서는 저장 제품을 세분화해 `-2018.pdf`, `-2022.pdf`처럼 이름 붙이지 않는다.
`rhwp info --json <파일>`의 `lastSavedWith.product`가 `hancom-office-2024`이면 결과 파일명을
`<원본-stem>-2024.pdf`로 끝내고, `hancom-office-2010`·`hancom-office-2018`·
`hancom-office-2020`·`hancom-office-2022`이면 `engine: 2020`으로 변환해 `<원본-stem>-2020.pdf`로
끝낸다. `lastSavedWith.product`가 `null`이면 저장 환경을 확인하며 확장자만으로 engine을 선택하지 않는다.

`2020`은 실제 Windows 한컴오피스 2020(HOffice110, Hwp.exe 11.x) profile의 공개 식별자다.
2022(HOffice120) 대체 경로나 폐기된 Linux 한컴 2020 beta service를 호출하지 않는다. 별도
“HWP 2020 MCP” server나 client artifact는 제공하지 않으며, 이 client의 `engine: 2020`만 사용한다.

PR review 기준 PDF를 만들 때는 기본 engine 값에 의존하지 않고 항상 `--engine`과
`--output-filename`을 명시한다.

## 기준 PDF 인쇄 계약

조판·렌더링 검증의 공식 기준 PDF는 **Windows 데스크톱 한컴 2020 또는 2024의
`Hancom PDF` Print 인쇄본**을 사용한다. MCP는 `2020`/`2024` engine을 명시하고
`start → status → download`로 산출한다. 인쇄 오류가 검출되어 같은 엔진의 PDF 저장본으로
대체된 경우에는 [대체 저장본 확인](#인쇄-오류-시-pdf-대체-저장본-확인)을 거쳐 공식 기준으로 사용한다.
기존 `Producer`가 Cairo이면 같은 원본의 저장 제품을 확인한 뒤 위 엔진 선택 규칙으로
다시 인쇄한다. 기존 `Creator: Hwp 2022` 인쇄본은 같은 입력을 `--engine 2024`로 다시
인쇄한다. 원본의 저장 제품 판정과 기존 PDF의 실제 출력 제품 판정은 별개다.
`--target pdf`는 결과 형식 지정이므로 이것만으로 Print 실행을 입증하지는 않는다.
서비스 실행 증거에서 실제 한컴 제품/빌드와 Print 경로를 확인해 기록한다. 확인할 수 없으면
출력 방법은 미검증이며, 성공 job·PDF Creator·파일명만으로 Print 출력으로 간주하지 않는다.
현재 MCP의 `status.result`에 있는 `engine`, `hancom_version`, `pdf_print_method`,
`pdf_output_mode`를 확인한다. 예를 들어 2020 출력의 `pdf_print_method: 0`과
`pdf_output_mode: hancom2020_pdf_driver_one_up`은 한 쪽씩 PDF 인쇄 경로의 실행 증거다.
대체 저장 모드는 아래 예외 조건을 확인한다. 그 밖의 모드이거나 필드가 누락되면 해당 engine의
실제 출력 경로를 별도로 확인한다.

- 수동 출력도 해당 한컴에서 **파일 → 인쇄(Print) → PDF 출력**을 사용한다.
  MCP의 인쇄 오류 복구 예외 외에 PDF로 저장/내보내기(Save As PDF), 다른 오피스의 변환 결과를
  기준으로 대신하지 않는다.
- 기본은 원본 용지·방향을 유지한 전체 문서, 100% 배율·한 쪽씩(1-up) 인쇄다.
  모아 찍기·맞춰 찍기·용지 재지정이 검증 대상이면 설정과 비교 범위를 별도로 기록한다.
- 입력 SHA-256·저장 제품 판정, 실제 한컴 제품/빌드·OS·글꼴, Print 출력 방법과 인쇄 설정,
  PDF SHA-256·전체 쪽수, MCP engine·job 식별자를 증적에 연결한다. 인증 정보는 기록하지 않는다.
- 기존 PDF는 같은 원본, 한컴 2020·2024 중 실제 출력 제품, `Hancom PDF` 인쇄 경로를
  확인한 경우 재사용한다. MCP 대체 저장본도 아래 예외 근거를 확인하면 재사용한다.
  PDF 형식 버전은 이 출력 제품 판정과 별개다.
- 일반 기여자는 MCP 권한 없이 한컴 2020 또는 2024에서 직접 Print 출력해 제출할 수 있다.
  직접 출력본은 실제 출력 제품으로 이름 붙인다. 여러 제품의 동작을 다루면 비교 자료별
  버전과 용도를 구분한다.

편집 동작을 검증할 때도 동일하게 편집한 저장본을 해당 한컴에서 열어 Print PDF를 만든다.
기준 PDF가 없다는 이유로 조판 변경의 Visual Sweep을 비해당으로 처리하지 않는다.

| `rhwp info --json`의 `lastSavedWith.product` | 요청 engine | 기준 PDF 파일명 |
| --- | --- | --- |
| `hancom-office-2024` | `2024` | `<원본-stem>-2024.pdf` |
| `null` 또는 `lastSavedWith: null` | 저장 환경 확인 후 선택 | 확인된 engine에 맞춰 지정 |
| `hancom-office-2010` | `2020` | `<원본-stem>-2020.pdf` |
| `hancom-office-2018` | `2020` | `<원본-stem>-2020.pdf` |
| `hancom-office-2020` | `2020` | `<원본-stem>-2020.pdf` |
| `hancom-office-2022` | `2020` | `<원본-stem>-2020.pdf` |
| 그 밖의 product이며 2022 이하 저장본으로 확인됨 | `2020` | `<원본-stem>-2020.pdf` |

표는 새 기준을 원본 저장 제품으로 선택하거나 Cairo 출력을 교체할 때 적용한다.
기존 `Creator: Hwp 2022` 인쇄본 교체에는 `2024`를 사용한다. PR review 증적의 파일명은
실제 요청한 엔진에 따라 `-2020.pdf` 또는 `-2024.pdf`로 지정한다.

### Print 영수증을 남기고 다시 확인하기

저장소 루트에서 `tools/refresh_oracle_pdfs.py`의 기존 갱신 명령에
`--receipt-dir mydocs/pr/assets/<issue>/print-receipts`를 추가하면 실제로 인쇄한 job마다
JSON 하나가 생성된다. 전송한 원본 사본의 SHA-256, 성공 상태의 엔진·제품 빌드·인쇄 방법,
job ID와 내려받은 PDF의 SHA-256을 보존한다. 인쇄 조건이나 다운로드 해시가 맞지 않으면
PDF를 교체하기 전에 실패한다. 기존 PDF를 건너뛴 경우에는 영수증을 생성하지 않는다.
PDF 게시와 영수증 게시 사이에 중단된 경우 새 영수증 유무를 확인하고, 필요하면 해당
`--source`만 `--refresh-existing`으로 다시 인쇄한다.

한컴 2024 일반 인쇄는 `hancom2024_pdf_driver_one_up`과 `input_preprocess: "none"`을
기록한다. 갱신기는 제공 client가 시작 요청에 전달한 옵션(시간 제한)을 남기고, 성공 상태와
다운로드의 서버 기록에서 job ID, 제품 빌드, method 0, 모드, 전처리 표식, 쪽수를 대조한다.
감사기는 원본 전처리 옵션이 사용됐거나 서버 표식·다운로드 근거가 빠진 영수증을 후보로 둔다.
이전 2024 `frame_print_to_pdf_ex_one_up` 영수증은 기록된 `preprocess: null`로 판독한다.
두 모드는 별도의 인쇄 경로다. [서버 응답과 동일 원본 대조](https://github.com/edwardkim/rhwp/issues/9370#issuecomment-7106131512)

한컴 2020은 같은 `hancom2020_pdf_driver_one_up` 모드에 두 응답 형식이 있다.
이전 영수증은 실제 응답에 명시된 `preprocess: null`을 사용한다. 현행 응답은
`input_preprocess: "none"`을 사용하고 `preprocess`를 포함하지 않는다. 이 형식은
상태와 다운로드의 동일 job·제품 빌드·쪽수·인쇄 조건, 요청 옵션, 실제 PDF의
바이트 수와 해시를 함께 대조한다. [두 회귀 입력의 Print 기록](../pr/assets/issue5590-5595-print/receipts.json)

기여자는 PR에 실제 영수증의 저장소 상대 경로를 연결한다. 리뷰어는 그 경로를 셸 변수
`receipt_path`에 지정하고 다음 명령을 실행한 뒤
`pairs`에서 같은 원본·PDF 경로의 `status`, `sampleHash`, `pdfHash`, `print`를 대조한다.
해시 불일치는 보고서에 기록된다. OS·공급 글꼴·용지 조건은 별도 실행 근거를 함께 남긴다.

```sh
python3 tools/oracle_public/audit_print_pairs.py --repo-root . \
  --receipts "$receipt_path" \
  --output output/print-audit.json
```

실제 기록 형식은 [34쌍의 보존 영수증](../pr/assets/hyunmyungjanelee_20261112/mcp-print-reference/receipts.json)에서 확인할 수 있다.

### 출력 모드와 글꼴 이름 문법 보정 확인

`pdf_output_mode`는 실제로 실행한 출력 방법이다. `one_up`은 모아 찍기를 해제한 한 쪽씩
인쇄를 뜻하며, 문서의 시각적 정확성을 보증하는 값은 아니다.

| `pdf_output_mode` | 실행 경로 | `pdf_print_method` |
| --- | --- | --- |
| `hancom2020_pdf_driver_one_up` | 한컴 2020의 Hancom PDF 인쇄, 한 쪽씩 | `0` |
| `hancom2024_pdf_driver_one_up` | 한컴 2024의 Hancom PDF 인쇄, 한 쪽씩 | `0` |
| `hancom2020_pdf_save_as` | 인쇄 오류 후 같은 입력을 한컴 2020의 PDF로 저장하기로 다시 생성 | `null` |
| `hancom2024_pdf_save_as` | 인쇄 오류 후 같은 입력을 한컴 2024의 PDF로 저장하기로 다시 생성 | `null` |

일부 한컴 PDF에는 `/BaseFont /HCI Poppy`처럼 PDF 글꼴 이름 안의 공백이 이스케이프되지
않은 문법 오류가 있다. MCP는 보정 가능한 경우 이를 `/BaseFont /HCI#20Poppy`로 고치고,
파일 위치 정보를 갱신한 뒤 구조·전체 쪽 참조 검사를 다시 수행한다. 글꼴 프로그램이나 페이지
내용 스트림을 바꾸지 않으며, 검사에 통과한 인쇄본은 `*_pdf_driver_one_up` 모드를 유지한다.
이 경우에도 `comment`가 포함되므로 **설명 유무만으로 PDF 대체 저장 여부를 판단하지 않는다.**

다음은 글꼴 이름 문법을 보정한 2024 인쇄본의 상태 응답에서 확인할 필드다.

```json
{
  "status": "succeeded",
  "result": {
    "engine": "2024",
    "hancom_version": "13.0.0.4225",
    "pdf_page_count": 54,
    "pdf_print_method": 0,
    "pdf_output_mode": "hancom2024_pdf_driver_one_up",
    "comment": "한컴 PDF 출력의 글꼴 이름 공백 문법 오류를 보정했습니다. PDF 구조 및 전체 쪽 검사를 통과했습니다."
  }
}
```

이 응답은 client `0.10.0`의 `status.result`, `download.server`에서 확인할 수 있다.
기존 client archive와 아래 `npx` 명령을 그대로 사용한다. 원본·결과 SHA-256과 전체 쪽수,
동일 job의 출력 모드·제품 빌드·설명 원문을 보존하고, 실제 출력은 별도로 판독한다.

### 인쇄 오류 시 PDF 대체 저장본 확인

MCP는 PDF 인쇄 후 구조·참조 오류를 검사한다. 위 글꼴 이름 문법 보정 후에도 검사를
통과하지 못하거나 내용·이미지 참조 오류 등이 있으면 같은 입력·같은 엔진에서 한컴의
PDF로 저장하기로 한 번 다시 생성하고, 저장본의 구조와 쪽수를 검사한다. 저장본도 검사에
실패하거나 확인된 원래 쪽수보다 줄어들면 성공 결과로 반환하지 않는다.
성공한 대체 저장 결과에는 `*_pdf_save_as` 모드와 `comment`가 포함된다.

다음은 2024 복구 응답의 확인 필드 예시다. 2020 복구는 `engine: "2020"`과
`pdf_output_mode: "hancom2020_pdf_save_as"`를 반환한다.

```json
{
  "status": "succeeded",
  "result": {
    "engine": "2024",
    "hancom_version": "13.0.0.4225",
    "pdf_page_count": 313,
    "pdf_print_method": null,
    "pdf_output_mode": "hancom2024_pdf_save_as",
    "comment": "한컴 PDF 인쇄 결과에서 오류가 검출되어 한컴의 PDF로 저장하기로 다시 생성했습니다. 저장본은 PDF 구조 및 전체 313쪽 검사를 통과했습니다."
  }
}
```

`succeeded`를 확인한 뒤 기존 `download` 명령으로 수신한다. 상태 조회만으로 client PC에
파일이 저장되지는 않는다. `status`·`download` 응답의 job ID와 엔진을 맞추고, 원본 SHA-256,
실제 다운로드 PDF의 바이트 수·SHA-256·전체 쪽수, 출력 제품·빌드와 `comment` 원문을 보존한다.
응답에 서버 URL·인증 정보가 포함되지 않았는지 확인해 검토 증적에 연결한다.

이 기록과 실제 PDF 검사를 [거버넌스의 수용 조건](verification/visual_verification_governance.md#한컴-print-오류-시-mcp-대체-저장본-수용)에
맞춰 확인하면 **「한컴 Print 버그 예외 — MCP PDF 대체 저장본」**으로 표기하고 Visual Sweep을
계속한다. `pdf_print_method: null`을 이유로 재인쇄를 반복하지 않는다. 대체 저장 중에도
`stage: converting_document`와 미제공 페이지 진행률, 결과 확정 전 `output_bytes: 0`이 표시될 수 있다.

위 Print 영수증 생성·감사 도구는 현재 Print 경로만 수용한다. 대체 저장본은 이 도구의 Print
성공 기록으로 작성하지 않고, 같은 job의 상태·다운로드 JSON과 입력·PDF 해시를 별도 증적으로
연결해 위 예외로 검토한다. 성공 응답과 구조 검사만으로 시각 일치를 판정하지 않으며,
전쪽 래스터화·Native/fresh WASM TSV와 알려진 오류 영역의 직접 판독을 수행한다.

## 개요

- MCP server 이름: `hwp2024Convert`
- 새 변환 시작: [대기열을 조회](#새-변환을-시작하기-전-대기열-확인)하고 `idle`일 때만 제출한다.
- 실행 방식: `hwp2024-mcp-convert` CLI의 비동기 `start → status → download` 흐름.
  모든 문서 변환과 PR review 기준 PDF는 이 흐름을 사용한다.
- stdio MCP bridge: `hwp2024-mcp-bridge`. 비동기 변환 도구를 사용한다.
- 지원 입력: `.hwp`, `.hwpx`
- 지원 출력: `pdf`, `hwp`, `hwpx`
- 지원 방향: `.hwp → pdf|hwp|hwpx`, `.hwpx → pdf|hwp`
- 지원 engine: `2020`(실제 HOffice110), `2024`(HOffice130), 기본값 `2024`
- PR review 기준 PDF 이름: 위 인쇄 계약에 따라 선택한 엔진의 연도를 붙여
  `-2020.pdf` 또는 `-2024.pdf`로 저장한다.
- 선택적 암호 문서: MCP tool의 `password` 또는 CLI의 비공개 `--password-file`
- 비동기 tool: `start_local_document_conversion`, `get_local_conversion_status`,
  `save_local_conversion_result`
- 지원 client 환경: Node.js 22 이상의 macOS, Linux, Windows PowerShell. Windows `cmd.exe`를 쓸 때는
  PowerShell 변수 대신 실제 `npx.cmd`, archive, `.env.local` 경로를 직접 넣고 같은 인자를 사용한다.
- client npm runtime dependency: 없음

이 client는 변환 엔진이 아니다. 모든 변환은 지정된 원격 HWP 2024 MCP server에서 수행되며 client는
서버 연결 없이 단독으로 변환할 수 없다. client가 local input을 Base64 blob으로 업로드하고 결과
resource blob의 byte 수와 SHA-256을 검증한 뒤 local output directory에 저장한다. client와 server가
같은 파일 경로나 공유 폴더를 사용할 필요는 없다.

server URL/IP, bearer token과 `.env.local` 내용은 Git, issue, PR, 공개 문서와 로그에 기록하지 않는다.
이 서비스는 rhwp maintainer, collaborator 또는 MCP 관리자가 별도로 인증한 사용자만 사용할 수 있다.
[Discussion #858의 Slack 가입 안내](https://github.com/edwardkim/rhwp/discussions/858)를 참고해
Slack에 가입한 뒤 메인터너 또는 collaborator에게 접근 정보를 비공개로 요청한다.

## 최신 client artifact

새 변환에는 아래 client archive를 사용한다.

```text
tools/hwp-convert-mcp-2024-client-0.10.0.tgz
```

| 항목 | 값 |
| --- | --- |
| package version | `0.10.0` |
| archive bytes | 8,655 |
| archive SHA-256 | `79b3734bee610ba1d1bac85cdb9f9b2fdb2781246bd1f92bfe7618f7c42c9a57` |
| 외부 npm runtime dependency | 없음 |
| 포함 명령 | `hwp2024-mcp-bridge`, `hwp2024-mcp-convert` |

archive에 한컴 실행 파일이나 변환 DLL은 포함하지 않는다. 한컴 runtime은 MCP server에 설치되어 있어야
하며 client archive는 HTTP MCP 호출과 blob 처리만 담당한다.

## 환경 파일과 client 준비

client archive는 rhwp 저장소의 `tools/` 아래에 두고, endpoint와 token은 Git 밖의 local client
directory의 `$HOME/hwp-convert-2024/.env.local`에만 둔다. macOS와 Linux를 포함한 POSIX host는
같은 기본 경로를 사용하며, 저장소 안에 `.env.local`을 만들지 않는다.

| client OS | rhwp archive | 비공개 환경 파일 |
| --- | --- | --- |
| macOS | `$HOME/rhwp/tools/hwp-convert-mcp-2024-client-0.10.0.tgz` | `$HOME/hwp-convert-2024/.env.local` |
| Linux | `$HOME/rhwp/tools/hwp-convert-mcp-2024-client-0.10.0.tgz` | `$HOME/hwp-convert-2024/.env.local` |
| Windows | `C:\Users\<사용자>\rhwp\tools\hwp-convert-mcp-2024-client-0.10.0.tgz` | `C:\Users\<사용자>\hwp-convert-2024\.env.local` |

```env
HWP2024_MCP_SERVER_URL=http://<관리자가_제공한_MCP_endpoint>
HWP2024_MCP_AUTH_TOKEN=<관리자가_제공한_32_byte_이상_token>
```

POSIX host에서 새 환경 파일을 만들 때는 먼저 권한을 제한한다.

```bash
export HWP2024_MCP_ENV_DIR="$HOME/hwp-convert-2024"
mkdir -p "$HWP2024_MCP_ENV_DIR"
umask 077
${EDITOR:-vi} "$HWP2024_MCP_ENV_DIR/.env.local"
chmod 600 "$HWP2024_MCP_ENV_DIR/.env.local"
```

Windows에서는 `.env.local`을 현재 사용자만 읽을 수 있는 `hwp-convert-2024` directory에 두고,
사용자 범위의 Git 무시 규칙으로도 노출되지 않도록 한다. endpoint는 `/mcp`까지 포함한다. HTTP bearer
token은 전송 구간 암호화를 제공하지 않으므로 신뢰할 수 있는 내부망에서만 사용하고, 신뢰할 수 없는 망에서는
HTTPS reverse proxy 뒤에 둔다.

암호 문서를 CLI로 변환할 때는 문서 암호를 command line 인자에 직접 넣지 않는다. Git 밖의 현재 사용자만
읽을 수 있는 단일 행 파일을 만들고 `start`에 `--password-file <경로>`를 지정한다.
MCP tool에서는 요청의 선택적 `password` 필드로만 전달한다. client는 암호를 결과 JSON, job 상태,
파일명 또는 로그에 기록하지 않는다.

## 새 변환을 시작하기 전 대기열 확인

새 변환을 시작하기 직전에 rhwp 저장소 루트에서 아래 명령으로 같은 MCP 서버의 대기열을 확인한다.
`EnvFile`에는 기존 비공개 환경 파일 경로를 지정한다.

```text
npx -y --package="file:tools/hwp-convert-mcp-2024-client-0.10.0.tgz" -- hwp2024-mcp-convert queue-status --env-file "$EnvFile"
```

응답 JSON의 `status`가 `idle`일 때만 새 변환을 한 건 제출한다. `busy`이거나 조회에 실패하면
제출을 보류한다. 다음 변환을 시작하기 직전에 다시 조회한다.

## 터미널 CLI

macOS·Linux에서는 `npx`의 절대 경로를 확인한다.

```bash
command -v npx
# macOS Homebrew 예: /opt/homebrew/bin/npx
# Ubuntu 예: /usr/bin/npx

export HWP2024_MCP_PACKAGE="$HOME/rhwp/tools/hwp-convert-mcp-2024-client-0.10.0.tgz"
export HWP2024_MCP_ENV_FILE="$HOME/hwp-convert-2024/.env.local"
```

Windows PowerShell에서는 다음 변수로 경로를 한 번만 정의한다.

```powershell
$Npx = 'C:\Program Files\nodejs\npx.cmd'
$Package = 'C:\Users\<사용자>\rhwp\tools\hwp-convert-mcp-2024-client-0.10.0.tgz'
$EnvFile = 'C:\Users\<사용자>\hwp-convert-2024\.env.local'
& $Npx --version
```

실제 문서 변환은 비동기 `start → status → download`만 사용한다. `--input`과 `--output-dir`은 모두
client PC의 local 경로다.

도움말 (macOS/Linux):

```bash
npx -y --package="file:$HWP2024_MCP_PACKAGE" -- hwp2024-mcp-convert --help
```

도움말 (Windows PowerShell):

```powershell
& $Npx -y `
  "--package=file:$Package" `
  -- hwp2024-mcp-convert --help
```

### 비동기 변환

모든 문서는 `start → status → download` 순서로 처리한다.

macOS/Linux:

```bash
# 1. local input upload와 remote job 시작
npx -y --package="file:$HWP2024_MCP_PACKAGE" -- hwp2024-mcp-convert start \
  --env-file "$HWP2024_MCP_ENV_FILE" \
  --input "$HOME/rhwp/samples/large-manual.hwpx" \
  --target pdf \
  --engine 2024 \
  --output-filename large-manual-2024.pdf \
  --timeout-seconds 1800

# 2. terminal=true가 될 때까지 상태 확인
npx -y --package="file:$HWP2024_MCP_PACKAGE" -- hwp2024-mcp-convert status \
  --env-file "$HWP2024_MCP_ENV_FILE" \
  --job-id <start가_반환한_UUID>

# 3. succeeded 뒤 result blob 검증과 local 저장
npx -y --package="file:$HWP2024_MCP_PACKAGE" -- hwp2024-mcp-convert download \
  --env-file "$HWP2024_MCP_ENV_FILE" \
  --job-id <start가_반환한_UUID> \
  --output-dir "$HOME/rhwp/pdf"
```

Windows PowerShell:

```powershell
# 1. local input upload와 remote job 시작
& $Npx -y `
  "--package=file:$Package" `
  -- hwp2024-mcp-convert start `
  --env-file $EnvFile `
  --input 'C:\Users\<사용자>\rhwp\samples\large-manual.hwpx' `
  --target pdf `
  --engine 2024 `
  --output-filename 'large-manual-2024.pdf' `
  --timeout-seconds 1800

# 2. terminal=true가 될 때까지 상태 확인
& $Npx -y `
  "--package=file:$Package" `
  -- hwp2024-mcp-convert status `
  --env-file $EnvFile `
  --job-id <start가_반환한_UUID>

# 3. succeeded 뒤 result blob 검증과 local 저장
& $Npx -y `
  "--package=file:$Package" `
  -- hwp2024-mcp-convert download `
  --env-file $EnvFile `
  --job-id <start가_반환한_UUID> `
  --output-dir 'C:\Users\<사용자>\rhwp\pdf'
```

status의 terminal 상태는 `succeeded`, `failed`, `expired`다. `succeeded`일 때만 download한다.
`failed` 또는 `expired`이면 result blob과 local output은 없으므로 download하지 않는다.
비동기 start에는 local `output_dir`을 전달하지 않으며 download 단계에서 지정한다.

### status 응답과 실제 인쇄 진행률

여러 요청을 접수할 수 있지만 실제 한컴 변환은 service 전체에서 **한 번에 한 건씩** 실행한다.
다음 요청은 `queued`로 대기하며 `queue_position`은 1부터 시작한다. 기본 대기 한도는 8건이고,
대기열이 가득 차면 새 시작 요청을 오류로 반환한다. 병렬 변환이나 대기 큐 제거는 적용하지 않았다.
변환 중에도 상태 조회와 완료 결과 다운로드는 가능하다.

CLI의 `status`는 서버 상태 필드를 최상위에 펼치고 `terminal`만 추가한다. HTTP MCP tool
`get_conversion_status`와 MCP tool `get_local_conversion_status`는 상태 JSON을
`content`의 text로 반환하며 `terminal`은 추가하지 않는다. MCP envelope의 `isError: false`는
상태 조회가 성공했다는 뜻이다. 조회된 job 자체는 `failed`일 수 있으므로 내부 `status`도 확인한다.

아래는 CLI 응답 형식 설명용 예시이며 실제 문서나 job을 가리키지 않는다.

```json
{
  "job_id": "00000000-0000-4000-8000-000000000001",
  "status": "running",
  "phase": "converting",
  "stage": "converting_document",
  "progress_percent": 8.21,
  "progress_kind": "hancom_progress_bar",
  "progress_current_page": 12,
  "progress_total_pages": 135,
  "progress_observed_at": "2026-10-20T00:00:15.000Z",
  "target": "pdf",
  "engine": "2020",
  "created_at": "2026-10-20T00:00:00.000Z",
  "started_at": "2026-10-20T00:00:00.000Z",
  "completed_at": null,
  "expired_at": null,
  "elapsed_seconds": 20,
  "queue_position": null,
  "output_bytes": 0,
  "delivery": {
    "status": "not_requested",
    "attempts": 0,
    "output_path": null,
    "saved_at": null,
    "error": null
  },
  "result": null,
  "error": null,
  "terminal": false
}
```

| 필드 | 해석 |
| --- | --- |
| `status`, `phase` | `queued`/`running`/`succeeded`/`failed`/`expired`와 현재 작업 단계. 성공 판정은 `status: succeeded`로 한다. |
| `stage` | 마지막 worker 세부 단계. 완료 뒤에도 `waiting_for_output`이 남을 수 있으므로 이 필드만으로 종료를 판단하지 않는다. |
| `progress_percent`, `progress_kind` | 아래 구분에 따라 실제 관측값, 단계 추정치 또는 알 수 없음이다. |
| `progress_current_page`, `progress_total_pages` | 한컴 인쇄창에서 관측한 현재 쪽과 전체 쪽. 관측하지 못하면 `null`이며, 성공 완료 시에는 검증된 PDF 전체 쪽수다. |
| `progress_observed_at` | 실제 관측 시각(UTC). 상태 조회 시각과 다르며, 관측이 없으면 `null`이다. 성공 완료 시에는 결과 검증·보관 완료 시각이다. |
| `elapsed_seconds` | 시작 시각부터의 경과 시간. 시작 전 대기 상태에서는 생성 시각을 기준으로 한다. |
| `queue_position` | 대기 순서. 실행 중이거나 terminal이면 `null`이다. |
| `output_bytes` | 서버가 확인한 출력 바이트 수. 인쇄 중 `0`인 것만으로 중단이라고 판단하지 않는다. |
| `result`, `error` | 검증된 성공 결과 metadata 또는 실패 이유. 성공 결과의 `pdf_page_count`는 PDF 물리 쪽수다. |
| `delivery` | 서버 측 저장 상태이며 client PC의 다운로드 완료 확인을 대신하지 않는다. |

진행률 종류는 다음과 같이 구분한다.

- `stage_estimate`: 초기화·문서 열기 등 단계에 대응하는 추정치다. PDF 쪽별 변환율이 아니다.
- `hancom_progress_bar`: 한컴 진행 막대에서 실제로 읽은 퍼센트다. `current_page / total_pages`로
  다시 계산하지 않는다. 2020 WPF 인쇄창에서는 값 변경 이벤트로 현재 쪽과 전체 쪽을 수집하며,
  초기화 중 나타나는 `1/100`은 실제 전체 쪽수로 공개하지 않는다.
- `unavailable`: 실제 퍼센트를 읽지 못하면 `progress_percent: null`이다. 인쇄·출력 대기 구간에
  고정 50%·90%를 넣지 않는다. 이전 쪽수·관측 시각이 남아 있어도 새 관측으로 간주하지 않는다.
- `completed`: 결과 검증·보관 성공 뒤 100%다. PDF는 검증된 전체 쪽수도 반환한다.

값 변경 이벤트가 더 없으면 마지막 관측값과 시각을 유지할 수 있다. 예시의 경과 시간은 20초지만
관측 시각은 시작 후 15초다. 같은 값을 5초마다 조회해도 관측 시각을 현재 시각으로 바꾸지 않는다.
새 인쇄 이벤트가 없는 것과 상태 조회 중단을 구분한다. 2024의 WPF 쪽수 수집은 아직 적용하지
않았으므로 2020과 동일한 쪽수 관측을 보장하지 않는다.

**인쇄 막대 100%, PDF 완성, client 다운로드 완료는 별개다.** 인쇄가 100%여도 PDF 쓰기나 검증이
진행 중이면 `running`일 수 있다. 마지막 인쇄 이벤트가 없어도 결과 검증을 통과하면 `succeeded`로
완료된다. 그때만 `download`를 호출하고 client 응답의 `status: success`, local 경로, 바이트와
SHA-256을 확인한다. HTTP 결과 조회는 서버 파일을 읽어 전송하므로 client 저장 뒤에도 서버
`delivery.status`는 `not_requested`일 수 있다. CLI download 응답의 `server`는 내려받은 결과
metadata이며 status 응답 전체를 감싼 객체가 아니다.

### 비성공 terminal 상태 대응

`failed`는 입력 문서의 손상만을 뜻하지 않는다. `status`의 `phase`와 `error`를 함께 확인하고,
같은 `job_id`를 성공으로 가정하거나 결과 저장에 사용하지 않는다.

- `phase: failed`와 `input preflight rejected ...` 오류는 한컴 worker를 시작하기 전에 입력 계약 또는
  무인 호환성 문제를 발견한 경우다. 아래 사전 차단 절의 종류별 대응을 따른다.
- `phase: service_restarted`는 service가 queued/running/succeeded job의 결과 blob을 안전하게
  보관·복구하기 전에 재시작된 경우다. 같은 `job_id`를 반복 조회하거나 download하지 말고, 원본 local
  input blob으로 새 `start` 요청을 제출한다.
- 여러 service endpoint를 병렬로 쓰는 client wrapper는 `start`에 성공한 endpoint를 해당 job의
  `status`와 `download`까지 고정해야 한다. 서로 다른 endpoint에 상태 조회나 결과 저장을 보내면
  그 서버에는 job journal과 result blob이 없어 `job_id was not found or has expired`가 반환될 수 있다.

### 문서 열기 보안 경고: 수동 PDF 생성

한컴이 문서를 여는 중 다음 경고를 표시하면 MCP는 무인 변환을 중단하고 오류로 반환한다.
비동기 job은 `failed`가 되며 결과 파일은 없으므로 download하지 않는다. 실패한 job은 활성
변환 슬롯과 대기열을 반환하고, 상태 조회용 실패 기록은 보존 기간 동안 남는다.

| 한컴 경고 | MCP 오류 코드 |
| --- | --- |
| 문서가 손상되었거나 변조되었을 가능성이 있으며 문서 보안 설정을 낮춰야 한다는 경고 | `HANCOM_DOCUMENT_OPEN_REJECTED` |
| 파일 접근에 따른 손상·유출 위험을 알리며 접근 허용 여부를 묻는 경고 | `HANCOM_FILE_ACCESS_APPROVAL_REQUIRED` |

이 경우에는 timeout을 늘려 재시도하지 말고, 보안 검토가 가능한 대화형 한컴 환경에서
**수동으로 PDF를 생성한다**. MCP는 확인·접근 허용 버튼을 자동으로 누르거나 문서 보안 설정을
낮추지 않는다.

1. 원본의 출처와 저장 제품을 확인하고 적합한 한컴 버전에서 직접 연다. 접근 권한 요청은 사용자가
   파일과 작업을 검토한 뒤 판단한다. 손상·변조 경고 때문에 안전하게 열 수 없다면 보안 설정을
   낮추지 말고 원본 제공자에게 정상 사본을 요청한다.
2. 정상적으로 열린 문서의 내용·쪽수·조판을 확인한 뒤 **인쇄(Print)의 PDF 출력**으로 생성한다.
   PDF 저장/내보내기로 대신하지 않고, 위 기준 PDF 인쇄 계약의 배율·용지·전체 쪽수도 확인한다.
   기준 PDF 이름은 위의 저장 제품별 `-2020.pdf` / `-2024.pdf` 규칙을 따른다.
3. 생성된 PDF를 직접 열어 누락·빈 페이지·출력 손상을 확인한다. 원본과 생성 PDF를 함께 보존하고,
   검증 기록에는 MCP 실패 코드, 수동 생성 사실과 실제 사용한 한컴 버전을 남긴다.

## MCP tool 사용

새 변환 도구를 호출하기 직전에 [대기열 상태](#새-변환을-시작하기-전-대기열-확인)가 `idle`인지 확인한다.

### 비동기 시작

macOS/Linux 경로 예시:

```json
{
  "input_path": "/home/<사용자>/rhwp/samples/large-manual.hwpx",
  "target": "pdf",
  "engine": "2024",
  "output_filename": "large-manual-2024.pdf",
  "timeout_seconds": 1800
}
```

Windows 경로 예시:

```json
{
  "input_path": "C:\\Users\\<사용자>\\rhwp\\samples\\large-manual.hwpx",
  "target": "pdf",
  "engine": "2024",
  "output_filename": "large-manual-2024.pdf",
  "timeout_seconds": 1800
}
```

상태 확인:

```json
{
  "job_id": "<start가_반환한_UUID>"
}
```

결과 저장 (macOS/Linux 경로 예시):

```json
{
  "job_id": "<start가_반환한_UUID>",
  "output_dir": "/home/<사용자>/rhwp/pdf",
  "output_filename": "large-manual-2024.pdf"
}
```

결과 저장 (Windows 경로 예시):

```json
{
  "job_id": "<start가_반환한_UUID>",
  "output_dir": "C:\\Users\\<사용자>\\rhwp\\pdf",
  "output_filename": "large-manual-2024.pdf"
}
```

`input_path`와 `output_dir`은 모두 client PC의 경로다. POSIX host는 `/home/<사용자>/...` 또는
`/Users/<사용자>/...`, Windows는 `C:\Users\<사용자>\...`를 쓰며 server 내부 경로를 입력하지 않는다.
`output_filename`은 경로가 없는 파일명이어야 하며 target 확장자와 일치해야 한다.

암호 문서는 비동기 시작 요청에만 `password`를 추가한다. 상태 확인과 결과 저장 요청에는
암호를 다시 넣지 않는다.

```json
{
  "input_path": "/home/<사용자>/rhwp/samples/protected.hwp",
  "target": "pdf",
  "engine": "2020",
  "password": "<비공개_문서_암호>",
  "output_filename": "protected-hwp2020.pdf",
  "timeout_seconds": 900
}
```

## 동시 호출과 timeout

HTTP MCP server는 여러 client session을 받을 수 있지만 한컴 runtime 안정성을 위해 실제 변환은
server process 전체에서 하나씩 직렬 실행한다. 비동기 요청은 기본 8개까지 대기열에 들어간다.

`timeout_seconds` 허용 범위는 10~1800초이고 기본값은 600초다. 일반 문서는 600~900초, 큰 문서·이미지가
많은 문서·거대 표·중첩 표는 1800초를 권장한다.

## 참조 OLE 사전 차단(HWP/HWPX)

실제 문서가 참조한 내장 OLE 객체의 저장 데이터가 불완전하면 다음 오류로 종료한다.

| 오류 코드 | 의미 |
| --- | --- |
| `HANCOM_TRUNCATED_EMBEDDED_OLE` | 참조 CFB의 선언된 구조를 담기에 객체 데이터가 잘렸다. |
| `HANCOM_EMPTY_EMBEDDED_OLE` | 참조 OLE 저장소에 클래스 식별자·자식 객체 데이터·캐시가 모두 없다. |

이는 PDF 복구 성공이 아니다. 정상 원본을 다시 받거나 별도 사본을 명시적으로 복구해야 한다.
변환기는 OLE를 자동 삭제하거나 실행하지 않으며 보안 수준도 낮추지 않는다. 미참조 잔여 데이터나
클래스 식별자가 있는 빈 저장소는 위의 빈 OLE 오류만으로 거절하지 않는다. 실패 job에서는
`output_bytes: 0`, `result: null`이며 다운로드하지 않는다.

## HWP5 입력 사전 차단

service는 한컴 runtime을 시작하기 전에 HWP5 입력을 검사한다. 암호 HWP5는 비밀번호 전처리가 만든
평문 CFB에도 같은 검사를 다시 적용한다. 사전 차단되면 CLI status는 `terminal: true`, `status: failed`,
`phase: failed`, `output_bytes: 0`으로 끝나고 result blob이나 local output을 만들지 않는다. 따라서
`succeeded`가 아니면 `download`를 호출해서는 안 된다.

### 손상 HWP

HWP5 구조 사전 검증에서 손상으로 판정되면 다음과 같은 오류를 반환한다.

```text
input preflight rejected the document: corrupt HWP document: <손상 원인>
```

이 경우 한컴 worker와 PDF/HWPX 변환은 시작되지 않는다. `timeout_seconds`를 늘리거나 다른 engine으로
재시도하지 말고, `status` 오류를 기록한 뒤 원본 파일을 다시 받거나 복구한다.

### 문서 열기 스크립트

HWP5의 `Scripts/DefaultJScript`에 `function OnDocument_Open(...)`가 있으면 한컴의 스크립트 실행 승인
모달이 무인 service를 멈출 수 있다. service는 문서 코드를 실행하거나 승인하지 않고, 한컴 DLL과 문서
open 전에 다음 오류로 차단한다.

```text
input preflight rejected the document: script-enabled HWP with an OnDocument_Open handler cannot be converted unattended
```

암호 HWP5는 비밀번호 전처리 뒤 같은 handler가 발견되면 오류 접두어가
`input preflight rejected the prepared password document:`가 될 수 있다. `Scripts` storage 자체나
`OnDocument_New`만 있는 문서는 이 정책으로 차단하지 않는다. 이 오류는 파일 구조 손상을 뜻하지 않는다.
`timeout_seconds`나 engine을 바꿔 재시도하거나 script 실행을 승인하지 말고, 원본 제공자에게 스크립트 없는
사본을 요청하거나 보안 검토가 가능한 별도 대화형 환경에서 문서 코드를 확인한다.

## HWPX 양식 컨트롤 사전 차단

HWPX의 `Contents/*.xml`에 `checkBtn`, `radioBtn`, `comboBox`, `edit` 양식 컨트롤이 있으면 현재
배포된 무인 HOffice120/HOffice130 runtime에서 `OpenDocument` access violation이 재현된다. 이 HWPX는
ZIP·XML 형식이 유효하더라도 손상 문서로 분류하지 않는다. service는 한컴 DLL/WPF를 시작하기 전에
다음 오류로 job을 끝낸다.

```text
input preflight rejected the document: HWPX form controls are incompatible with the installed Hancom unattended runtime
```

암호 HWPX는 password preparation 뒤 평문 temporary package를 다시 검사한다. 이 차단은 HWP 형식의
양식 컨트롤이나 일반 HWPX에 적용되지 않는다.

이 경우 CLI status는 `terminal: true`, `status: failed`, `phase: failed`, `output_bytes: 0`이며
result blob과 local output을 만들지 않는다. `download`를 호출하지 말고, `timeout_seconds` 증가나
다른 engine으로 같은 HWPX를 재시도하지 않는다. 한컴 runtime 업데이트 뒤 두 engine에서 실제
open·PDF smoke가 통과하기 전까지는 원본 제공자에게 양식 없는 사본을 요청하거나, 보안 검토가 가능한
대화형 한컴 환경에서 처리한다.

## 성공 확인

변환 결과에서 다음을 확인한다.

- `status: success`
- `engine`: `start`와 `status` 응답에서 요청한 engine과 일치해야 한다. PR review 기준 PDF는
  [기준 PDF 인쇄 계약](#기준-pdf-인쇄-계약)에 따라 `2020` 또는 `2024`를 명시한다. 결과 파일명에는
  요청한 엔진의 연도를 붙인다.
- `server.engine`: 현재 배포는 요청 엔진 `2020` 또는 `2024`를 반환한다. 이전 서버에서 concrete
  backend 식별자를 반환할 수 있으므로 요청 엔진은 `start`·`status`와 `engine_profile`로도 확인한다.
- `server.engine_profile`, `server.hancom_version`: 서버가 제공하면 선택한 runtime의 추가 증적으로
  기록한다. 이 필드는 현재 배포 응답에 없을 수 있으므로 부재만으로 변환을 실패로 판단하지 않는다.
- `server.backend`: 일반 직접 실행은 `hwp-managed-direct-dll-host`, 2020 대체 저장은
  `hwp-automation-local-server`다.
- PDF 대체 저장 결과는 `server.pdf_output_mode`와 `server.comment`를 함께 확인하고
  [인쇄 오류 복구 예외](#인쇄-오류-시-pdf-대체-저장본-확인)에 따라 기준 PDF로 사용한다.
- `server.worker_bits: 32`
- client가 보고한 `size`, `sha256`과 local file이 일치
- PDF는 `%PDF-` header와 `%%EOF`, HWPX는 ZIP signature, HWP는 CFB signature가 정상

macOS/Linux:

```bash
ls -lh "$HOME/rhwp/pdf/example-2024.pdf"
if command -v sha256sum >/dev/null; then
  sha256sum "$HOME/rhwp/pdf/example-2024.pdf"
else
  shasum -a 256 "$HOME/rhwp/pdf/example-2024.pdf"
fi
file "$HOME/rhwp/pdf/example-2024.pdf"
```

Windows PowerShell:

```powershell
Get-Item -LiteralPath 'C:\Users\<사용자>\rhwp\pdf\example-2024.pdf'
Get-FileHash -Algorithm SHA256 -LiteralPath 'C:\Users\<사용자>\rhwp\pdf\example-2024.pdf'
```

## artifact 검증 기준선

2026-08-24 생성 artifact는 현재 source 계약을 사용하는 local mock HTTP MCP에서 다음을 확인했다.

- package `0.9.0`, archive 8,558바이트, SHA-256 `830b1f7ff3696a9b499d0043e48e3dccfba7817797a698003bd909226f13cf72`
- tarball에서 `hwp2024-mcp-convert --help` 실행 성공
- stdio initialize와 tool discovery 성공, tool 4개
- archive 내 `node_modules` 0개, runtime dependency 0개, 외부 runtime import 0개
- tool schema에 `engine: 2020|2024`와 선택적 `password` 존재
- 실제 archive CLI의 비동기 `start`가 engine `2020`, 엔진별 기본 파일명, 비공개 암호 파일을 remote argument로 전달
- 결과 JSON에는 `status`, `job_id`, `engine`만 있고 암호 값은 없음

2026-08-24 실제 배포 MCP server에는 최신 artifact로 engine `2024`의 작은 HWPX를 비동기
`start → status → download`로 변환했다. `success`, client/server SHA-256 일치와 PDF 서명을 확인했고,
비동기 `start`와 `status`의 `engine`은 요청값 `2024`와 일치했다. 또한 Hancom Office
2020 저장본 `kps-ai.hwp`는 `--engine 2020`을 명시한 비동기 흐름에서 `queued → succeeded → success`,
`start`·`status`의 `engine: "2020"`, PDF 서명 및 SHA-256 일치를 확인했다. `server.engine`은
`hancom-2024-direct-host` backend 식별자를 반환했고 `server.engine_profile`과 `server.hancom_version`은
반환하지 않았다.

2026-08-22의 이전 `0.8.0` artifact는 당시 실제 배포 MCP server에 연결해 다음을 확인했다.

- tarball에서 `hwp2024-mcp-convert --help` 실행 성공
- stdio initialize와 tool discovery 성공, tool 4개
- archive 내 `node_modules` 0개, runtime dependency import 0개
- 비동기 HWP→PDF: `queued → succeeded → success`, output 106,341 bytes
- client/server output byte 수와 SHA-256 일치
- server engine `hancom-2024-direct-host`, backend `hwp-managed-direct-dll-host`, worker 32-bit

실제 server 주소와 token은 검증 기록에 포함하지 않았다.

2026-08-26 배포 server에서 손상 HWP regression fixture 두 개를 비동기 `start → status`로 검증했다.
HWP→PDF와 HWP→HWPX job 모두 즉시 terminal `failed`가 되었고, 각각
`input preflight rejected the document: corrupt HWP document: DocumentProperties section count does not match BodyText streams`
오류를 반환했다. 두 요청 모두 한컴 direct worker를 시작하지 않았고 result blob을 만들지 않았다.

2026-08-29 배포 server에서 `OnDocument_Open` handler를 포함한 HWP5 fixture를 비동기
`start → status`로 검증했다. `engine: 2020`, `target: pdf` 요청은 1초 뒤 terminal `failed`,
`output_bytes: 0`으로 끝났고, 위의 script-enabled preflight 오류를 반환했다. 한컴 open과 스크립트
승인 모달은 시작되지 않았으며 result blob도 만들지 않았다.

## 문제 해결

- `HWP2024_MCP_AUTH_TOKEN or --auth-token is required`
  - `.env.local`에 `HWP2024_MCP_AUTH_TOKEN`이 있고 `envFile` 또는 `--env-file` 경로가 맞는지 확인한다.
- `HTTP MCP request failed with status 401`
  - token이 service config의 현재 token과 일치하는지 관리자에게 확인한다. token 자체를 로그에 출력하지 않는다.
- `HTTP MCP request failed with status 4xx/5xx`
  - endpoint가 `/mcp`까지 포함하는지, service health와 방화벽을 관리자가 확인한다.
- `input_path does not exist`
  - server 경로가 아니라 MCP client가 실행되는 PC의 local path를 사용한다.
- `unsupported target 'hwpx' for .hwpx input`
  - `.hwpx` 입력은 `pdf` 또는 `hwp`로 변환한다.
- `input preflight rejected the document: corrupt HWP document: ...`
   - HWP5 구조 사전 검증이 입력을 손상 문서로 판정한 것이다. 변환은 시작되지 않았고 output도 없다.
     timeout 또는 engine을 바꿔 재시도하지 말고, 원본을 다시 받거나 복구한다. `succeeded`가 아니므로
     download하지 않는다.
- `input preflight rejected the document: script-enabled HWP with an OnDocument_Open handler cannot be converted unattended`
  - HWP5 문서 열기 스크립트가 무인 실행에 안전하지 않아 한컴을 시작하기 전에 차단된 것이다. 스크립트를
    실행하거나 승인하지 말고, 스크립트 없는 사본을 받거나 별도 대화형 보안 검토 환경에서 문서 코드를 확인한다.
    암호 HWP5는 `prepared password document` 접두어가 붙을 수 있다. `succeeded`가 아니므로 download하지
    않는다.
- 기존 파일 오류
  - client는 output을 덮어쓰지 않는다. 다른 `output_filename`을 사용하거나 기존 파일을 별도 보관한 뒤 재시도한다.
- 큰 문서 timeout
  - `timeout_seconds: 1800`과 비동기 start/status/download 흐름을 사용한다.
