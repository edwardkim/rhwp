# #10991 3단계 — 전체 회귀와 독립 소비 검증

2026-12-28 · [계획](../plans/task_m100_10991_impl.md) · [패키지 분리](task_m100_10991_stage2.md)

기준은 `dd9e1410c2`, 패키지 검증본은 `007df33823`이다. 그 뒤 참조 자료 생성기
`f5d2aab100`과 비게시 도구 `4ba8c0eda7`를 보정했다. 두 변경은 엔진과 CLI 패키지에 들어가지 않는다.

## 실행한 검사와 대조 방법

- [변경된 기존 파일 442개](../report/assets/issue10991/default-stats.tsv)의 검사 이름과 개수를 이전 소스와 대조했다.
  2,303개 중 기본 구성에서 2,227개, Skia에서 75개, PDF 가져오기를 끄고 1개를 확인했다.
- 최소 글꼴 환경에서 `node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test --tests --test-threads 10 --no-fail-fast`를 실행했다.
  [55개 대상](../report/assets/issue10991/default-results.tsv)에서 발견한 16,370건 중 16,327건 통과, 기존 무시 43건이다.
  nextest 목록에서 실행 대상과 실제 통과 결과를 이름별로 비교해 누락과 중복이 없음을 확인했다.
- [기능별 실행](../report/assets/issue10991/feature-results.tsv)은 `release-test` 프로필과 `native-skia`로
  라이브러리 4,039건 통과·11건 무시, 실행 파일 13건, CI 통합 모듈 21개 223건, 추가 모듈 7개 32건 통과다.
  `node scripts/run-rust-test.mjs --cargo-test issue_7911_pdf_cli -- --no-default-features --features wasm-api`는
  4건이 통과했고 이 중 1건이 PDF 비활성 전용이다. 구성별로 겹치는 검사는 합산하지 않는다.
- 첫 전체 실행에서 #6757의 PDF 글자 수가 8개에서 4개로 줄었다. 격리 환경에서 WSL의 DNS 설정 링크 대상이
  가려져 자동 웹 글꼴을 받지 못했다. 기준과 분리본에서 같은 실패를 재현한 뒤 설정 파일을 읽기 전용으로
  연결했다. 양쪽이 통과했고, 받은 웹 글꼴 두 개만 캐시한 오프라인 대조도 통과했다.
  노출된 시스템 검색 글꼴은 공개 5개이고 재배포 가능한 Happiness Sans 시험 파일은 직접 읽을 수 있다.
- `cargo fmt --all -- --check`, 호스트와 WASM Clippy, workspace 빌드·전체 대상 Clippy,
  WASM 검사, 회귀 목록·분류, 에이전트 사전 검사를 통과했다. 비게시 글꼴 생성기의 `needless_range_loop`를
  고친 뒤 Clippy와 전용 5건을 다시 통과했고 Happiness Sans 결과도 같았다.
  참조 자료 생성기의 MCP 명령 168개와 CLI 명령 99개를 실행 파일의 목록과 대조했다.

## 저장소 밖에서 확인한 항목

1. [분리 전 소비 실험](../report/assets/issue10883/consumption.md)에 맞춰 로컬 읽기 전용 sparse 인덱스에
   게시본 10개와 현재 소스에서 만든 5개를 공급했다. 15개 모두 Git 소스와 실제 Cargo 압축본이 각각
   10,000,000바이트 미만이다. 엔진은 9,126,506 / 9,095,997바이트, CLI는 692,306 / 689,615바이트였다.
2. 별도 Cargo 홈과 설치 위치에서 저장소·경로 패치 없이 `cargo install --locked rhwp-cli --version '=0.9.3'`와
   각 `--bin` 설치를 대조했다. 세 실행 파일 모두 전체 설치와 개별 설치의 해시가 같다.
   이 버전은 로컬 검증용이다. 설치 실험은 최적화 수준 0, LTO 해제, 코드 생성 단위 128을 사용했다.
   별도로 저장소의 `--path crates/rhwp-cli` 설치에서 엔진과 명령의 실제 소스 경로를 대조했다.
3. [명령 26종](../report/assets/issue10883/commands.tsv)과 [MCP 15건](../report/assets/issue10883/mcp.tsv)의
   종료 코드, JSON, 표준 출력과 오류가 일치했다. PDF 시간과 메모리는 값의 유효성을 따로 확인했다.
   [기능별 대조](../report/assets/issue10883/feature-checks.tsv)에서 PDF 비활성 시 종료 코드 1과 출력 파일 부재,
   Native Skia의 PNG 71,894바이트와 해시를 재현했다. 웹 글꼴을 캐시한 상태에서도 PNG가 같았다.
4. [기능 그래프 12종](../report/assets/issue10991/features.tsv)과 [외부 소비 5종](../report/assets/issue10991/consumer-results.tsv)을 확인했다.
   외부 잠금 파일 341개 항목에 CLI와 개발 도구가 없었다. Rust 기본·최소·WASM API 구성과
   `wasm-opt -O1`, `wasm-bindgen 0.2.127`로 만든 브라우저 두 구성에서 HWP 3쪽·HWPX 1쪽을 열고 편집·저장·재개방했다.
   HWP 5 변환의 기존 수식·링크 손실 진단은 기준과 같다. 브라우저 최소 구성과 API 구성의 내보내기 수는 3개와 22개다.
