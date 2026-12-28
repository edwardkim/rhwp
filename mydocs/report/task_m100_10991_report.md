# #10991 Rust 엔진과 CLI 패키지 분리 결과

Issue: #10991 · 2026-12-28 · [이슈](https://github.com/edwardkim/rhwp/issues/10991) · [채택한 설계 A](task_m100_10883_report.md) · [구현 계획](../plans/task_m100_10991_impl.md)

## 사용자가 받는 변경

- Rust 의존성과 공개 엔진 API 이름은 `rhwp`로 유지한다. [엔진 패키지](../../Cargo.toml)는 라이브러리만 제공한다.
  [rhwp-cli](../../crates/rhwp-cli/README.md)가 `rhwp`, `rhwp-q`, `rhwp-agent`를 함께 설치하며 `--bin` 개별 설치도 지원한다.
- [설치와 전환](../manual/crates_io_guide.md#cli-분리-이후의-설치와-게시-순서)에서 구판을 유지하려면 `rhwp`의 버전을
  `'=0.9.3'`으로 고정한다. 개발판은 `cargo install --locked --path crates/rhwp-cli --root "$HOME/rhwp-next"`로 따로 설치한다.
  `dev-tools` 선택은 비게시 개발 도구로 옮겼다. 기존 의존성에 이 기능을 지정한 경우 새 엔진으로 전환할 때 제거한다.
- CLI를 사용하는 통합 검사는 [공통 실행기](../../scripts/with-test-cli.mjs)로 세 실행 파일을 받는다.
  단독 회귀는 `node scripts/run-rust-test.mjs <case>`, 전체 실행은 [로컬 검증 절차](../manual/pr_review/local_validation.md)를 따른다.

## 측정과 검증

[분리 전후 크기](assets/issue10991/sizes.tsv)는 같은 도구로 측정했다. 엔진 Cargo 압축본은
9,761,110 → 9,096,159바이트로 664,951바이트(6.81%) 감소했다. CLI 압축본은 689,607바이트다.
두 패키지를 모두 받는 경우 합계가 종전보다 24,656바이트 늘어난다.
[15개 패키지](assets/issue10991/packages.tsv)가 Git 소스와 Cargo 압축본 모두 10,000,000바이트 미만이다.

| 단계 | 검증 결과 |
| --- | --- |
| [검사 선택과 전달](../working/task_m100_10991_stage1.md) | 240개 경로별 Rust·Native Skia·Render Diff·CodeQL 판정 유지. 실행 경로가 없으면 실패하며, nextest 아카이브를 옮긴 환경에서 집중 검사 14건 통과 |
| [패키지 이관](../working/task_m100_10991_stage2.md) | 제품 소스 239개와 문서 11개를 CLI로 옮기고 글꼴 도구를 분리했다. 12개 기능 조합에서 엔진 의존성 그래프의 기능 목록 일치 |
| [로컬 회귀와 소비](../working/task_m100_10991_stage3.md) | 전체 16,327건 통과·43건 무시. Native Skia 라이브러리 4,039건·실행 파일 13건·통합 255건 통과. 경로 변경과 관련된 검사 2,303건의 실제 실행 확인 |
| [설치와 배포](../working/task_m100_10991_stage4.md) | 정책·잠금·원본과 사본 대조, 설치 전환·복구 23건, 기존 6개 플랫폼 설정과 Linux x86_64 바이너리의 실제 PNG 출력 확인 |

[외부 소비](assets/issue10991/consumer-final.tsv)에서는 Rust 세 구성과 Chrome WASM 두 구성에서 HWP 3쪽·HWPX 1쪽을
열고 편집·저장·재개방했다. 분리 전과 비교해 [명령 26종](assets/issue10883/commands.tsv)과
[MCP 응답 15건](assets/issue10883/mcp.tsv)의 차이는 없었다. 기존 HWP 변환의 수식·링크 손실 진단은 그대로다.
배포 프로필로 직접 빌드한 대상은 Linux x86_64다. 나머지 5개 플랫폼은 기존 배포 설정의 보존을 확인했다.

## 통합과 게시의 경계

- 구현 기준은 [`dd9e1410c2`](https://github.com/edwardkim/rhwp/commit/dd9e1410c2fe4d47f6f7d981c2e01a0a9ec87570)다.
  제품과 설치 안내는 `e762f4b60a`, 패키징 검사는 `f5f93ab03f`에서 확정했다. 이후 변경은 매뉴얼과 검증 기록이다.
- 작업 중 [#10987](https://github.com/edwardkim/rhwp/pull/10987)이 `devel`에 반영됐다.
  `6bd5ec7e85`와의 병합 시뮬레이션에서 충돌은 없었다. 병합 전후 모두 테스트 소스 3,170개, 정적 검사 속성 12,693개,
  자동 suite 28개와 독립 대상 20개다. 검사 모듈 이름이 일치하고 이전 실행 파일 환경 변수를 직접 참조하는 Rust 검사는 없다.
  병합을 모의한 트리의 Git 소스 압축본은 엔진 9,134,730바이트, CLI 692,306바이트다.
  전체 실행 결과는 고정 기준에서 측정했다.
- [구현 PR #11013](https://github.com/edwardkim/rhwp/pull/11013) 제출 시 `devel`은 `ccfe60f756`이었다.
  최초 제출본 `01980e3a15`과의 병합 트리 `4e912fd603`에서 15개 패키지를 다시 확인했다.
  Git 소스와 Cargo 압축본은 각각 엔진 9,138,805바이트와 9,108,612바이트, CLI 692,306바이트와 689,611바이트다.
  엔진의 추가 분리 설계는 [#11012](https://github.com/edwardkim/rhwp/issues/11012)에서 다룬다.
- [최초 Lint 실패](https://github.com/edwardkim/rhwp/actions/runs/52182278323/job/161362728616)를 로컬에서 재현했다.
  검증 도구가 이전 엔진 경로에서만 `ir-diff` 분기를 찾았다. 과거 측정 자료의 생성 경로는 보존하면서
  [명령 검사](../../tools/llm_verifier/shadow_agree/tests/test_checks.py)가 분리한 CLI의 최상위 명령과
  `edit`·`inspect` 하위 명령, CLI와 엔진 진단의 응답 필드를 확인하도록 고쳤다.
  검증 도구의 Python 152건과 독립 Rust 70건이 통과했다. 메모리에서 명령 분기 4곳과 `pageCount` 필드를
  하나씩 뺀 대조군 5개는 각각 누락을 검출했다. 병합 트리의 인접 Python 270건과 Node 403건도 통과했다.
- 병합 뒤 [CI 변경의 후속 기록 절차](../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 따른다.
- 정규 릴리즈에서 `rhwp-cli` 이름의 가용성과 권한을 다시 확인하고 제품 버전과 차트의 새 버전을 확정한다.
  로컬 전환용 `0.10.0`과 `0.1.4`는 모의시험에만 썼다. 변경된 차트·PDF 하위 패키지부터 엔진, CLI 순으로
  인덱스와 체크섬을 확인해야 한다. 기존 `0.9.3`은 그대로 유지한다.
