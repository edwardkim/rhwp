# oracle_public — 페이지 수 스모크 (M01-4)

렌더 없는 1차 게이트. `rhwp dump-pages` 쪽수와 커밋된 한컴 PDF 쪽수를 비교한다.

- `scripts/visual_sweep.py` 를 수정하지 않는다.
- M01-1 `oracle_resolver` 병합을 기다리지 않는다. 로컬 글롭 또는 자체 매니페스트.
- 판정은 데이터다. 기본 종료 코드는 불일치가 있어도 0. `--strict` 만 실패한다.

## 1커맨드 스모크

저장소 루트에서:

```text
python tools/oracle_public/page_smoke.py
```

짝 규칙 (각 PDF 루트, 재귀):

- `pdf/{stem}.pdf`
- `pdf/{stem}-*.pdf`

기본 PDF 루트: `pdf/` 하나. 문서 루트: `samples/`.

## CI (tiny fixture, 269 PDF 불필요)

```text
python -m unittest tools.oracle_public.test_page_smoke
python -m unittest tools/oracle_public/test_page_smoke.py
```

시험은 임시 디렉터리에 최소 PDF·가짜 dump-pages 만 쓴다. 커밋된 한컴 PDF 전수는 돌리지 않는다.

## Full sweep (로컬, 무거움)

sparse checkout 에 PDF 트리가 있어야 한다.

```text
git sparse-checkout add pdf
cargo build --release --bin rhwp
python tools/oracle_public/page_smoke.py
python tools/oracle_public/page_smoke.py --json > page-smoke.json
python tools/oracle_public/page_smoke.py --strict
```

`--limit N` 으로 앞 N 짝만. 짝 목록을 고정하려면:

```text
python tools/oracle_public/page_smoke.py --write-manifest tools/oracle_public/fixtures/pairs.json
python tools/oracle_public/page_smoke.py --manifest tools/oracle_public/fixtures/pairs.json
```

매니페스트는 `{"pairs":[{"doc":"...","pdf":"..."}]}` 이다. `sample`/`pdf` 키도 받는다 (M01-1 가 같은 모양이면 그대로 읽는다. 임포트하지 않는다).

## 불일치 재현

리포트의 `repro` 열을 그대로 실행한다.

```text
python tools/oracle_public/page_smoke.py --pair samples/foo.hwp pdf/foo-2022.pdf
rhwp dump-pages samples/foo.hwp --json
python tools/oracle_public/page_smoke.py --pdf-count pdf/foo-2022.pdf
```

## 종료 코드

| 코드 | 조건 |
| --- | --- |
| 0 | 기본. 불일치·ERROR 도 데이터로 출력 |
| 1 | `--strict` 이고 MISMATCH 또는 ERROR ≥ 1 |
| 2 | 인자/매니페스트/PDF 시그니처 사용법 오류 (`--pdf-count` 실패 포함) |
## 한컴 기준 PDF 오라클 쌍 매니페스트 (M01-1)

`samples/` 의 `.hwp`/`.hwpx` 와 `pdf/{stem}-{한컴버전}.pdf` 를 짝 지어
**시각 판정 기준(오라클 쌍)** JSON 을 만든다. 렌더·편집 로직은 건드리지 않는다.
`scripts/visual_sweep.py` 는 수정하지 않는다.

한컴 버전은 2018 / 2020 / 2022 / 2024 이다. `-hwp-2020`, `-hwpx-kopub-2020` 같은
변형과, stem 에 연도가 이미 들어 있는 `pdf/{stem}.pdf` 도 인정한다.
`.hwp` 는 `-hwpx-{year}` PDF 와, `.hwpx` 는 `-hwp-{year}` PDF 와 짝짓지 않는다.

목표 약 269쌍은 이슈의 참고값이다. 실제 개수는 매니페스트의 `pairCount` 를 따른다.
실측값은 체크인된 `oracle_pairs.json`의 `pairCount`, `matchedSampleCount`,
`unmatchedCount`를 따른다. 디렉터리 이름으로 한글 버전을 추론하지 않는다.

## 한 줄로 매니페스트 만들기

저장소 루트에서:

```bash
python tools/oracle_public/oracle_resolver.py --pretty --validate -o tools/oracle_public/oracle_pairs.json
```

