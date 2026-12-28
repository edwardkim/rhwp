# #10883 외부 소비와 이관 전제 검증

Issue: #10883 · 2026-12-27 · [시제품 구성](task_m100_10883_stage1.md) · [설치·명령 비교](task_m100_10883_stage2.md)

## 격리한 소비 프로젝트

[실험 코드와 명령](../report/assets/issue10883/consumption.md)은 현행과 두 안에서 같다.
워크스페이스 외부 프로젝트가 레지스트리로부터 받은 `rhwp`의 체크섬은 각각 [해당 실험 패키지](../report/assets/issue10883/packages.tsv)와 일치했다.
세 소비자의 잠금 파일은 엔진 체크섬을 제외한 의존 패키지·버전·출처·체크섬이 같았다.
어느 라이브러리 소비자도 `rhwp-cli`, `rhwp-agent`, `rhwp-q`, `font-metric-gen`을 가져오지 않았다.

| 대상 | 구성당 검사 조건 | 확인 결과 |
| --- | --- | --- |
| Rust | 기본, 기본 기능 끔, `wasm-api`만 사용 | 세 구성에서 9건 통과. 기본에서만 PDF 가져오기·ICC·JBIG2·JPEG 2000 활성 |
| Chrome | 최소 기능, `wasm-api`만 사용 | 세 구성에서 6건 통과. `HwpDocument`와 `version`은 `wasm-api`에서만 노출 |
| 제품별 기능 | 기본, `wasm-api`만 사용, 기본과 `native-skia`, 최소 기능 | [20개 조합](../report/assets/issue10883/cli-trees.tsv)의 실효 엔진 기능 일치 |

[실행 원장](../report/assets/issue10883/consumers.tsv)은 HWP 3쪽과 HWPX 1쪽의 열기를 기록했다.
공개 에이전트 타입을 참조하고 각 입력의 원본과 첫 문단에 글자를 추가한 편집본을 HWP와 HWPX로 저장했다.
다시 읽은 본문의 최상위 문단 문자열은 모두 일치했다.
`wasm-api`를 켠 브라우저에서는 JS로 두 형식을 다시 내보내고 `HwpDocument`에서 쪽수까지 대조했다.

검사 범위에 주의한다. HWPX를 HWP로 변환할 때 [기존 직렬화 진단](../../src/serializer/control.rs)이 나왔다.
한 번의 Rust 실행에서 원본과 편집본을 합해 `Formula` 6건, `Hyperlink` 2건의 파라미터 손실이 보고됐다.
[9개 실행의 진단과 쪽수](../report/assets/issue10883/conversion-diagnostics.tsv)는 해시까지 같았다.
이 검사는 분리 전후 소비 동작과 진단 보존을 보여 준다. 형식 변환에서 모든 필드가 보존된다고 판단할 수는 없다.

Chrome 159.0.8154.59는 원래 WASM을 실행했다. `wasm-bindgen 0.2.127`과 `wasm-opt 130 -O1`을 거친 파일은
최소 기능이 23,827,994바이트, 공개 JS API를 켜면 37,913,874바이트였다. 같은 기능끼리도 파일의 SHA-256은 달랐다.
[경로 대조](../report/assets/issue10883/wasm-paths.tsv)에서는 각 Cargo 홈에 실제로 생긴 레지스트리 폴더 이름
`127.0.0.1-` 뒤의 16자리 16진수만 메모리에서 0으로 치환했다.
각각 1,463곳과 2,136곳이 바뀌었고 그 밖의 바이트는 세 구성에서 같았다.

## 선택 기능과 개발 도구

[기능별 실행](../report/assets/issue10883/feature-checks.tsv)에서 PDF 제외판과 Native Skia판의 `info` JSON은
기본판과 같았다. PDF 제외판의 가져오기는 세 구성 모두 표준 출력과 결과 파일 없이 종료 코드 1을 반환했다.
표준 오류의 `PDF_IMPORT_DISABLED`도 같았지만 [재빌드 안내](../../src/cli/commands/pdf_import.rs)는 기존 루트 패키지를 전제로 한다.
전환 시 주 CLI의 기본 빌드 예시는 `cargo build -p rhwp-cli --bin rhwp`로 고친다.
Skia에서 `HappinessSansVF.ttf`로 내보낸 첫 쪽 PNG는 모두 71,894바이트이고 해시까지 일치했다. 이 대조는 한 표본에 한정한다.

`font-metric-gen`의 글꼴 단독 조회는 양쪽 시제품에서 현행과 같았다.
분리한 도구는 상대 계획 파일을 다른 저장소에서 찾는 문제가 있어 [추가 패치](../report/assets/issue10883/dev-tool.patch)로 보완했다.
[계획 처리 대조](../report/assets/issue10883/generator.tsv)에서 보정 전 실패를 재현했고, 보정 후 두 항목의 생성 소스와
도구 자체의 해시를 제외한 메타데이터가 기존 대조군과 같았다. 도구 해시는 각각의 실제 소스와 일치했다.
공유 target에 있는 실행 파일의 위치와 임시 디렉터리의 경계를 바로잡아 기존 Node 검사 5건을 모두 통과했다.

[이관 전제](../report/assets/issue10883/paths.md)에는 소스 참조 검사와 CI 선택 조건까지 기록했다.
경로만 바꾸면 6개 파일의 검증 범위가 축소된다. 기존·신규 경로를 함께 등록하는 모의 판정으로 240개 파일을 일대일 대조했다.

## 공식 사전 검사와 배포판의 차이

