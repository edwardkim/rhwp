# Gym 운영 종료와 독립 비교 도구 검증

2026년 12월 25일 · 이슈 [#10828](https://github.com/edwardkim/rhwp/issues/10828) · [구현 계획](../plans/task_m100_10828_impl.md)

기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서
`ed09f7e52daa2e62fe310f270afda18ec721babe`까지의 로컬 검증 기록이다.

## 제거 범위와 보존한 기능

- `gym/` 추적 파일 2,138개 중 1개를 [독립 비교기](../../tools/competitive_bench.py)로 옮겼다.
  나머지 2,137개와 전용 워크플로, 운영 매뉴얼, 합성 증적 43개를 제거했다.
  전용 Python 검사 파일 46개 중 비교기 3개는 이동했고 과제 16개와 운영 도구 27개는 제거했다.
- [루트 무시 규칙](../../.gitignore)은 기존 제출물·개인 키·초대 파일과 임시 보고서에만 적용한다.
  기본 작업 공간의 실제 제출물 4,473개를 보존했다. 임시 Git 저장소에서 이전과 변경 후 규칙을 번갈아 체크아웃했다.
  모의 자료 10개의 바이트와 무시 상태가 유지됐고 일반 소스 파일은 Git에 표시됐다.
- 기존 부서 ID 8개와 승급 기준 5단계가 같다. [배정기](../../tools/agent_dispatch.py)는 기존
  `startTask`와 `profile`에 `null`을 반환한다. 일반 부서 6곳의 안내서·CLI 도움말과 서비스 부서
  2곳의 안내서를 실제로 열었다. 지정 경로만 준비해 모의 제출물을 둔 경우에도 응답이 같았다.
  잘못된 부서와 존재하지 않는 안내서는 각각 종료 코드 2로 거부했다.
- [연구 노트 검사](../tech/investigations/issue-3587/probes/gym-labnote.py)는 `export-tables`로 표 수와
  6개 셀의 값, 앞의 표 6개를 검사한다. 같은 후보 CLI로 이전 검사와 새 검사를 실행했다.
  HWP·HWPX 각각 13건을 통과했고, 미편집·복사 누락·개별 채움 누락의 실패 항목이
  각각 7·5·4개로 그 내용까지 같았다. 두 형식 모두 저장본 SHA-256, 문단 구조와 용지 설정이 일치했다.
  결과의 표 ID는 15개 모두 고유했다.
- MCP는 기존 `rhwp://docs/gym`에서 [종료 안내](../manual/gym_optional_tool.md)만 제공한다.
  종료 전 자료 두 건은 기준 커밋에 고정했다. 빈 디렉터리에서 `mcp-serve`를 실행해
  초기화, 리소스 15개 중 해당 URI 1개, 기존 이름·제목·MIME, 본문 685바이트와 크기,
  미등록 URI 오류 `-32002`를 확인했다. 실행 후 디렉터리도 비어 있었다.

## 검사 결과

| 범위 | 결과 |
|---|---|
| 독립 성능 비교 | 이전 162건과 자료 보존 1건을 합친 163건 통과. v0.9.3 `release`로 `samples/shift-return.hwp`의 `export-text`, `info`, `structure`, `convert` 각 1건 성공. 새 JSON·Markdown 재생성 결과와 예전 `gymCompetitiveBench` 1.0 JSON의 재출력은 각각 대조본과 바이트 일치. |
| 에이전트 | Gym을 빼기만 했을 때 실패한 배정·표준·프레임 검사를 포함한 5개 모듈 39건 통과. 표준의 연결 대상 4개와 프레임 하위 체계 8개 확인 |
| Rust | 집중 4건과 전체 `release-test` 16,094건 통과. 기본 실행 제외 43건. fmt, Native·WASM·워크스페이스 전체 대상 Clippy, workspace·release 빌드, 테스트 대상 48개와 단위 검사 분류 4,091건 확인. |
| 브라우저 | Docker WASM 최적화 빌드와 TypeScript 검사 통과. Studio 3,078건 모두 통과. Chrome에서 #4694 차트 편집·실행 취소·무편집·비차트 대조군 확인. |
| 패키지 | 기준·후보의 `.crate` 파일 목록 각 2,257개 동일. MCP 포함 문서 11개와 희소 체크아웃 2개 확인. 같은 소스의 PDF 백엔드 패키지와 조합해 빌드·MCP 실행 통과. 레지스트리 단독 결과는 아래 기재 |
| CI 계약 | Python 21개 파일 379건, Node 6개 파일 235건, 영향 분류와 재사용 484건 통과. YAML 26개 파싱 및 actionlint 통과 |

### Studio 확인

Docker에서 새로 만든 `pkg/rhwp_bg.wasm`의 SHA-256은
`3d229fac42575a20adf89299fb5369047600a3ab354bf45801cdc33c288d06cc`다.
첫 `npm test`에서는 Node용 WASM이 없어 두 건을 건너뛰었다. 같은 컴파일 결과에서
`wasm-bindgen` 0.2.127의 `--target nodejs`로 Node 바인딩을 만들고 전체를 다시 실행했다.
건너뛴 검사와 실패는 모두 0건이다.

[차트 시험](../../rhwp-studio/e2e/issue-4694-chart-data-edit.test.mjs)에서 과제 생성에 쓰던
메타데이터를 제거한 뒤에도 메뉴 노출과 더블클릭 진입을 확인했다. 첫 값을 4.3에서 91.7로
수정한 뒤 Ctrl+Z로 4.3을 복원했다. 값 변경 없이 확인해도 유지됐다. 한셀 OLE 대조군에는
차트 편집창이 뜨지 않았다. 이 단계에서 `insert:equation-edit` 오류가 콘솔에 기록됐다.
같은 새 WASM에서 변경 전 E2E도 실행해 같은 동작과 로그를 확인했다. Studio 제품 코드는 그대로다.

### Rust 실행 조건

공용 `target/pr-review`를 사용했다. `node scripts/rust-test-suite-manifest.mjs --prepare` 후
[격리 절차](../manual/pr_review/local_validation.md#회귀-테스트의-최소-글꼴-환경)에 따라
`bwrap`으로 사용자 홈의 글꼴, Windows 드라이브와 시스템 글꼴을 숨기고 `RHWP_FONT_PATH`를 해제했다.
`fc-list`에는 저장소의 NotoSansKR ExtraLight·Regular, NotoSansSymbols2 Regular,
RHWPOldHangul Regular, RHWPPublicBatang Regular만 나타났다. HappinessSansVF 테스트 파일은
명시 경로에서 읽을 수 있었다.

첫 전체 실행은 16,093건이 통과하고 [#6757 PDF 글꼴 관측](../../tests/cases/issue_6757_pdf_font_observation.rs) 1건이 실패했다.
격리 환경의 `/etc/resolv.conf`가 가리키는 `/mnt/wsl/resolv.conf`를 읽지 못해
함초롬돋움과 함초롬바탕을 준비할 때 DNS 조회가 실패했다. 이 파일 하나만 원래 경로에
읽기 전용으로 연결했다. 글꼴 노출 목록이 그대로인 조건에서 실패했던 한 건이 통과했다.
전체 재실행에는 작업용 `RHWP_WEBFONT_CACHE`를 별도로 지정했다. 테스트 코드와 기대값을 유지했다.
아래 Cargo 명령은 이 환경에서 공용 경로를 `CARGO_TARGET_DIR`에 지정해 실행했다.
로컬 nextest 0.9.137이 저장소 권장 버전 0.9.140과 달라 CI 시간 수집 프로필의
`junit.report-skipped` 옵션을 인식하지 못한다는 경고가 있었다. 이 실행에는 기본 프로필을 사용했다.

```bash
cargo nextest run --locked --cargo-profile release-test --test regression_suite_011 --test regression_suite_014 \
  -E 'test(issue_6916_gym_optional_resource) | test(issue_4586_gym_t12_contract)' --test-threads 4 --no-fail-fast
cargo nextest run --locked --cargo-profile release-test --tests --test-threads 10 --no-fail-fast
```

## CI와 다음 승격

변경 분류기는 삭제와 추가를 분리한 목록에서 `full`을 선택했다.
기존 Gym 전용 workflow의 [마지막 성공 실행](https://github.com/edwardkim/rhwp/actions/runs/50639909760)은
PR의 `a9d1557860`에서 진행됐다. 전용 검사가 사라지면 기존 자동 수집만으로는
독립 성능 비교기 검사가 실행되지 않으므로 공용 Lint 작업에 세 모듈을 한 번씩 추가했다.
새 작업이나 추가 권한을 부여하지 않았다. `devel`과 `main`의 필수 검사는 모두
`Build & Test`다. 보호 설정은 그대로다.

[승격 정책](../../scripts/workflow_promotion_policy.json)의 전환 항목은
`.github/workflows/gym-release-gate.yml`이 삭제되고 기존 SHA-256이
`21e1bacfce2d8f68967c912757c217e9db9eb579d61df30c105d43fb7c3eb2af`일 때만 적용한다.
`main`의 `915ddb6e8a`와 비교한 목록 12개에서 변경한 CI와 삭제한 워크플로 두 항목을 분리해
모의 검증했다. 같은 커밋에 대해 `edwardkim`이 수동 실행한 CI의 `CI preflight`, Lint,
`Build & Test` 성공을 두 항목의 근거로 수용했다. 실행·작업 누락, 다른 커밋·해시·호출자·이벤트,
파일 재등장 등 11개 반례는 거부했다. 실제 승격 검증은 별도이며, 양쪽 브랜치에서 파일이 사라진 뒤
전환 항목을 제거할 수 있다.

문제가 생기면 별도 브랜치에서 `git revert ed09f7e52d`로 코드와 CI를 함께 복원하고
같은 로컬 검사와 후보 CI를 다시 확인한다. 별도 Git 인덱스에 구현 변경을 역적용했을 때
계획 커밋 `a052550cb5`의 트리 `fa990e195d8eff049cbbc85ea29ca7422a23d5b3`가 재현됐다.
사용자 제출물과 개인 키는 복원 대상에서 제외한다.
실제 제출·병합과 #10828·#6684의 종료 처리는 하지 않았다. CI 변경 후속 기록은
[옵션 2](../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)에 따라
병합 SHA의 실행 시간 자료 게시 결과를 확인하고 별도 PR로 처리한다.

## 기준에서도 발생하는 사항

- 승격 전체 목록에는 두 버전 모두 `actions/cache/restore@v6`와 `actions/cache/save@v6`의
  고정 참조 위반이 남아 있다. 이번 작업은 승격 정책의 참조 검사를 유지한다.
- 배포용 추가 검사 `scripts/crates_io_source_preflight.py`는 10,000,000바이트 미만을 요구한다.
  기준의 Git 소스 압축본은 10,144,924바이트, 후보는 10,144,312바이트로 둘 다 실패했다.
  Cargo가 만든 실제 `.crate`도 각각 10,114,257바이트, 10,113,692바이트다.
  크레이트 게시 준비는 별도 조치가 필요하다.
- 두 버전에서 `cargo package -p rhwp --offline --locked --no-verify`로 만든 소스를 각각 풀고
  별도 디렉터리에서 `cargo build --frozen --bin rhwp`를 실행했다. 두 패키지의 `Cargo.lock`은
  바이트가 같고, 레지스트리의 `rhwp-pdf-import-backend 0.3.78-rhwp.2`를 사용하면 모두
  [extract.rs](../../src/parser/pdf/extract.rs)에서 E0599 두 건,
  [lowering.rs](../../src/parser/pdf/lowering.rs)와 [structured_lowering.rs](../../src/parser/pdf/structured_lowering.rs)에서
  E0609 세 건으로 실패한다. [선행 수정](https://github.com/edwardkim/rhwp/commit/7b85079aceffce68ed6cbbfa52cf9074071a212b)에서 사용한
  `consecutive_indexed_strip`, `decode_indexed_strips`, `type3_empty_unicode`가 해당 배포본에는 없다.
  같은 커밋의 `vendor/rhwp-pdf-import-backend`를 별도로 `cargo package`하고, 풀어 둔
  패키지 하나만 임시 `[patch.crates-io]`로 연결해 `cargo build --offline --bin rhwp`를 실행했다.
  빌드와 빈 폴더에서의 MCP 검사가 통과했다. 임시 잠금 파일에는 이 백엔드의 출처와 체크섬만 빠졌다.
  저장소의 PDF 코드, 의존성 버전, 패키지 용량 기준은 그대로다.
- Markdown 검사에서 기존 #8902의 `focused-nextest.log` 누락 1건이 남았다.
  문서 메타데이터 오류는 비교 보고서의 항목 4개를 정리해 100건에서 96건으로 줄었다.
  두 검사 모두 종료 코드 1이다. 기존 문서의 상대 경로를 Git 추적 목록에 대조한 별도 검사에서도
  새 누락은 없었다. 과거 커밋으로 고정한 링크 34개는 해당 트리에 실제 대상이 있는지 확인했다.
- 공용 CI 외의 `test_agent_*.py` 26개 모듈을 파일별로 추가 실행했다. 21개가 통과했고
  5개는 기준에서도 실패 항목이 같았다. CLI 바이너리 개수, 기여 안내와 지식 지도의 이전 문구,
  MCP 도구 정의 함수 이름을 참조하는 검사다. 이번 변경에서 해당 기대값을 바꾸지 않았다.