오라클 PDF 가 비어 있으면 먼저 `git sparse-checkout add pdf crates` 를 한다.

## 요구사항

- Python 3.10+ (표준 라이브러리만 사용)
- `samples/` 와 단일 오라클 루트 `pdf/`

## 매칭 규칙

1. `samples/` 를 재귀 순회해 `.hwp`/`.hwpx` 만 수집한다.
2. 같은 상대 하위 경로를 `pdf/` 에서 찾는다.
3. 파일명이 `{stem}-{year}.pdf` 이거나 `{stem}-hwp-{year}.pdf` /
   `{stem}-hwpx-{year}.pdf` / `{stem}-hwp-kopub-{year}.pdf` 등 허용 변형이다.
4. `{stem}.pdf` 이면서 stem 안에 2018·2020·2022·2024 토큰이 있으면 그 연도로 짝짓는다.
5. 한 샘플이 여러 버전 PDF 를 가지면 링크를 모두 남긴다.
6. 짝이 없는 샘플은 `unmatched` 에 이유와 함께 남긴다.

## 시험

```bash
python tools/oracle_public/tests/test_oracle_resolver.py
```

픽스처는 `tools/oracle_public/fixtures/mini_repo/` 이다.

## 산출

| 필드 | 의미 |
|---|---|
| `pairCount` | `pairs` 길이 (샘플×PDF 링크) |
| `matchedSampleCount` | 오라클이 하나라도 있는 샘플 수 |
| `unmatchedCount` | 짝 없는 샘플 수 |
| `targetPairCount` | 참고 목표 269 |
| `byHancomVersion` | 연도별 링크 수 |
| `pairs[]` | `sample`, `pdf`, `hancomVersion`, `variant`, `oracleRoot` |
| `unmatched[]` | 짝 없는 샘플과 `reason` |

## M01-f 매니페스트·스윕 고도화

`fatten_catalog.py` 가 기존 resolver·page_smoke·issue_draft 를 읽어
쌍 픽스처·커버리지 표·cheap 스윕 전사·짝 없는 샘플 카탈로그·이슈 초안
예시를 `tools/oracle_public/` 아래에 다시 쓴다. 렌더·`visual_sweep.py` 없음.

```text
python tools/oracle_public/fatten_catalog.py
python tools/oracle_public/test_fatten_catalog.py
```

| 경로 | 내용 |
| --- | --- |
| `fixtures/pairs/by_year/{2018,2020,2022,2024}.json` | 연도별 쌍 픽스처 |
| `fixtures/pairs/by_format/*.jsonl` | 형식별 쌍 |
| `fixtures/pairs/by_root/*.jsonl` | 오라클 루트별 쌍 |
| `fixtures/pairs/index.tsv` | 전 쌍 색인 |
| `reports/coverage_matrix.md` | 형식×연도 행렬 |
| `reports/coverage_by_directory.md` | 디렉터리별 커버리지 |
| `reports/coverage_by_family.md` | 문서군별 커버리지 |
| `reports/pair_index.md` | 전 쌍 표 |
| `transcripts/cheap_sweep.json` | PDF `/Count`+바이트 전사 |
| `transcripts/cheap_sweep.ndjson` | 같은 전사 1행=1쌍 |
| `catalogs/unmatched.json` | 짝 없는 샘플 + 근접 PDF |
| `catalogs/unused_oracle_pdfs.json` | 매니페스트에 안 묶인 PDF |
| `drafts/examples/` | `issue_draft.py` 가 쓴 초안 (제출 안 함) |

cheap 스윕은 `rhwp dump-pages` 를 부르지 않는다. 한컴 PDF 쪽수와 파일
크기만 잰다. 목표 줄 수는 산출물 실측이며, 주석으로 부풀리지 않는다.

### 보존된 Print 영수증 찾기

[Print 영수증 색인](print_receipt_index.json)은 기존 영수증 원문이 있는 저장소 상대 경로와
저장된 파일 바이트의 SHA-256, 기록 형식을 나열한다. 저장소 루트에서 다음 명령을 실행하면
원문의 무결성·형식·경로 쌍을 확인하고 등록 파일별 기록 수를 출력한다. PR에서 JSON 또는 관련 도구가
변경되면 Print receipt index 검사가 해당 tree의 등록 파일로 같은 검증을 실행한다.