제품 소스를 고정한 비교와 실제 이전 버전에서의 전환을 분리했다.
[소스 검사](../report/assets/issue10883/source-checks.tsv)에서 현행 14개, A 15개, B 17개 모두 런타임 입력 17개와 글꼴 7개를 확인했다.
시제품의 정책과 런타임 목록은 출력 폴더에 따로 구성했다. 두 시제품의 엔진·CLI 압축본 모두 직접 생성한 결과와 같았다.

세 구성에 공통으로 공급했던 `rhwp-contracts 0.1.1`과 `rhwp-ooxml-chart 0.1.3`을
[기존 배포 커밋](https://github.com/edwardkim/rhwp/commit/d29161a12171a8dab4982089752b25414fd2bd4f)에 대조했다.
[파일별 원장](../report/assets/issue10883/source-parity.tsv)에서 전자는 8개 모두 같고 후자는 15개 중 `src/lib.rs`,
`src/renderer.rs`, `src/renderer/cartesian_layout.rs`가 다르다. 이전 차트 출처를 지정한 음성 대조를 소스 사전 검사가 거부했다.
따라서 공통 의존성을 사용한 [크기와 설치 비교](task_m100_10883_stage2.md)는 최신 차트 코드의 배포 근거로 사용할 수 없다.

## 최신 차트를 포함한 A안의 배포 순서 모의 검증

1. [A 패치](../report/assets/issue10883/one.patch)를 적용한 실험 커밋 `a23dcc0e24`에서
   [버전 전환 패치](../report/assets/issue10883/rehearsal.patch)를 적용했다. 개발 도구용 추가 패치는 별도 실험이다.
   작성자와 커미터를 `Local study <prototype@example.invalid>`로, 두 시각을 `2026-12-27T22:01:00+09:00`으로 지정해
   `Isolate chart dependency for local packaging rehearsal`로 커밋했다. 결과는 `54424c3ea0eaff44ec7ce2426cb079ea4b0af679`다.
2. [A안의 임시 정책](../report/assets/issue10883/consumption.md#패키지-경계-확인)에서 `product_release`, `rhwp`와 `rhwp-cli`의
   버전을 `0.10.0`으로, `rhwp-ooxml-chart`의 버전을 `0.1.4`로 두었다. CLI에서 엔진, 엔진에서 차트로 가는 의존 버전을 각각 정확히 고정했다.
   `rhwp-contracts`의 `published_origin.source_sha`와 `archive_sha256`에는 [순서별 원장](../report/assets/issue10883/rehearsal.tsv)의 두 번째 행에 있는
   커밋과 체크섬을 사용했다. 이 번호들은 새 패키지를 공개하지 않고 전환 순서를 확인하기 위한 실험값이다.
3. `scripts/crates_io_source_preflight.py`를 같은 런타임 목록과 수정한 정책으로 다시 실행했다.
   15개 중 기존 아카이브 10개를 재사용했고 차트 → SVG 변환기 → PDF 백엔드 → 엔진 → CLI 순으로 5개를 새로 포장했다.
   SVG 변환기는 `0.13.0-rhwp.3`, PDF 백엔드는 `0.3.78-rhwp.3`이다.
   새 차트의 모든 Rust 파일이 작업 트리와 같고 두 잠금 파일의 관련 의존성이 원장과 일치했다.
4. [게시 사전 검사 코드](../../scripts/crates_io_publish_preflight.py)의 `dependency_order`와 `audit_archives`로
   15개의 순서·출처·체크섬을 확인했다. 엔진·CLI 순으로 Git 압축본은 9,117,968바이트와 691,065바이트,
   실제 Cargo 패키지는 9,088,398바이트와 687,847바이트다.
   [설치와 복구](../report/assets/issue10883/transition.tsv)는 이 묶음과 정식 0.9.3을 같은 로컬 인덱스에 두고 시험했다.
   공개 레지스트리의 이름·소유권과 게시 가능 여부는 평가하지 않았다.

### 전환 시험의 공급 순서

같은 번호를 쓴 시제품과 분리해 빈 Cargo 홈에서 시작했다.
공식 `rhwp-0.9.3.crate`는 9,956,984바이트, SHA-256은
`cb449733b5ae0e1c722a46ab521f74ed2379f8c9dcdf9e1c782e413871a4cbb7`이다.
로컬에 보존된 공개 인덱스의 해당 버전, 체크섬과 게시 철회 여부를 대조했고 이전 잠금 파일의 의존 버전도 공급했다.

- `rhwp`에는 정식 0.9.3과 모의 0.10.0을 제공했다. 처음에는 `rhwp-cli`를 인덱스에서 빼고 설치를 요청해
  신판 CLI를 찾지 못해도 구판 재설치가 가능한지 대조했다. 이후에만 새 CLI를 추가했다.
- 설치 호출은 모두 `--locked --root <실험별 경로>`를 사용했다. 원장의 `all`은 `--bin`을 생략한 경우다.
  `existing`에는 0.9.3으로 설치한 주 CLI와 Cargo 설치 기록을 복사했다. 충돌 전후 실행 파일의 SHA-256은
  `3432c9840d02aae198c52e50e7ced5e0a93e7523c27554396385d28b06035d5e`로 같았다.
- 첫 시도의 신판 컴파일이 종료 신호로 중단돼 설치 기록을 보존한 채 동일한 버전과 캐시로 다시 실행했다.
  결과는 설치·복구 동작 판단에만 사용했다. 각 버전의 전체 설치 경로 두 개로 자식 프로세스의 `PATH` 순서를 바꾸고
  세 명령에 `--version`을 지정했다. 모의 신판의 `rhwp info hwp_table_test.hwp --json`은 `hwp5`와 3쪽을 반환했다.