```sh
python3 tools/oracle_public/verify_print_receipt_index.py --repo-root .
```

`cases-v1`은 아래 독립 감사기가 읽는 `cases[]` 구조다. `mcp-print-references-v1`은
기존 합동 검토의 `records[]` 원장이다. 각 행의 원본·PDF 경로와 해시, 쪽수, 제품 빌드,
job ID, 출력 모드와 전처리 표식을 원문에서 읽는다. 이 원장에는 `scripts_disabled`인
경우도 있으며, 현재 발급기의 요청 옵션이나 다운로드 응답이 없는 행도 있다.
`mcp-print-execution-list-v1`은 최상위 배열에 각 작업을 기록하며,
`pdf_page_count`와 `bytes`에 출력 쪽수와 바이트 수를 보존한다.
`mcp-print-terminal-pairs-v1`은 단일 객체 또는 `outputs[]`·`records[]`의 한 행에 있는
원본·PDF 경로와 두 해시를 읽는다. 바깥 작업 ID와 성공한 PDF 종료 결과의 작업 ID가 일치해야 한다.
제품 빌드, 전처리, 출력 모드와 쪽수는 원문의 `result` 또는 `print_result`에 기록돼 있다.
예를 들어 [통합 검토 원장](../../mydocs/working/assets/review_integration_20261026/hancom_print_inputs.json)의
`scripts_disabled` 작업은 전처리된 원본을 인쇄했다. 무가공 원본과의 비교에는 별도의 근거가 필요하다.

색인에 포함됐다는 것은 해당 기록을 찾을 수 있다는 뜻이다. 실제 파일 두 개의 바이트,
출력 조건과 쪽 범위는 사용 목적에 맞게 별도로 확인한다.

기여자는 지원하는 형식의 영수증을 보존한 뒤 색인에 상대 경로·형식·원문 해시 한 항목을
추가하고 위 명령을 실행한다. 원본은 기존 경로에 둔다. 원문이 변경되면 변경 사유와
새 해시를 함께 검토한다. 외부에서 재현할 때는 색인과 영수증을 읽은 Git 커밋도 고정한다.

### 독립 Print 기록 대조

저장소 루트에서 다음 명령으로 기존 resolver 후보와 지정한 Print 생성 기록을 대조한다.

```sh
python3 tools/oracle_public/audit_print_pairs.py --repo-root . \
  --receipts mydocs/pr/assets/hyunmyungjanelee_20261112/mcp-print-reference/receipts.json \
  --output output/oracle-print-audit.json
```

`pairs`는 기존 후보와 기록에 명시된 원본·PDF 경로 쌍의 합집합이다.
`resolverCandidate`와 `resolverUnmatched`는 기존 resolver의 선택을 나타낸다.
두 파일의 실제 SHA-256이 기록과 일치하고 지원하는 MCP Print 결과 또는 수동 Print
확인 기록이 있을 때만 `verified`이다. `mismatch`는 기록과 현재 바이트가 다른 경우,
`unavailable`은 확인할 파일에 접근할 수 없는 경우, `candidate`는 증거가 부족한 경우다.
동일 경로 쌍의 중복 기록은 입력 오류로 처리한다. 수동 확인과 MCP 출력은 `print.kind`로
구분한다. 기록에 없는 글꼴, 용지 조건이나 페이지별 시각 일치 여부는 이 도구로 판정할 수 없다.

### 추가·변경된 원본 확인

기준 및 새 tree의 전체 Git 커밋 SHA를 지정하면 검증 디렉터리의 HWP/HWPX를 대조할 수 있다.

```sh
python3 tools/oracle_public/print_source_changes.py --base "$BASE_SHA" --head "$HEAD_SHA"
```

`added`와 `modified`에는 새 tree의 경로·Git blob·실제 원본 SHA-256이 있다. `removed`와
`not_regular_file`은 별도 상태로 기록한다. 작업 목록은 두 커밋의 Git 객체에서만 읽으며
같은 두 커밋으로 반복 실행하면 같은 결과를 낸다. 이후 해당 원본의 저장 제품과
기존 Print 영수증, 전송·공개 범위를 확인해 [인쇄 절차](../../mydocs/manual/mcp_hwp2024Convert_usage.md)를
적용할 수 있다.

### 새로 인쇄할 원본 분류

```sh
python3 tools/oracle_public/plan_print_sources.py --base "$BASE_SHA" --head "$HEAD_SHA"
```

두 커밋 사이에서 변한 원본을 새 커밋의 영수증 색인과 대조한다. 원본 경로와 SHA-256,
실제 PDF의 SHA-256 및 독립 Print 조건을 함께 확인해 `reuse`를 결정한다. 현재 원본에
대응하는 영수증이 없으면 `needs_print`로 분류하고, PDF 누락·검증 실패·복수 기준의
충돌·삭제·비정규 파일은 `hold` 사유를 남긴다. 후속 인쇄 작업은 이 목록을 입력으로
사용할 수 있다. 이 명령은 외부 인쇄 서비스에 연결하거나 PDF를 생성하지 않는다.

### 검증된 Print 결과 색인 등록

인쇄 작업자가 보존한 원본, PDF, 현재 형식의 `cases-v1` 영수증을 먼저 같은 커밋에 둔다.
아래 명령은 지정한 커밋의 Git 객체를 읽고, 두 파일의 SHA-256과 인쇄 조건,
같은 작업의 다운로드 증거, Poppler `pdfinfo`로 확인한 실제 쪽수를 대조한다.
성공하면 공통 색인의 변경분을 표준 출력으로 보낸다.

```sh
python3 tools/oracle_public/register_print_receipt.py --commit "$RESULT_COMMIT" \
  --receipt "$RECEIPT_PATH" > output/print-index.patch &&
  { test ! -s output/print-index.patch || git apply output/print-index.patch; }
```

검증 실패 시 명령은 오류 사유를 표준 오류에 쓰고 종료 코드 2를 반환한다.
같은 영수증이 이미 등록된 커밋에서는 검증을 다시 수행하고 빈 패치를 반환한다.
변경된 영수증으로 기존 기록을 대체하거나 같은 영수증을 다른 경로에 중복 등록하려면 검토가 필요하다.

### 인쇄 작업 재개

전용 작업자는 `plan_print_sources.py --base "$BASE_SHA" --head "$HEAD_SHA" --engine 2020 --rhwp "$RHWP"`으로
확인한 원본 중 전송이 승인된 경로·SHA-256·프로필 하나를 선택한다. 기존 자료를 재사용할 수 없는 경로의 `scope_review`에는 원본·작업자의 전송 승인과 원본의 공개 권한을 각각 확인하도록 기록한다.
다음 명령의 `$PRINT_STATE`는 해당 작업자들이 공유하고 재시작 후에도 보존하는 로컬 디렉터리다.

```sh
python3 tools/refresh_oracle_pdfs.py --source "$SOURCE" --approved-source-sha256 "$SOURCE_SHA256" \
  --print-engine 2020 --server-url "$PRINT_SERVER" --env-file "$PRIVATE_ENV" \
  --job-state-dir "$PRINT_STATE" --receipt-dir "$RECEIPTS" --rhwp "$RHWP"
```

같은 명령은 승인된 입력 바이트와 저장 제품을 확인한 뒤 같은 서버의 작업 ID로 상태 조회·다운로드를 재개한다.
검증된 기존 PDF와 영수증이 있으면 서버 호출 없이 끝난다. 같은 경로에서 원본 바이트가 바뀌면 해당 SHA-256의 새 승인이 필요하다.
시작 응답이 유실됐거나 다른 작업자가 제출 중이면 작업 상태를 보존하고 중단한다. 이때 운영자가 서버에서 원래 작업과 결과를 확인한 뒤 검증한 영수증을 기존 등록 절차로 연결한다. 상태 디렉터리를 교체하거나 삭제해 재전송하지 않는다.
서버가 실패로 판정한 작업은 재실행 때도 보류되며 그 작업 ID와 실패 유형을 확인할 수 있다. 여러 호스트가 독립된 작업 상태로 같은 원본을 제출하는 구성은 지원하지 않는다.
