---
kind: canonical
status: active
canonical: mydocs/manual/github_operations.md
last_verified: 2026-12-13
---

# GitHub 저장소 운영 매뉴얼

> 이 문서는 rhwp의 GitHub 저장소 설정과 GitHub Actions를 반복 운영하는 절차의 정본이다.
> 제품 소스의 구현·검증은 [문서와 Git 워크플로우](codex/docs_and_git_workflow.md), PR의
> 검토·통합은 [PR 리뷰·통합 워크플로우](pr_review_workflow.md), 실제 패키지 배포는
> [배포 가이드](publish_guide.md)를 함께 따른다. 이 문서는 그 절차를 복제하지 않고 운영 변경의
> 분류, 비례 검증, 적용 후 관찰과 복구를 담당한다.

## 병합 후 자동 실행 정책 (#7070)

검증 CI는 PR에서 완료한다. main/devel branch push는 CI·CodeQL·Adapter inter-diff·Proptest
roundtrip을 시작하지 않으며, Oracle advisory도 devel push를 구독하지 않는다. 재사용 증거가
없다는 이유로 병합 후 Full CI를 실행하거나 수동으로 재실행하지 않는다.

`devel` push에서는 `Refresh nextest target duration data`가 실행 시간 메타데이터만 갱신한다.
단, PR CI의 trigger 생략 경로와 `AGENTS.md`, `CLAUDE.md`, `llms.txt`, 일반 `mydocs/**`만
바뀐 push는 경로 필터로 생략한다. `mydocs/tech/canvaskit-parity-implementation.md`와
`mydocs/tech/text-ir-v2.md`는 PR CI와 동일하게 렌더링 계약 문서로 분류해 실행한다.
문서와 코드가 섞인 push 및 `devel`의 명시적인 `workflow_dispatch`는 계속 실행한다.
성공 PR CI의 정확한 head 또는 완전한 linear review-only 후행 변경을 확인한 후보에서 B/C/D/E
실측을 읽는다. artifact의 run/repository/head/PR/tested merge와 worker별 실제 attempt를
검증하므로 lint만 재실행한 attempt 2에서도 성공 worker attempt 1의 실측을 사용할 수 있다.
증거 누락·만료·불일치는 갱신 보류이며 검증 CI fallback이 아니다. 기록은
`ci-metrics/nextest-target-durations`에만 쓰고, 쓰기 전 최신 devel SHA를 확인한다.

GitHub `latest` Jobs API는 부분 재실행에서 실행하지 않은 worker도 새 ID/attempt로 복사할 수 있다.
#7068 실측에서는 B/C/D 실행 시각이 동일한 채 attempt 2로 표시되고 artifact는 attempt 1에 남았다.
수집기는 attempt별 Jobs API의 원본과 name/run/head/status/시작·완료 시각을 모두 대조한 경우에만
원본 attempt로 복원한다. 다른 실행 시각의 과거 성공 job으로 대체하지 않는다.


issue close 자동화는 업무 메타데이터 처리로 유지한다. release tag 빌드, main Pages 배포,
독립적인 정기 보안 분석, 명시적인 workflow_dispatch는 병합 후 검증 CI와 별도 목적이다.
이 예외를 devel 병합의 중복 검증 경로로 사용하지 않는다.

push trigger 제거와 새 duration workflow는 해당 변경의 devel 병합부터 적용된다. 반면
CI Impact Policy Controller의 `pull_request_target`/`workflow_run` 배선 변경은 기본 branch
main에 정상 release된 뒤 활성화된다. policy 모듈은 live base에서 로드하므로 이를 구분해 보고한다.

### nextest 실행 시간 자료 게시 확인

후속 문서 커밋을 push하거나 후속 기록 PR을 병합하기 전에 원 PR의 **병합 SHA**로
[`Refresh nextest target duration data`](../../.github/workflows/refresh-nextest-duration.yml)를 찾는다.
문서만 바뀌어도 `devel`이 전진하면 이 실행은 이전 측정값 게시를 건너뛸 수 있다.
일반 문서 push는 새 갱신도 시작하지 않는다.

~~~bash
# pr_number는 병합된 원 PR의 번호다.
merge_sha=$(gh api "repos/edwardkim/rhwp/pulls/$pr_number" --jq '.merge_commit_sha')
gh run list --repo edwardkim/rhwp --workflow refresh-nextest-duration.yml \
  --branch devel --event push --commit "$merge_sha" --json databaseId,headSha,status,conclusion,url
# headSha가 일치하는 실행이 끝나면 해당 databaseId를 run_id로 사용한다.
job_id=$(gh api "repos/edwardkim/rhwp/actions/runs/$run_id/jobs" \
  --jq '.jobs[] | select(.name=="Refresh nextest target duration data") | .id')
gh api "repos/edwardkim/rhwp/actions/jobs/$job_id/logs"
~~~

실행 요약의 `Duration metadata publication` 또는 게시 단계 로그에서
[결과 객체](../../scripts/publish-nextest-duration-data.mjs)를 읽는다. `sourceMergeSha`가 병합 SHA와
같은지 확인한다. 실행 전체나 게시 단계가 `success`여도 실제 쓰기가 생략될 수 있다.
결과 객체가 없으면 수집·준비 단계의 로그와 게시 단계의 `skipped` 사유를 확인한다.

| 확인 결과 | 후속 문서 처리 |
|---|---|
| 실행 대기·진행 중 | 로컬에서 문서와 증적을 준비하며 실행이 끝날 때까지 기다린다. |
| `published: true` 또는 `reason: unchanged` | 게시된 커밋 `commitSha`를 기록하고 진행한다. `unchanged`는 이미 같은 자료가 있다는 뜻이다. |
| 변경 파일이 전부 위 경로 필터의 실행 제외 대상 | 제외 근거를 기록하고 진행한다. 실행 목록이 비어 있다는 사실만으로 제외를 판정하지 않는다. |
| `devel-advanced` 또는 준비 단계의 `A newer devel commit exists` 알림 | 이전 자료가 게시되지 않은 사유를 기록한다. 최신 `upstream/devel`을 가져와 새 SHA의 갱신 여부를 같은 기준으로 확인한 후 진행한다. |
| 실패·취소, 예상 밖의 실행 누락·`skipped`, `metrics-advanced` 등 | push와 병합을 보류한다. 수집 결과와 단계별 로그에서 원인을 확인하고 기록한 뒤 처리한다. |

진행 조건을 충족한 `devel` 커밋을 `checked_sha`로 기록한다. 후속 문서 반영 직전 원격
`devel`이 그사이 바뀌었다면 새 SHA에 대해 다시 확인한다. 게시가 생략됐다는 이유로 검증 CI를 다시 실행하지 않는다.
[후속 처리 순서](pr_review/post_merge.md#7-필수-실행-순서)에 따라 실행 링크와 판정 근거를 남긴다.

## 프런트엔드 WASM Cargo 캐시

`devel` 또는 `main`에서 일반 회귀 CI를 수동 실행하면 최적화 WASM 빌드와 프런트엔드
검사가 성공한 뒤 해당 브랜치의 Cargo 캐시를 채운다. 예를 들어 `gh workflow run ci.yml
--ref devel`을 사용한다. 저장 키는 빌드 전에 복원 단계가 계산한 기본 키를 사용한다.
같은 키가 이미 있으면 저장을 생략한다. Cargo 의존성 캐시 복원은 제품 cache 적중과 구분한다.

### 표준 WASM·Native CLI 제품 재사용 (#10712)

PR의 Frontend Canvas와 Render Diff는 표준 release WASM 빌드 입력 키가 같은 경우 검증된 제품을 복원한다.
키에는 컴파일에 관련된 Git tree, 도구 버전과 runner image 및 빌드 설정을 포함한다.
Studio와 review·오늘할일·계획 경로는 빌드 키에서 제외하되 최종 Cargo dep-info에서 참조되면
제품 등록을 생략한다. 내장 매뉴얼·그림·글꼴 등 빌드 자산은 포함한다.
캐시 쓰기는 `devel`/`main`의 수동 실행에만 허용하며 PR은 정확한 키로 읽는다. 캐시 receipt와
파일 해시를 검사하고 불일치하면 정식 빌드를 실행한다. 같은 PR의 CI에서 새 표준 WASM을
빌드하면 Render Diff는 실제 합성 checkout SHA와 생산 run/attempt/PR, archive 및 package 해시를
확인한 뒤 사용한다. 제한 시간 내에 공유 산출물을 확보하지 못하면 자체 빌드한다.
캐시나 공유 산출물의 적중은 기존 Canvas·Native direct PDF·CanvasKit readiness·Frontend E2E
검사를 생략하는 조건이 아니다. 생산·소비 SHA를 build receipt에 기록한다.

기존 수동 비용 비교는 새 빌드로 유지한다. 신뢰 branch의 수동 standard Render Diff가 성공하면
제품 cache를 채운다. 동일 입력의 warm-cache 측정은 `gh workflow run render-diff.yml --ref devel -f reuse-builds=true`로
명시한다. Rust 입력 또는 runner 환경이 변경되면 새 키로 다시 빌드한다.
이 제품 cache는 배포의 exact-source standard release 계약에 적용하지 않는다.

Render Diff는 프런트엔드의 빌드와 겹치도록 Node.js·Studio 의존성과 고정 Chromium을 먼저 준비한다.
설치 Chrome의 글꼴 검사와 공개 보호 문서 측정이 끝난 뒤에만 고정 Chromium 경로를 적용한다.
공유 제품을 기다릴 수 있는 시간은 45분에서 이미 사용한 시간과 자체 빌드·검사용 20분을 뺀 값이다.
생산 작업을 찾거나 빌드 시작을 기다리는 시간은 최대 12분이다. 실제 빌드가 진행 중이거나 성공 후
업로드를 기다리는 경우에만 남은 예산까지 연장한다. 실패·취소·생략·검증 오류·시간 초과 시에는
기존 표준 빌드로 돌아간다. `Build WASM package`의 대기 예산·상태와
`verified same-pr-ci-artifact reuse` 로그를 확인한다. 작업 이름이나 대기 시간만으로 재사용을 판정하지 않는다.

## Archive 분산과 로컬 실행 (#8267)

기본 Rust CI의 A(lib)는 빌드 checkout에서 라이브러리 테스트를 직접 실행한다.
A의 후속 required check는 별도 checkout 없이 예상 runnable 수와 실제 실행 수를 대조하고
`shard-count-a-1`을 게시한다. A 테스트가 실패하면 빌드와 테스트가 있는 job을 함께 재실행한다.
B/C/D/E(integration)는 고정 duration policy와 현재 source manifest로 대상을 배정하고,
그룹별 archive를 별도 worker에서 실행한다. 전체 집계는 다섯 그룹의 예상·실제 실행 수를 각각 대조한다. Worker timeout은 60분이고,
archive builder는 checkout·setup 시간을 포함해 `release-test:60`·`release:60`분을 사용한다.
Lint·Proptest는 45분, Frontend package는 60분이다. PR #8548에서 관측한 checkout 8–24분과
후속 검사가 기존 20·30분 job 상한에 함께 계상되는 문제를 반영한 유한 상한이며,
Cargo profile·검사 명령·assertion·required check는 그대로 유지한다. 정상 소요시간 목표는 아니다.

로컬 전체 검증은 기존 `cargo nextest run --cargo-profile release-test --target-dir target/pr-review
--tests --test-threads 12 --no-fail-fast`를 그대로 사용한다. 분할 자체를 재현할 때만
`node scripts/rust-test-suite-manifest.mjs --prepare` 이후 Cargo metadata를
`scripts/select-nextest-archive-targets.mjs --group integration-e --policy <policy.json>
--manifest tests/suites/manifest.json`에 전달한다. B/C/D도 같은 방식이다.
Duration 갱신기는 새 B/C/D/E 네 실측을 소비하며, 이전 B/C/D 세 실측은 trusted Jobs API에
E caller가 없는 과거 실행임을 확인한 경우에만 구 layout으로 읽는다. 새 layout에서 E 누락은 실패다.

루트 `AGENTS.md`·`CLAUDE.md`·`README.md`·`README_EN.md`만 added/modified한 PR은
다섯 workflow의 review-only fast-pass와 trusted policy가 같은 규칙을 사용한다.
코드·workflow와 함께 변경하거나 rename·삭제하면 이
루트 문서 허용 항목으로 우회할 수 없다. [정확한 허용 범위](pr_review/review_only_fast_pass.md)를 따른다.

### 프런트엔드 WASM 코드 생성과 Archive B~E (#9911)

일반 회귀 CI와 Render Diff는 표준 release WASM을 빌드할 때 rhwp 패키지에만
`profile.release.package.rhwp.codegen-units=16`을 적용한다. 의존성의 컴파일 설정, crate 유형,
LTO와 wasm-opt를 유지한다. 분할 설정은 WASM 제품 키와 빌드 기록에서 함께 확인한다.
release-grade·태그·배포·개발용·cdylib 전용 빌드에는 이 설정을 적용하지 않는다.

Archive B~E의 release-test 빌드는 선택한 통합 대상과 rhwp-cli 실행 파일을 같은 Cargo 명령에 넘긴다.
기존 nextest 목록·실행과 CLI 검증은 유지한다. CLI 컴파일이 앞 단계로 옮겨 가므로 빌드와 실행의
합계, nextest 자체 시간, 체크아웃과 전체 작업 시간을 나누어 비교한다. 빌드 단계의
`archive_cli_and_tests`와 Native의 `native_skia_build` 로그에는 각각 동시 빌드의 경과 시간과
사용자·시스템 CPU 시간을 초 단위로 기록한다. 러너의 CPU 모델은 확인할 수 있을 때 함께 남긴다.
공유 의존성 캐시는 기존처럼 신뢰된 수동 실행에서 B만 저장한다.

### CodeQL PR 체크아웃 (#9911)

PR의 Rust 분석 작업은 `mydocs/pr/assets/` 아래 리뷰용 PNG 파일만 체크아웃에서 제외한다.
체크아웃 직후 Git 인덱스에서 다른 경로가 제외됐으면 분석 전에 실패한다.
이름이 `.png`로 끝나는 디렉터리 아래의 소스와 다른 경로의 PNG는 유지한다. 다른 언어와
예약·수동 분석은 전체 파일을 받는다. 언어 선택과 쿼리, Rust 추출 설정, 분석 결과 게시 조건은
동일하다. 변경 전후에 체크아웃과 분석 시간을 나눠 보고 쿼리·추출 기록·경고를 대조한다.

## 1. 목적과 범위

GitHub 운영은 제품 소스 개발과 같은 저장소에서 이뤄지지만 실패 형태와 검증 방법이 다르다. 작은
`paths-ignore` 변경을 renderer 변경처럼 전체 Cargo·WASM·시각 검증에 태우는 것도 비효율이고, 반대로
required check나 권한 변경을 단순 YAML 수정으로 취급하는 것도 위험하다. 이 매뉴얼은 두 오류를 피하기
위해 **변경이 영향을 주는 운영 표면만 검증한다**.

이 문서가 다루는 범위는 다음과 같다.

- Actions workflow의 event, path filter, job, permission, concurrency, cache, artifact
- branch protection, ruleset, required check, 기본 브랜치와 merge 설정
- repository·environment의 Actions 권한, secret·variable의 이름과 배선
- workflow 실행·취소·재실행·활성화·비활성화와 적용 후 관찰
- Issue·PR·label·milestone 등 저장소 운영 metadata
- GitHub Pages, Release, package publish로 넘어가는 운영 경계
- Git LFS, Actions cache, runner와 사용량 장애의 조사·복구

소스 코드의 동작, parser·renderer 설계, 제품 API는 이 문서의 범위가 아니다. workflow가 실행하는
빌드 명령이나 테스트 범위를 바꾸는 경우에만 해당 제품 영역의 검증 절차를 추가한다.

## 2. 권위와 공통 원칙

### 2.1 권위의 경계

| 판단 대상 | 권위 |
| --- | --- |
| GitHub 운영 변경의 분류·검증·적용·관찰·복구 | 이 문서 |
| branch·commit·일반 이슈 작업 흐름 | [문서와 Git 워크플로우](codex/docs_and_git_workflow.md) |
| PR review·merge·후속 처리 | [PR 리뷰·통합 워크플로우](pr_review_workflow.md)과 선택된 자식 가이드 |
| 변경 범위별 제품 로컬 검증 | [로컬 사전 검증 4.3](pr_review/local_validation.md#43-변경-범위별-기본-검증) |
| release·npm·확장·Pages 배포 | [배포 가이드](publish_guide.md) |
| 현재 workflow의 실제 trigger·job·permission | `.github/workflows/*.yml`과 `.github/actions/` |
| 과거 운영 결정의 배경 | `mydocs/tech/`, `mydocs/report/`, historical memory |

과거 결정 기록은 현재 상태를 자동으로 보증하지 않는다. 운영 전에 저장소 파일과 GitHub live metadata를
다시 읽고, 관찰 시각과 대상 SHA를 기록한다.

### 2.2 기본 원칙

1. **메인테이너가 운영 판단을 소유한다.** comment, push, PR 생성, ready 전환, merge, close뿐 아니라
   workflow 취소·재실행·비활성화, cache 삭제, ruleset·permission·secret 변경도 명시 승인 뒤 수행한다.
2. **읽기와 변경을 분리한다.** 현황 조회는 먼저 수행할 수 있지만 조회 결과를 변경 승인으로 해석하지 않는다.
3. **GitHub 변경은 로컬 `gh`를 사용한다.** connector와 로컬 Git·SSH 인증은 별개다. mutation은 인증된
   `gh`로 수행하고, 고수준 명령이 막히면 정확한 REST endpoint를 `gh api`로 호출한 뒤 재조회한다.
4. **비례 검증을 한다.** trigger만 바꿨으면 trigger 계약을, job 명령을 바꿨으면 그 명령을, 배포를
   바꿨으면 배포 계약을 검증한다. 영향 없는 Cargo·WASM·브라우저 검증을 의례적으로 추가하지 않는다.
5. **불확실하면 실행 범위는 넓게, 권한은 좁게 닫는다.** 분류 실패가 검증 생략으로 열리거나 권한 실패가
   write 확대의 근거가 되어서는 안 된다.
6. **secret 값은 관찰·기록하지 않는다.** 이름, 존재 여부, environment 배선만 확인한다. 로그·PR·문서에
   token, 인증 URL, 2FA·recovery code를 넣지 않는다.
7. **적용과 완료를 구분한다.** merge나 설정 변경은 적용일 뿐이다. 예상 event에서 기대한 run 또는
   no-run, required check, 비용·시간, 부작용과 rollback 가능성을 확인해야 완료다.

### 2.3 이슈 폼·자유 형식 보고서의 자동 라벨링 (#7447)

`.github/ISSUE_TEMPLATE/`의 4개 폼은 사용 경로를 수집한다.
`.github/workflows/issue-form-labels.yml`은 `issues.opened`와 본문·제목이 바뀐 `issues.edited`에서
Studio → `rhwp-studio`, CLI → `cli`, 브라우저 확장 → `browser-extension`,
라이브러리/API → `api`, MCP → `mcp`를 추가한다. 기존 완전한 폼의 기본 유형 라벨은 폼이
담당한다. `Studio — 설명`, `CLI(native)`처럼 알려진 선택값 뒤에 설명을 붙인 경우도 단일
사용 경로가 명확하면 처리한다. 복수 경로, 중복 필드, 여러 폼의 필수 필드가 섞이면 보류한다.

자유 형식·GitHub API 등록 이슈에는 다음의 제한된 근거를 추가로 사용한다.

- 제목에 명시한 Studio·CLI·브라우저 확장·API·MCP 또는 본문에 명시한
  `rhwp-studio/`, `rhwp-chrome/`, `rhwp-firefox/`, `@rhwp/core`, `@rhwp/editor` 경로다.
  여러 경로가 충돌하면 사용 경로만 보류한다. GitHub API로 등록했다는 사실은 `api` 근거가 아니다.
  Visual Studio·Visual Studio Code·Android Studio라는 다른 IDE 이름은 Studio 근거에서 제외하되,
  별도의 `[studio]` 표시나 `rhwp-studio/` 경로가 있으면 독립적인 근거로 사용한다.
- 제목 선두의 `[Bug]`·`bug:`, `[Feature]`·`enhancement:`, `[Docs]`, `[Test]` 같은
  명시적 유형을 각각 `bug`, `enhancement`, `documentation`, `test`로 대응한다.
  같은 뜻의 한국어 표시도 지원한다. 서로 다른 유형 표시가 겹치면 유형 분류를 보류한다.
  `[API]` 제목의 `API가 없다`와 본문의 별도 `제안하는 API입니다` 문장이 함께 있으면
  미지원 API 제안으로 보고 `enhancement`를 선택한다. 저장 언급만으로 직렬화 결함을 추정하지 않는다.
- 명확한 bug·enhancement 제목에서 글꼴·폰트·font를 명시하면 `font`, 조판·렌더링·rendering을
  명시하면 `rendering`을 추가할 수 있다. 일반 본문 단어, OS, 문서 형식, 샘플 출처·생성 도구,
  재현되지 않은 결함은 추정 분류하지 않는다. 명시적 유형이 없는 테스트·샘플 조사는 수동으로 남긴다.
- 기존 사용 경로·유형 결정과 다른 자유 형식 추론은 보류한다. 완전한 폼의 명시적인 사용 경로
  변경은 종전대로 추가 전용이다. 알 수 없는 폼 선택값을 제목·본문의 다른 언급으로 덮어쓰지 않는다.
  완전한 폼의 미지원·복수 사용 경로와 중복·혼합 폼 구조는 유형·영역 추론도 수행하지 않는다.
  불완전한 폼은 사용 경로를 보류하되 제목에 독립적으로 명시한 유형·영역은 분류할 수 있다.

- **추가 전용**이다. Studio → CLI로 응답을 바꿔도 기존 Studio 라벨은 남는다.
  기존 라벨의 소유자를 추정해 삭제하지 않으며 잘못된 분류는 메인터너가 수동 정리한다.
- 이슈 이벤트 이력에 제거된 기록이 있는 라벨은 재실행·응답 수정으로도 다시 붙이지 않는다.
  다시 필요하면 메인터너가 직접 추가한다. 자동화별 소유권 기록이나 자동 댓글은 만들지 않는다.
- 최신 제목·본문·라벨과 전체 제거 이력을 읽으며, 허용된 라벨이 저장소에 없으면 해당 라벨을
  경고하고 건너뛴다. 독립적으로 판단된 다른 라벨은 처리할 수 있으며 새 라벨은 생성하지 않는다.
- GitHub 응답은 수정 가능한 Markdown이므로 폼 출처 인증으로 취급하지 않는다. 알려진 폼의
  제목 구조를 복사한 본문도 같은 입력으로 처리되지만 부여 가능한 라벨은 위 11개로 제한된다.
- 코드 블록·인용·HTML 주석·URL은 근거에서 제외한다. 제목·본문을 실행하거나 로그에 출력하지 않는다.
  `ambiguous-form`, `ambiguous-surface`, `ambiguous-kind`, `unknown-form-surface`, `incomplete-form`,
  `no-surface-evidence`, `no-kind-evidence`, `existing-surface-decision`, `existing-kind-decision`,
  `already-present`, `previously-removed`, `missing-repository-label`, `snapshot-changed`,
  `not-open-issue`, `unsupported-event` 사유를 Actions 로그에 남긴다. 댓글은 생성하지 않는다.
  checkout 없이 SHA 고정 github-script와
  `issues: write`만 사용하며 이슈별로 실행을 직렬화한다. 쓰기 직전 상태를 재확인하지만
  GitHub API의 읽기와 라벨 추가는 원자적 연산이 아니므로 동시 편집을 완전히 잠그지는 않는다.

로컬 검증은 `node --test scripts/tests/issue-form-labels.test.mjs`와 YAML 파싱·actionlint로 한다.
CI에서는 기존 Lint job의 `Validate workflow contracts` 단계가 같은 테스트를 실행한다.
폼과 `issues` workflow는 기본 브랜치에서 활성화되므로 `devel` 병합과 `main` 적용을 구분한다.
적용 후 실제 폼 표시, 폼·자유 형식 이슈 생성과 본문·제목 수정의 라벨 추가, 기존/제거 라벨 보존과
모호한 Blank issue의 보류 사유를 확인한다. 과거 이슈의 일괄 라벨링은 이 workflow의 실행 범위가 아니다.
보안 신고는 기존 GitHub 보안 신고 경로를 유지하고, 사용법 질문은 config의 Discussions 링크로 안내한다.

되돌릴 때는 해당 폼·workflow 변경을 revert한다. 이미 부여한 라벨을 일괄 삭제하지 않는다.

## 3. 운영 변경 분류와 처리 경로

| 등급 | 예 | 기본 처리와 검증 |
| --- | --- | --- |
| O0 관찰 | workflow·run·권한·required check 조회 | 읽기 전용 조회, 시각·SHA·URL 기록. 원격 승인 불필요 |
| O1 metadata | label, milestone, assignee, Issue·PR metadata | 정확한 대상과 전후 snapshot, 명시 승인, mutation 뒤 재조회 |
| O2 라우팅·비용 | trigger, path filter, concurrency, timeout, cache·artifact 보존 | 운영 단축 경로, YAML·정책 테스트, required check 영향, 예상 run/no-run 검증 |
| O3 실행·보안 계약 | job command, matrix, action, permission, CodeQL, privileged event | 관련 job 로컬 검증, fork 신뢰 경계, 최소 권한, 최신 PR head Actions 결과 |
| O4 배포·복구 | branch protection, ruleset, secret·environment, runner, Release, publish, workflow disable | 별도 명시 승인, 전후 snapshot, 복구 명령, 필요 시 배포 가이드와 실제 산출물 확인 |

한 변경이 여러 등급에 걸리면 가장 높은 등급을 적용하되, 무관한 제품 검증까지 자동으로 승격하지 않는다.
예를 들어 `paths-ignore`와 `permissions`를 함께 바꾸면 O3이지만 renderer 회귀가 필요한 것은 아니다.

### 3.1 운영 단축 경로

O1 또는 O2 변경이 다음 조건을 모두 만족하면 일반 소스 구현의 단계별 보고서 묶음을 만들지 않고 하나의
운영 변경 기록으로 처리할 수 있다.

- 제품 소스·테스트·package lock·공개 API를 바꾸지 않는다.
- secret 값, branch protection, release·publish, runner 등록·삭제를 바꾸지 않는다.
- 변경과 rollback diff가 작고 결정적이다.
- 기존 Issue 또는 메인테이너의 명시 지시가 작업 근거다.
- 적용 전 관찰값, 검증 명령, 적용 후 기대값, rollback 조건을 한 기록에서 확인할 수 있다.

운영 변경 기록은 작은 작업이면 commit·PR 본문에, 여러 단계이거나 장기간 관찰해야 하면 Issue와
`mydocs/working/` 문서에 둔다. 별도 수행·구현·단계·최종 문서를 형식적으로 모두 생성하지 않는다.
다만 remote push와 PR 생성·merge 승인 게이트는 생략하지 않는다. O3·O4 또는 범위가 커진 O2는 일반
Issue·계획 절차로 전환한다.

## 4. 작업 전 live baseline

### 4.1 인증과 저장소 권한

```bash
gh auth status --hostname github.com
gh repo view edwardkim/rhwp \
  --json nameWithOwner,defaultBranchRef,isPrivate,viewerPermission
git remote -v
git status --short --branch
git rev-parse HEAD
```

`viewerPermission`, 로컬 `gh` 인증, Git remote의 fetch/push 가능 여부와 protected branch 우회 가능성은
서로 다른 사실이다. 하나의 성공으로 다른 권한까지 추정하지 않는다.

### 4.2 workflow와 최근 실행

```bash
gh workflow list --repo edwardkim/rhwp --all
gh run list --repo edwardkim/rhwp --limit 30
gh run view <run-id> --repo edwardkim/rhwp \
  --json databaseId,name,event,headBranch,headSha,status,conclusion,url,jobs
```

workflow 파일의 목록과 trigger는 바뀔 수 있으므로 문서에 적힌 개수보다 live 목록과
`.github/workflows/`를 우선한다. run을 비교할 때는 workflow 이름만 보지 말고 `event`, `headSha`,
`headBranch`, job과 step의 실제 실행·skip 여부를 함께 확인한다.

### 4.3 branch protection과 Actions 설정

```bash
gh api repos/edwardkim/rhwp/branches/devel \
  --jq '{name,protected,required_status_checks:.protection.required_status_checks}'
gh api repos/edwardkim/rhwp/rulesets
gh api repos/edwardkim/rhwp/actions/permissions
gh api repos/edwardkim/rhwp/actions/permissions/workflow
gh secret list --repo edwardkim/rhwp
gh variable list --repo edwardkim/rhwp
```

상세 protection endpoint가 권한에 따라 404를 반환할 수 있다. 이때 보호가 없다고 결론 내리지 말고 branch
metadata와 ruleset 조회 결과를 함께 남긴다. secret은 목록과 갱신 시각까지만 확인하고 값을 조회·출력하지
않는다.

### 4.4 baseline 기록 최소 항목

- 관찰 시각과 인증 계정
- 저장소, branch, 기준 SHA
- 변경 대상 workflow·설정과 현재 값
- 관련 required check 이름
- 최근 정상·비정상 run URL과 head SHA
- 예상되는 mutation과 정확한 rollback

## 5. 표준 운영 수명주기

### 5.1 접수와 분류

1. 증상 또는 운영 목표를 한 문장으로 고정한다.
2. O0~O4 등급과 영향을 받는 workflow·설정·branch를 정한다.
3. 제품 소스 변경과 운영 변경이 섞였으면 commit과 검증 근거를 분리할 수 있는지 판단한다.
4. 같은 증상의 Issue·PR·운영 기록을 검색한다.

### 5.2 영향 분석

다음 질문에 답하지 못하면 아직 수정 단계가 아니다.

- 어떤 event에서 시작하거나 시작하지 않아야 하는가?
- 어떤 파일 상태(add/modify/delete/rename)와 경로 조합이 대상인가?
- required check의 이름과 생성 주체가 유지되는가?
- fork PR 또는 신뢰하지 않는 head의 코드를 write token과 함께 실행하는가?
- cache, artifact, runner-minute, 배포 또는 외부 저장소에 어떤 비용·부작용이 생기는가?
- 실패하면 어떤 명령 또는 revert로 원상복구하는가?

### 5.3 변경과 로컬 검증

일반 변경은 최신 `upstream/devel` 기반 작업 branch에서 수행한다. workflow와 함께 그 계약을 고정하는
테스트가 있으면 같은 변경에서 갱신한다. 주석만으로 정책을 보증하지 않는다.

### 5.3.1 CI 테스트 호출 추가 기준

테스트를 추가하거나 고칠 때는 기존 실행 경로를 우선 사용한다. `.github/workflows/ci.yml`에
불필요한 개별 테스트 호출·전용 step·중복 job을 추가하지 않는다.

1. 현재 `upstream/devel`을 fetch하고 기준 SHA의 workflow에서 실제 호출을 확인한다.
   체리픽 검토에서는 커밋별 추가·삭제와 최종 base 대비 차이를 함께 확인한다. 앞선 PR 커밋이
   추가한 호출을 후속 커밋이 되돌린 일을 기존 devel 검사의 삭제로 설명하지 않는다.
2. 기존 자동 수집·생성 suite·논리 테스트 선택기와 필요한 feature/OS의 실행 경로를 확인한다.
   기본 회귀가 이미 수집하는 case나 기존 Native 통합 검사에 포함된 검사는 그 경로로 실행한다.
   Native 전용 검사를 default feature에서 수집했다는 사실만으로 실행됐다고 판단하지 않는다.
3. 테스트 본체와 연결을 먼저 개선하고, 실제 test 목록·건수·결과로 새 검사의 실행을 확인한다.
   0건 실행·전부 skip을 통과 근거로 쓰거나, 실패를 없애기 위해 workflow 호출·필터·검사를
   제거하지 않는다. 기대값 보정에는 해당 검사의 독립 근거와 검증 절차를 적용한다.
4. 기존 경로에서 실행되지 않는 검사가 실제로 확인된 경우에만 필요한 최소 CI 호출을 추가한다.
   누락된 검사·feature/OS, 기존 경로로 해결할 수 없는 이유, 추가 뒤 실행 건수와 중복·비용을
   기존 PR 기록에 남긴다. 새 검사를 만들었다는 이유만으로 CI 호출도 추가하지 않는다.
5. 필요한 job command 변경에는 O3 검증과 fork 신뢰 경계를 적용한다. 기존 필수 검증 범위는
   유지하며, 같은 검사를 여러 진입점에서 반복 실행하는 배선을 피한다.

### 5.4 적용 승인

push 전에는 최신 base와 현재 head, diff, 로컬 검증, rollback을 보고한다. 메인테이너의 승인 뒤 push하고,
PR 생성은 별도 승인을 받는다. GitHub 설정을 직접 바꾸는 O1·O4 작업은 실행할 정확한 `gh` 명령과 대상을
먼저 제시한다.

### 5.5 적용 후 관찰

1. mutation 직후 동일 endpoint를 재조회한다.
2. 예상 event에서 workflow가 실행되거나 억제되는지 확인한다.
3. 실행됐다면 job과 step이 의도대로 run·skip됐는지 확인한다.
4. required check가 최신 head에 생성되고 완료되는지 확인한다.
5. runner-minute, cache, artifact, 배포 같은 지연 부작용은 정한 관찰 창까지 확인한다.
6. 기대와 다르면 완료로 기록하지 않고 rollback 또는 후속 수정으로 전환한다.

## 6. 변경 유형별 검증 매트릭스

| 변경 | 필수 검증 | 제품 전체 빌드가 필요한 조건 |
| --- | --- | --- |
| 운영 문서만 | `git diff --check`, 링크·metadata 검사 | 없음 |
| event·branch·path filter | YAML 구조, mirror/policy test, 변경 파일 조합 표, required check live 조회 | job 명령·제품 파일을 함께 바꾼 경우만 |
| concurrency·cancel·timeout | event별 group key, stale/new head 경쟁, cancel 대상, timeout 실패 표현 | 실행 명령도 바뀐 경우만 |
| cache | restore/save event, key·path, 신뢰 경계, quota·dry-run, 적용 뒤 hit/save 로그 | cache 대상 빌드가 실제로 복원 가능한지 바꾼 경우 |
| artifact | 생성자·소비자 연결, 이름·retention·크기, 민감정보·저작권 자산 포함 여부 | artifact 자체가 제품 산출물일 때 해당 build |
| job command·matrix | 해당 command의 로컬 실행, matrix 누락·중복, 최신 Actions 결과 | 영향받는 parser/renderer/Studio/package 범위만 |
| action·permission | commit SHA pin, 최소 `permissions`, fork·privileged event 경계 | action이 제품 build 방식을 바꾼 경우 |
| CodeQL | language 선택, no-op/full fallback, `security-events` 권한, 실제 Analyze step | build-mode·생성 코드가 바뀐 언어만 |
| branch protection·ruleset | 전후 JSON, required context 생성 여부, admin/bypass 영향, rollback | 없음 |
| secret·environment | 이름·배선·reviewer gate·OIDC, 로그 비노출 | 실제 publish 검증은 배포 가이드 승인 범위에서만 |
| release·publish·Pages | [배포 가이드](publish_guide.md)의 대상별 gate와 실제 공개 결과 | 배포 대상 전체 |

`.github/workflows/` 변경이라는 이유만으로 Cargo·WASM·Studio 전체를 실행하지 않는다. 반대로 YAML이
파싱된다는 이유만으로 event, required check, 권한과 실제 run 검증을 생략하지 않는다.

## 7. Actions trigger와 경로 필터 운영

### 7.1 `push`와 `pull_request`를 분리한다

같은 경로라도 두 event의 책임이 다르다.

- PR은 merge 전에 변경을 검증하고 protected branch의 required check를 발행한다.
- protected branch push는 merge 뒤 cache 갱신, 배포, 후속 자동화처럼 신뢰 branch의 책임을 수행한다.
- PR에서 workflow를 `paths-ignore`로 완전히 건너뛰면 required check가 생성되지 않아 merge가 pending에
  머물 수 있다. 필요한 경우 workflow는 시작하되 preflight와 aggregate만 성공시키는 fast-pass를 쓴다.
- push에서 검증이 끝난 reference-only 변경을 다시 full lane으로 실행할 이유가 없다면 event filter에서
  억제한다. PR 설정을 그대로 복사하지 않는다.

Draft PR의 자동 검증은 job 조건에서 생략한다. Draft에서 Ready for review로 전환하면 같은 커밋도
`ready_for_review` 이벤트로 검증한다. 다시 Draft로 전환하면 `converted_to_draft` 이벤트가 같은 PR의
동시 실행 그룹에서 진행 중인 검증을 취소한다. Draft의 생략된 집계는 `Draft Build & Test`로 표시해
필수 검사 `Build & Test`와 구분한다. CI Impact Policy는 live PR의 Draft 상태를 확인한 뒤 판정하며,
기본 브랜치에 변경이 반영되면 이 조건이 활성화된다.

`Skill router gate`는 같은 PR의 문서 전용 trailing commit에서 실제 스킬 검사가 성공한
코드 head의 실행을 재사용할 수 있다. 새 head의 check에 후보 SHA·run ID·attempt를 기록하고
checkout과 Python 검사를 생략한다. 스킬·라우터 등 코드가 바뀌거나 재사용 근거가 부족하면
전체 검사를 실행한다. Draft에서는 job을 생략해 `Draft Skill router gate`로 표시하며,
수동 실행은 전체 검사를 수행한다.

### 7.2 `paths-ignore` 의미

`paths-ignore`는 변경 파일이 **모두** ignore pattern에 맞을 때만 workflow를 억제한다. 한 commit에
ignore되지 않은 파일 하나가 섞이면 workflow 전체가 시작된다. 또한 pattern만으로 add와 modify/delete를
구분할 수 없다. 파일 상태별 정책이 다르면 event filter가 아니라 신뢰할 수 있는 preflight에서 diff를
분류한다.

경로 필터를 바꿀 때는 최소한 다음 조합을 표와 테스트로 확인한다.

- 대상 경로 파일만 있는 commit
- 대상 경로 여러 개가 섞인 commit
- 대상 경로와 source가 섞인 commit
- 루트 파일과 중첩 경로
- add, modify, delete, rename
- `push`, 내부 PR, fork PR, `workflow_dispatch`

저장소 루트 `docs/`는 문서 저장 경로로 사용하지 않는다. 새 루트 `docs/**`가 생기면 일반 문서
fast-pass로 숨기지 않고 CI 영향 분류가 fail-closed 해야 한다. 기술 문서는 `mydocs/tech/`에 둔다.
다만 `mydocs/tech/text-ir-v2.md`와 `mydocs/tech/canvaskit-parity-implementation.md`는 Render Diff가
직접 소비하는 계약이므로 일반 `mydocs/**` review-only fast-pass에서 제외한다.

### 7.3 reference-only 자산

현재 반복적으로 대형 참조 자료가 들어오는 경로는 `samples/**`, `pdf/**`다.
운영 정책은 다음처럼 분리한다.

- protected branch push는 변경 경로와 무관하게 검증 CI와 CodeQL을 다시 실행하지 않는다.
- PR에서는 새 참조 자산만 있는 변경을 review-only fast-pass로 판정할 수 있다.
- 기존 sample·PDF의 수정·삭제·rename은 데이터 회귀 의미가 있을 수 있으므로 PR에서 자동 fast-pass로
  확장하지 않는다.
- reference 자산과 source가 섞이면 source 영향축을 실행한다.
- LFS pointer와 실제 객체를 구분하고, quota·smudge 실패를 파일 수정으로 오인해 재커밋하지 않는다.

이 목록을 workflow, classifier, policy test에 중복 유지해야 한다면 mirror test로 불일치를 실패시킨다.
매뉴얼의 경로 이름만 바꾸고 구현을 바꾸지 않았거나 그 반대인 상태를 완료로 취급하지 않는다.

### 7.4 현재 정책 코드와 집중 검증

CI 영향 분류와 trigger mirror는 다음 파일에 있다.

- `scripts/ci-impact-classifier.cjs`
- `scripts/ci-impact-policy.cjs`
- `scripts/tests/ci-impact-classifier.test.cjs`
- `scripts/tests/ci-impact-policy.test.cjs`
- `scripts/tests/test_ci_impact_workflow.py`
- `scripts/tests/test_codeql_workflow.py`
- `scripts/tests/test_review_only_fast_pass_workflows.py`

관련 파일을 바꾼 경우 실제 존재하는 테스트만 선택해 실행하고, 변경 기록에 명령과 결과를 적는다. 경로
필터 변경에는 적어도 classifier·policy의 Node test와 해당 CI·CodeQL workflow Python test를 포함한다.

### 7.4.1 frontend Canvas와 Native PDF 검증의 분리 (#9097)

`frontend_canvas_required`는 알려진 Studio 화면 소스와 직접 Canvas 글꼴 회귀를 선택한다.
이 축이 켜지면 Frontend package gates에서 standard release + wasm-opt WASM을 한 번 만들고
기존 package 검사와 Canvas 검사에 재사용한다. 개발용 WASM 빌드는 같은 job에서 실행하지 않는다.

`scripts/frontend-canvas-gates.mjs`는 빌드 manifest의 최적화·모드·JS/WASM hash를 확인하고,
실제 브라우저 초기화 응답을 같은 hash와 대조한다. #9077의 실제 setter/원시 setter 대조,
기존 legacy/layer Canvas 비교와 선택 CanvasKit readiness를 실행한다. Native CLI·PDF를 빌드하거나
내보내지 않는다. 기존 browser baseline 실행기의 `readiness-only` 선택 계약을 사용한다.

`render_required`는 기존 전체 Render Diff를 계속 선택한다. Rust renderer·WASM/글꼴 입력·PDF,
Studio 공개 자원·package/build 설정·알 수 없는 경로는 해당 전체 축을 유지하며,
frontend Canvas와 혼합되면 필요한 두 축을 합친다. 분류 실패·누락은 full lane으로 닫는다.
일반 command·unit 변경의 기존 선택 경로는 유지한다. 모든 `.ts` 변경의 시각 검사를 끄는 규칙은 아니다.

정책 v9는 `fc` 축을 status에 포함한다. Canvas 축을 선택한 CI는 최적화 빌드와 실제 브라우저
step이 각각 completed/success여야 하며, package job의 success만으로 대체하지 않는다.
review-only 재사용에서는 검증한 code candidate와 실행 신원을 확인하는 기존 계약을 유지한다.
처음 정책을 바꾸는 PR은 trusted base의 기존 분류에 따라 Full CI가 실행될 수 있다.
그 실행 시간을 frontend-only 선택 실행의 개선 실측으로 보고하지 않는다.

#### 7.4.2 프런트엔드 단독 변경의 roundtrip·adapter 검사 (#10503)

저장 단축키 E2E(`rhwp-studio/e2e/save-shortcut-browser-default.test.mjs`)는 Studio 화면 소스처럼
frontend Canvas 축으로 분류한다. Frontend package gates의 기존 최적화 WASM·Vite·실제 브라우저를
공유해 저장 단축키 검사까지 실행한다. 이 경로는 전체 Native PDF Render Diff를 추가하지 않는다.

Proptest와 Adapter preflight는 완전한 PR 변경 파일 목록을 신뢰된 devel base SHA의 분류기에 전달한다.
확인된 프런트엔드 단독 변경에서는 각 Rust worker만 생략하고 기존 check 이름과 preflight를 유지한다.
Rust, WASM API, 렌더링·글꼴·테스트 입력, runner/harness, suite manifest 변경과 알 수 없는 경로,
분류기·파일 목록 확보 실패, 수동 전체 실행은 기존 검사를 유지한다. 변경 파일 수 제한이나 이름 변경도
기존 실패 폐쇄 규칙을 유지하며, PR head의 분류기 코드를 생략 판정에 사용하지 않는다.

#### Render Diff와 Visual Sweep 결과 찾기

Actions 실행의 해당 시도에서 `Canvas visual diff` 작업 요약을 열면 비교 종류, 기존 판정 또는 참고 결과,
실제 비교한 문서·쪽, 근거 파일의 경로와 SHA-256을 확인할 수 있다. 같은 색인은 `render-diff-artifacts`의
`output/render-diff-build/evidence.md`에 포함된다. 요약의 다운로드 링크는 해당 작업이 올린 artifact ID를
가리킨다. Canvas legacy/layer, Direct/compatibility PDF, CanvasKit readiness는 각각 기존 gate 결과를
기록한다. Canvas와 compatibility PDF raster 비교는 참고용이다.

`build.json`의 source SHA는 실제 WASM 빌드에 사용한 checkout을 뜻한다. PR head와 합친 커밋을 빌드하면
두 SHA가 다를 수 있다. `consumption/`에는 브라우저가 받은 WASM 해시, `native-build.txt`에는 Native PDF
CLI의 빌드 소스와 실행 파일 해시가 있다. 이전 artifact는 남아 있는 기록만 표시한다.

ZIP이나 압축을 푼 디렉터리에 같은 색인 명령을 실행할 수 있다. 아래 예는 run `44925877031`의 첫 번째 시도다.

```sh
python3 scripts/render_diff_evidence.py render-diff-artifacts.zip \
  --run-url https://github.com/edwardkim/rhwp/actions/runs/44925877031/attempts/1 \
  --pr-head f0f9fc76b4306aef9571467e1a3453eee6e68ff4 \
  --tested-sha 83835e4daf912fc4af47c69f415a72bf61b6aa94 --json-output evidence.json
```

실제로 실행한 [Print Visual Sweep](verification/visual_sweep_guide.md)의 실루엣 결과를 함께 찾으려면
입력 루트 아래 결과 디렉터리를 `--print-sweep <상대 경로>`로 지정한다. Native와 fresh WASM에 대해
반복 지정할 수 있다. Print 출처가 기록된 완료 manifest와 쪽 목록·raw 일치율이 같은 `silhouette.tsv`가 함께 있어야
두 파일이 표시된다. 기준 PDF의 인쇄 출처와 PR 판정은 Visual Sweep 절차에 따라 확인한다.
색인 명령은 기존 파일만 읽으므로 비교·빌드·캡처를 다시 실행할 필요가 없다.

### 7.5 workflow PR의 후행 review 기록

후속 기록은 [옵션 2: 원 PR 병합 후 별도 기록 PR](pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)로
처리한다. workflow·action·CI 판정 정책을 수정한 원 PR에 문서-only trailing commit을 추가해
전체 CI를 반복하지 않는다. 아래 trusted 재사용 기능의 존재는 이 운영 경로를 바꾸지 않는다.

CI Impact Policy Controller의 감사 대상은 **base가 devel인 PR**이며 advisory로 유지한다.
devel → main을 포함한 main 대상 PR, branch push, tag와 manual 실행은 감사·policy 게시 대상이
아니다. 이 제외는 기존 main·릴리즈 CI나 Workflow promotion preflight를 없애는 정책이 아니다.

workflow·action·CI impact 정책을 바꾼 PR은 PR 전체 변경 목록에 실행 정책 파일이 남으므로, 후행
`mydocs/**` commit만 보고 자체 preflight가 검증을 생략해서는 안 된다. 기본 브랜치의
`CI Impact Policy Controller`가 exact Full candidate, 이후 review-only 계보, current-base merge bridge,
현재 head·base 결합을 독립 검증해 `rfp=1` status를 발행한 same-repository PR만 제한적으로 fast-pass한다.

consumer workflow는 status context 문자열만 신뢰하지 않는다. status의 policy version·current base SHA,
creator, target Action run의 workflow name·path·`pull_request_target` event를 함께 확인한다. 증빙 누락,
API pagination 경계, candidate의 fast-pass 실행, failed·pending run, GHAS CodeQL check 누락, fork, stale base는
전부 Full 실행으로 fallback한다. 상세 허용 범위와 merge bridge 규칙은
[review-only fast-pass](pr_review/review_only_fast_pass.md#a1-ci-실행-정책을-바꾼-pr의-trusted-재사용)를 따른다.

발행 v7과 세 consumer의 지원 버전은 연결 테스트로 함께 검증한다. main 대상 PR은 trusted reuse
조회 자체를 생략하며, devel 대상이라도 중복/누락 필드·다른 base·미지원 버전은 재사용하지 않는다.

`workflow_run`의 branch 필터는 PR base가 아니다. 연결 PR이 하나이고 명확한 비devel 대상이면
job을 skip한다. 빈/복수/불완전 연결은 live PR 신원만 확인한 뒤, 정확한 open devel PR이 아니면
trusted checkout·감사·게시 전에 종료한다. 연결 PR 번호가 있으면 다른 같은-head PR로 대체하지
않는다. 게시 직전에도 live head·base SHA와 repository·branch를 다시 확인한다.
비대상 이벤트의 workflow 기록이나 최소 신원 확인 비용을 실제 정책 감사와 구분한다.

이 controller는 default branch 등록형이다. main에 등록 파일이 있어도 감사 대상이 main이라는 뜻은
아니다. #3790 정상화 및 #6819/#7069의 YAML 변경은 정상 release로 main에 반영된 뒤 활성화된다.
devel 병합만으로 main의 배선까지 갱신되었다고 보고하지 않는다. 배포 전 구버전 controller의 한계는
별도로 기록하며 main 직접 push나 무조건 fast-pass로 우회하지 않는다.

### 7.6 Workflow promotion preflight

`devel`의 workflow 변경을 `main`으로 올리는 유일한 정규 경로는 같은 저장소의
`devel -> main` PR이다. 이 PR에서 CI의 `Workflow promotion preflight`가 두 tree 사이의
`.github/workflows/*.yml`과 `.github/actions/**` 변경을 inventory로 만들고, 후보 exact SHA에
귀속된 Actions run·job·artifact를 검증한다. 일반 PR, fork PR, push에서는 이 job이
skip되어야 하며 기존 required context인 `Build & Test`가 이 경계를 함께 강제한다.

릴리스 PR 전에 먼저 최신 원격과 후보 topology를 확인한다.

```bash
git fetch upstream main devel
base_sha="$(git rev-parse upstream/main)"
candidate_sha="$(git rev-parse upstream/devel)"
git merge-base --is-ancestor "${base_sha}" "${candidate_sha}"
python3 scripts/workflow_promotion_preflight.py inventory \
  --repo . --base-sha "${base_sha}" --candidate-sha "${candidate_sha}" \
  --policy scripts/workflow_promotion_policy.json --format markdown
```

inventory의 executable 항목은 `scripts/workflow_promotion_policy.json`이 지정한 direct,
contracts-only 또는 verify-only 방식으로 **같은 exact `devel` SHA**에서 실행한다. 실행이
완료된 뒤 `devel -> main` PR을 열고 `Workflow promotion preflight`와 `Build & Test`가
모두 성공했는지 확인한다. gate 자체는 다른 workflow를 dispatch하지 않고 `actions: read`,
`contents: read`, `issues: read`로 증적만 수집한다. 수집 결과는
`workflow-promotion-evidence-<run-id>` artifact에 30일간 남는다.

현재 정책의 실행 표면은 다음과 같다. 다음 `gh workflow run`은 원격 run을 생성하는
mutation이므로 메인테이너 승인 뒤에만 실행한다. inventory에 나온 executable 항목만 실행하며,
여기에 없는 신규 workflow는 policy와 동등 adapter를 먼저 추가한다.

| Workflow | 실행 명령 | 필수 경계 |
| --- | --- | --- |
| Adapter inter-diff | `gh workflow run adapter-diff.yml --ref devel` | direct |
| CI | `gh workflow run ci.yml --ref devel -f release_grade=false` | direct |
| CodeQL | `gh workflow run codeql.yml --ref devel` | direct, JavaScript/TypeScript·Python·Rust·Actions 네 분석 job success 필수 |
| Pages | `gh workflow run deploy-pages.yml --ref devel` | verify-only, Deploy job skipped |
| Native host package | `gh workflow run ci.yml --ref devel -f release_grade=false -f native_host_package=true` | direct, 같은 commit의 reusable 호출, 3개 플랫폼 package job·artifact success 필수 |
| Oracle advisory | `gh workflow run oracle-public-advisory.yml --ref devel` | verdict artifact 필수 |
| Proptest roundtrip | `gh workflow run proptest-roundtrip.yml --ref devel` | direct |
| Release Binary | `gh workflow run release-binary.yml --ref devel -f tag=test` | verify-only, Release·외부 publish skipped, 6개 플랫폼·package artifact 필수 |
| Publish All Packages | `gh workflow run npm-publish.yml --ref devel -f publish=false -f publish_extensions=true` | verify-only, 네 외부 채널 skipped, `completed` verdict artifact 필수 |
| Render Diff | `gh workflow run render-diff.yml --ref devel` | direct, artifact 필수 |
| Full Renderer Sweep | `gh workflow run full-renderer-sweep.yml --ref devel -f corpus=representative` | direct, 실제 sweep와 artifact 필수 |
| Fuzz smoke | `gh workflow run fuzz-smoke.yml --ref devel -f max_total_time=60` | direct, parser 6개 matrix job 모두 success |
| Skill router gate | `gh workflow run skill-router-gate.yml --ref devel` | direct |
| Layout anomaly advisory | `gh workflow run layout-anomaly-advisory.yml --ref devel` | 실제 scan의 `completed` verdict 필수; 발견한 조판 이상은 advisory 유지 |
| Install wasm-pack composite | 위 Publish All Packages의 같은 커밋에서 Build WASM 실행 | verify-only, 설치·빌드와 검증 자료 확인, 외부 게시 4종 생략 |
| Cache generation sweep | 위 수동 CI의 Release operations contracts 호출 | contracts-only, 실제 workflow의 정리 스크립트를 모의 API에서 실행해 세대·용량·삭제 보호 조건 검증 |
| Verify release WASM composite | 위 Publish All Packages의 같은 commit 호출 | verify-only, `release-wasm-validation` 및 package·publish verdict artifact 필수 |
| CI Impact Policy Controller | 위 수동 CI의 Release operations contracts 호출 | contracts-only, write 권한 없이 정책·controller·실패 증거 계약 실행 |
| Release operations contracts | 위 `gh workflow run ci.yml --ref devel -f release_grade=false`의 reusable job | contracts-only, issue label·duration refresh·trusted reuse의 실제 스크립트/API 실패 계약 |
| Cancel stale PR runs | 위 수동 CI의 Release operations contracts 호출 | contracts-only, Draft 제외와 취소 결과 확인 계약 실행 |
| Print receipt index | 위 `devel` 수동 CI의 Print receipt index 호출 | direct, 등록된 Print 영수증의 형식·SHA-256 확인 |

[#10828](https://github.com/edwardkim/rhwp/issues/10828)의 Gym 종료를 처음 승격할 때는
`retiredWorkflows`에 등록된 `.github/workflows/gym-release-gate.yml`의 삭제를 확인한다.
삭제 전 SHA-256이 `21e1bacfce2d8f68967c912757c217e9db9eb579d61df30c105d43fb7c3eb2af`인
경우에만 위 수동 CI를 증적으로 쓴다. 같은 후보 SHA에서 `CI preflight`, `Lint (fmt, clippy, WASM check)`,
`Build & Test`가 모두 성공해야 한다. Lint에서 전용 워크플로와 실행 참조가 사라졌는지 확인하고
독립 CLI 성능 비교기의 세 검사 모듈을 실행한다. 삭제한 워크플로를 다시 실행하거나 권한 변경 검증을
면제하지 않는다. 승격 후 `main`과 `devel` 모두에서 파일이 사라지면 이 경로의 전환 정책을 제거할 수 있다.

`build-nextest-archives.yml`과 `run-nextest-archives.yml`은 독립 dispatch 대신 같은 exact SHA의 CI caller run을 증적으로 쓴다. 각각 다섯 archive build/worker job과 CI preflight·Build & Test의 success를 모두 요구한다. metadata workflow 네 개, 캐시 정리와 `release-operations-contracts.yml`도 등록된 CI의 manual caller run을 사용하며, `CI preflight`, `Build & Test`, `release-operations-contracts / Release operations contracts`의 success를 모두 요구한다. 새 adapter를 main에 먼저 등록하지 않아도 같은 commit의 local reusable 호출로 검증할 수 있다. PR/push에서는 이 job을 실행하지 않는다. 원래 label/metrics/status 쓰기 이벤트를 실행하지 않으며, 공유 caller/adapter run에서도 각 변경 파일의 hash·mode·필수 job을 개별 유지한다. contracts-only는 실제 repository metadata 쓰기 성공의 증거와 구분한다. 실행 횟수는 고정 숫자가 아니라 해당 inventory의 고유 `evidencePath`로 산출한다.

Layout anomaly advisory의 job 성공만으로 승격하지 않는다. 빌드·실제 scan 종료·유효한 보고서와
한 건 이상의 처리 결과를 확인하며, 입력 누락·파싱 오류·시간 초과·skip은 `incomplete`로 남긴다.
실제 처리 중 발견한 `ANOMALY`는 기존 advisory 판정을 유지한다. 이 완료 증거를 required 품질
check나 branch protection으로 승격하는 것은 아니다.

Native host package는 기본값 false인 수동 입력을 켰을 때만 CI caller에서 실행한다. 새 workflow의
기본 브랜치 등록 전에도 이 caller로 실행 증거를 만들며, PR/push와 일반 수동 CI에서는 package job을
생략한다. promotion은 CI run의 `CI preflight`·`Build & Test`와
`native-host-package / Package <platform>` 세 job 및 세 artifact를 함께 확인한다.

Print 영수증 검사 workflow는 `devel` 대상 PR과 `devel`에서 수동 실행한 CI에서 작동한다.
승격 사전검사는 동일한 `devel` 커밋의 `print-receipt-index / Check registered Print receipts` 성공을 조회한다.

`workflow_dispatch` API의 `ref`는 branch 또는 tag이므로 명령에 commit SHA를 직접 넘겨 exact성을
보장하지 않는다. 따라서 dispatch 직전의 `candidate_sha`를 기록하고, 생성된 모든 run의
`head_sha` 가 그 값과 같은지 `gh run view <run-id> --json headSha,event,status,conclusion,url,jobs`로
재확인한다. 중간에 `devel`이 움직였으면 그 세트는 증적으로 재사용하지 않는다.

다음 경우에는 우회하지 말고 증적을 다시 만든다.

- `devel` head가 바뀌었으면 새 exact SHA에서 필수 workflow를 다시 실행한다.
- `main`이 앞서 나갔거나 ancestor 검사·merge tree가 다르면 `devel`을 동기화한 뒤 전 절차를
  다시 실행한다.
- missing, pending, failed, cancelled, 필수 job skipped, pagination 누락, SHA·workflow hash 불일치는
  모두 fail-closed다.
- 증적에 private corpus, 개인 폰트, secret 값, 인증 URL을 담지 않는다.

예외가 불가피하면 메인테이너가 릴리스 PR의 issue comment에 다음 표식과 JSON을
게시한다. `approvedBy`와 `url`은 본문을 믿지 않고 GitHub API의 comment 작성자·URL로
덮어쓴다.

````markdown
<!-- rhwp-workflow-promotion-waiver:v1 -->
```json
{
  "path": ".github/workflows/example.yml",
  "candidateSha": "<40-hex exact devel SHA>",
  "workflowSha256": "<64-hex workflow content hash>",
  "reason": "<예외가 필요한 구체적 사유>",
  "scope": ["workflow-dispatch-registration"],
  "expiresAt": "<UTC ISO-8601 expiry>"
}
```
````

허용 scope는 `workflow-dispatch-registration`, `github-hosted-runner-unavailable`,
`safe-equivalent-adapter`뿐이다. permission·secret·security·deployment 표면, 실패한 exact run,
신뢰하지 않는 작성자, 만료·SHA·hash 불일치는 waiver로 숨길 수 없다. waiver는
성공 표식이 아니라 실행 불가 범위를 한시적으로 고정하는 별도 증적이다.

promotion gate가 거부하면 artifact의 `inventory.json`, `runs.json`, `waivers.json`,
`verdict.json`을 먼저 확인한다. stale head나 main drift는 동기화 후 재실행하고, workflow
계약 오류는 `devel` 작업 PR로 고친다. #6634에서 고정한 Release Binary와 Publish All Packages의
verify-only run은
직접 호출 배선·artifact·외부 publish skip을 검증하지만 production tag와 실제 registry 게시를 만들지
않는다. 따라서 promotion preflight 성공을 정식 tag의 package publish 성공으로 해석하지 않고,
다음 release의 exact tag run에서 `release-publish-evidence`와 네 공개 채널을 별도로 확인한다.

#### 동일 트리의 릴리즈 회귀 재사용

`edwardkim`이 `devel`의 exact SHA에서 `ci.yml`을 `release_grade=false`로 실행해 회귀 증거를 만든다.
Native Skia 검사 뒤 실제 checkout의 commit과 tree를
`devel-regression-v1-<attempt>-<commit>-<tree>` artifact에 기록한다. 보관 기간은 7일이다.

같은 저장소의 `devel → main` PR은 GitHub가 생성한 병합 커밋의 부모와 tree를 확인한다.
태그에서는 `release-regression-promotion-v1-<PR>-<attempt>-<commit>` artifact로 승격 PR에서 검사한
병합 tree를 태그 커밋과 대조하고, 승격 PR의 `Workflow promotion preflight`와 `Build & Test`가
병합 전에 성공했는지 검증한다. 이 artifact도 7일 동안 보관한다. 양쪽 모두 병합 tree와 `devel` tree가 같고, 해당
수동 CI attempt에서 아래 검사를 모두 통과했을 때 회귀를 재사용한다.

- Rust archive A–E의 빌드와 실행, archive별 테스트 수 합계, lint
- Native Skia 전체 검사와 checkout 증거 업로드
- 프런트엔드 패키지와 Canvas 검사

`Build & Test` 로그에 원본 run ID, attempt, tree를 남긴다. 불일치·만료·실패·API 오류가 있으면 기존
실행 경로를 사용한다. 태그의 기존 Native Skia 재사용 경로도 이때 적용된다.
수동 실행과 승격 PR은 `release-test` 프로필로 제품 회귀를 검사하며, 실제 `release` 프로필 배포물은
기존 Release Binary에서 빌드하고 검사한다. 승격 사전검사, CodeQL, WASM Build, 다른 workflow와
외부 게시 검증은 기존 조건으로 실행한다.

### 7.7 CI Impact Policy Controller 실패 진단 읽기 (#6899)

Controller가 빨간색이라고 해서 Controller 코드 자체의 장애인 것은 아니다. 선행 CI·CodeQL·Render Diff의
실패를 정확한 head에 게시한 뒤 의도적으로 실패 처리하는 경우도 있다. `CI 실패 진단` 요약은 기존 정책
판정 뒤에 실행되는 보조 보고이며, 아래를 구분한다.

- **선행 검증 실패**: 원본 workflow run/attempt → 실패 worker job → 실패 step을 따라 확인한다.
  `Build & Test` 같은 집계 job은 worker와 구분하며 다중 실패 중 하나를 근본 원인으로 단정하지 않는다.
- **CodeQL 보안 검사 실패**: Analyze workflow 성공과 별개인 GHAS check도 확인한다.
  동일 head의 `github-advanced-security` / `CodeQL`만 조회하며 규칙 제목·경로/행·검출 설명과 링크를 표시한다.
  GHAS check를 특정 Actions attempt에 귀속한다고 추정하지 않는다. 기존 policy 판정은 별도 표시한다.
- **설치/다운로드 실패**: 준비 단계와 실제 검증 단계를 구분한다. `Connection reset by peer` 등
  확인된 진단 패턴을 표시하고, 준비 실패 뒤 테스트 step이 skipped이면 테스트 미실행이라고 명시한다.
- **Controller 내부 단계 오류**: resolve·checkout·collect·policy·status 게시 등 실제 실패 단계를 확인한다.
  이미 failure status를 정상 게시한 경우의 publish 실패는 API 장애로 분류하지 않는다.
- **증적 미확인/상세 수집 제한**: API 권한·로그 부재·attempt 불일치·크기/시간 상한 등 사유를 확인하고
  제공된 원본 job 링크로 이동한다. 추출되지 않은 오류를 제품 결함으로 추정하지 않는다.
- **오래된 이벤트/비대상**, **검증 대기/성공**, **정책 차단**은 각각 별도로 표시한다.

테스트명·오류 코드·baseline 신규 검출 건수 등 제한된 오류 형태만 추출하고 원문 전체 로그·문서 내용은
복제하지 않는다. `baseline 없음`은 새 샘플에서 기존 결함이 드러난 경우도 있으므로 회귀 확정이 아니다.
GitHub 로그 다운로드 host는 확인된 `*.blob.core.windows.net`의 단일 storage account 호스트만 허용하며,
GitHub 인증 토큰은 storage 요청에 전달하지 않는다. 다른 host는 임의 허용하지 않고 미확인으로 처리한다.
GHAS annotation은 원문 로그가 아니라 제한된 검사 메타데이터로 읽고, 표시 길이 제한·escape·credential
필터를 적용한다. `raw_details`, API 응답 URL은 복제하지 않는다. 조회에는 `checks: read`가 필요하다.

초기 publish·비대상·stale는 로그를 조회하지 않는다. audit는 성공/pending을 포함해 CodeQL workflow
증적 유무와 독립적으로 보안 check를 조회한다. 따라서 정상 경로가 항상 API 0회라는 최초 계약은 폐기했다.
실패 목록과 보안 check를 먼저 읽고 worker 로그 상세를 보강한다. 진단은 전체 24회/45초, 요청당 5초,
상세 실패 job 6개, 로그 job당 1 MiB/전체 6 MiB, metadata 응답당 2 MiB, summary 16 KiB 상한이다.
reporter 실패는 기존 verdict를 바꾸지 않는다. runner 강제 종료·전체 job timeout에서는 요약 자체가
남지 않을 수 있으므로 Actions 기본 오류와 원본 로그를 확인한다.

보고는 Controller 이벤트 시점 snapshot이다. 이후 늦게 변경된 GHAS 결과는 다음 이벤트/승인된 재실행에서
확인해야 한다. GitHub의 재귀 방지 제약 때문에 `check_run` trigger 추가만으로 해결됐다고 간주하지 않는다.
[Checks API 권한](https://docs.github.com/en/rest/checks/runs?apiVersion=2022-11-28)과
[이벤트 제약](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)을 참고한다.

이 절은 #6899 R2 구현 후보의 동작 계약이다. devel 반영만으로 default-branch Controller 배포가 끝난 것은
아니며, main YAML과 trusted-base helper가 모두 준비된 live 실행에서 요약을 확인한 뒤 적용 완료로 판정한다.

## 8. required check와 branch protection

required context 이름은 외부 계약이다. job 이름 변경, workflow 분리, path skip, matrix 이름 변경은 YAML
내부 리팩터링이 아니라 merge gate 변경일 수 있다.

운영 순서:

1. live branch metadata에서 required context를 읽는다.
2. 각 context를 어느 workflow와 aggregate job이 발행하는지 찾는다.
3. 모든 대상 PR 유형에서 context가 생성되는지 확인한다.
4. context를 교체해야 하면 새 check를 먼저 발행·관찰하고 protection을 갱신한 뒤 옛 check를 제거한다.
5. 변경 직후 내부 PR과 fork PR에서 pending·중복·우회가 없는지 확인한다.

required check 변경과 workflow 변경을 한 번에 적용해 관찰 불가능하게 만들지 않는다. branch protection
mutation은 O4이며 별도 승인을 받는다.

## 9. Actions 보안과 권한

### 9.1 신뢰 경계

- `pull_request`의 fork head는 신뢰하지 않는 입력이다.
- `pull_request_target`과 write permission이 있는 `workflow_run`은 base의 신뢰 코드만 실행한다.
- privileged workflow에서 PR head를 checkout하거나 PR이 바꾼 script를 실행하지 않는다.
- PR 파일명, label, comment, workflow output도 입력으로 검증한다.
- classification·API 실패가 heavy 검증 생략 또는 write 확대로 이어지지 않게 fail-closed한다.

### 9.2 권한과 action 의존성

- workflow top-level `permissions`는 `{}` 또는 필요한 최소 read 권한으로 시작하고 job별로 write를 연다.
- `contents: write`, `issues: write`, `actions: write`, `statuses: write`, `security-events: write`,
  `id-token: write`는 사용 step과 event를 명시한다.
- 신규 또는 변경하는 외부 action은 원칙적으로 full commit SHA에 고정하고 사람이 읽는 버전 주석을 둔다.
- local reusable workflow와 composite action의 입력·권한 전달을 확인한다.
- 기존의 tag 참조나 넓은 권한은 별도 개선 대상으로 기록하며 관련 없는 변경에 몰래 섞지 않는다.

### 9.3 secret과 environment

- secret 값은 출력·복사·백업하지 않는다. 교체는 새 값 등록, 소비 workflow 확인, 옛 credential 폐기 순서다.
- OIDC를 지원하는 배포는 장기 token보다 Trusted Publishing을 우선한다.
- environment 이름과 secret 이름을 혼동하지 않는다.
- fork PR, artifact, cache, step summary에 secret 또는 민감한 URL이 유입되지 않는지 확인한다.

보안 취약점 자체는 공개 Issue나 PR comment에 상세 재현을 쓰지 않고 [보안 정책](../../.github/SECURITY.md)의
비공개 신고 경로를 따른다.

### 9.4 CodeQL alert 귀속과 `used in tests` 근거 보존

PR의 종합 CodeQL check가 기존 alert를 표시한 시점은 취약 코드가 처음 도입된 시점과 같지 않을 수 있다.
파일 이동·경로 변경·분석기 upgrade·data-flow 확장으로 이미 존재하던 sink가 현재 PR에 처음 귀속될 수도
있다. 따라서 check 화면의 PR 번호만 보고 source 도입 commit 또는 회귀 책임을 정하지 않는다.

alert triage는 다음 네 시점을 분리한다.

1. source·sink 코드가 각각 처음 도입된 commit과 시각
2. 두 지점을 연결한 data-flow가 코드상 성립한 최초 commit
3. CodeQL 분석이 alert를 처음 등록한 analysis ID·commit·ref·시각·도구 버전
4. 현재 PR 또는 branch 분석이 같은 flow를 재현하거나 제거한 exact head·merge ref·analysis ID

`gh`로 live 상태를 수집할 때는 alert와 analysis를 별도로 조회한다. 목록 API는 pagination을 적용하고,
SARIF 원문은 필요한 analysis ID만 내려받는다.

```bash
gh api repos/edwardkim/rhwp/code-scanning/alerts/<alert-number>
gh api --paginate \
  'repos/edwardkim/rhwp/code-scanning/analyses?tool_name=CodeQL&per_page=100'
gh api repos/edwardkim/rhwp/code-scanning/analyses/<analysis-id> \
  -H 'Accept: application/sarif+json'
```

최초·현재 SARIF를 비교할 때는 query ID, source·sink message, 모든 flow location, 분석 CodeQL 버전,
analysis ID, ref와 commit SHA를 보존한다. 줄 번호만 달라진 동일 flow와 파일·message topology가 달라진
flow를 구분한다. 증적 문서는 secret 값, raw password, token, 사용자 절대 경로와 private corpus 식별자를
담지 않으며, 큰 SARIF 전체를 그대로 커밋하기보다 판정에 필요한 결과를 결정적으로 정규화한다.

`used in tests`는 다음 조건을 모두 확인한 뒤 메인테이너가 선택할 수 있는 운영 분류다.

- sink의 실제 역할이 테스트·계측·fixture 무결성이고 제품의 인증·암호 저장·검증이 아니다.
- 민감정보로 지목된 값이 허용된 projection인지 확인했고 raw secret의 유입·반환·저장·로그 경로가 없다.
- source·sink 사이의 실제 runtime 경계를 설명하고 이를 단위·브라우저·통합 계약으로 고정했다.
- query·language·path를 제외하거나 sanitizer로 넓게 가려 실제 보안 탐지를 약화하지 않았다.

분류 변경은 O1 보안 metadata mutation이므로 명시 승인 없이 `false positive`, `won't fix` 등으로
재분류하지 않는다. 기존 메인테이너 판정은 조사 중에도 유지하고, 구현 효과는 분류 문자열이 아니라 exact
PR merge ref의 SARIF 결과 수와 merge 뒤 protected branch full scan으로 판정한다. PR 분석에서 flow가
사라져도 merge 직후 branch scan이 같은 language와 query를 실행해 재발하지 않는지 확인하기 전에는 관련
이슈를 닫지 않는다.

## 10. cache, artifact, runner와 LFS

### 10.1 Actions cache

Fuzz smoke의 여섯 대상은 같은 러너 이미지에서 Cargo 의존성 캐시를 공유한다.
각 대상은 자체 빌드와 smoke 검사를 수행하며, `parse_hwp`만 성공 후 저장한다.
정리 작업은 fuzz 키 끝의 8자리 해시 두 개를 한 세대로 판별하며 기존 대상별 키와
공유 키를 분리한다. 기본 보존 수는 그룹별 최신 2세대다.

캐시 저장 단계가 성공해도 예산 한도로 업로드가 거부될 수 있다. 로그에서
`Failed to save`와 `Cache reservation failed`를 확인하고, 실제 저장 여부는
캐시 목록의 브랜치·키·크기와 대조한다.

PR의 Rust 의존성 캐시는 Lint·Native Skia·nextest archive가 읽는다. 의존성 또는 Rust 도구 버전이
바뀌어 새 캐시가 필요하면 신뢰한 `devel` 또는 `main`에서 일반 수동 CI를 실행할 때
`gh workflow run ci.yml -R edwardkim/rhwp --ref devel -f seed_rust_cache=true`를 사용한다.
`release_grade=false`가 기본값이다. 동일한 archive 키에는 B만 저장한다. 저장 후 세 종류의
캐시 저장 로그와 다음 PR의 복원 로그를 확인한다. 기존 수동 CI 전체의 러너 사용량도
생성 비용으로 기록한다. 병합 때마다 자동 실행하지 않는다.

- PR은 restore-only, 신뢰 branch push는 필요할 때 save하는 원칙을 우선 검토한다.
- cache key에는 OS·도구 버전·lockfile·영향 feature가 충분히 반영되는지 확인한다.
- cache 삭제는 복구가 어려운 mutation이다. 목록과 크기를 먼저 조회하고 자동 sweep은 dry-run을 우선한다.
- 세대 정리, orphan ref 정리, 전체 quota 대응을 한 동작으로 혼합하지 않는다.
- 적용 뒤 cache hit/miss/save, runner-minute와 build 시간을 관찰한다.

```bash
gh cache list --repo edwardkim/rhwp --limit 100
gh workflow run cache-generation-sweep.yml --repo edwardkim/rhwp \
  -f dry_run=true
```

두 번째 명령은 workflow 실행 mutation이므로 승인 뒤 사용한다.

#### 용량에 따른 별도 정리 (#9911)

`cache-generation-sweep.yml`의 기본 `generations` 실행(UTC 18:23)은 기존 고아 ref 정리와
그룹별 세대 상한을 적용한다. 별도 `pressure` 실행(UTC 06:23)은 일반 정리를 실행하지 않는다.
두 모드는 같은 동시 실행 그룹을 쓴다. 수동 실행은 기본적으로 삭제 없이 후보만 계산한다.

| 시작 시점 사용률(100억 바이트 기준) | 용량 정리 기준 |
|---|---|
| 80% 미만 | 삭제하지 않음 |
| 80% 이상 90% 미만 | 최근 24시간 사용한 캐시를 보호하며 80% 미만까지 |
| 90% 이상 95% 미만 | 사용 시각이 오래된 순으로 80% 미만까지 |
| 95% 이상 | 사용 시각이 오래된 순으로 75% 이하까지 |

용량 정리는 main·devel의 Fuzz, 일반·프런트엔드 WASM, npm만 대상으로 한다.
동일 ref·버전·키 그룹에 더 최근에 생성된 0바이트 초과 캐시가 있어야 한다.
PR과 Native·Lint·Archive Rust 캐시는 용량 정리에서 제외한다. 사용 시각이 없거나
최신본을 구별할 수 없으면 보존한다. 목표를 채우기 위해 보호 대상을 삭제하지 않는다.

두 모드 모두 삭제 직전에 캐시와 보호 상태를 다시 확인한다. 다른 실행이 진행·대기 중이거나
목록이 달라지면 중단한다. 조회 실패 시 추가 삭제를 중단하고 오류를 확인한다.
실행 요약에서 종류별 사용량, 계획, 실제 삭제량과 다시 조회한 총량을 대조한다.
정리 후 80% 경고와 95% 실패 기준은 유지한다. 용량 모드의 수동 예행연습은 승인 후 다음 명령을 쓴다.

~~~bash
gh workflow run cache-generation-sweep.yml -R edwardkim/rhwp --ref devel -f mode=pressure -f dry_run=true
~~~

### 10.2 artifact와 runner

- artifact에 원본 private corpus, secret, `.env`, 개인 폰트, 라이선스 제한 자산을 넣지 않는다.
- producer와 consumer의 run·SHA를 연결하고 retention과 크기를 명시한다.
- `runs-on`과 실제 runner fleet은 workflow와 GitHub live 상태에서 확인한다. 과거 self-hosted 실험 기록을
  현재 runner 존재의 근거로 쓰지 않는다.
- runner 추가·삭제·label 변경은 O4이며, 동시 쓰기 경로·도구 설치·cache·메모리 격리를 먼저 설계한다.

#### 10.2.1 Linux 제품 작업의 OS 기준

제품 CI의 빌드·검사·archive producer/consumer, WASM·확장·Pages 빌드, CodeQL 분석과
Oracle·layout advisory의 제품 실행은 `ubuntu-24.04`를 사용한다. metadata·정책 감사·게시
제어 작업의 `ubuntu-latest`는 제품 baseline으로 간주하지 않는다.
CLI 배포의 기존 `ubuntu-24.04`/`ubuntu-24.04-arm`과 macOS·Windows matrix는 유지한다.
Rust·Node 버전 고정과 OS 고정은 별개다. OS를 고정해도 같은 LTS 이미지의 도구·패키지가
갱신될 수 있으므로 실제 runner image version·도구 버전과 source SHA를 결과에 남긴다.

Fuzz smoke와 Full Renderer Sweep은 schedule·기본 수동 실행에서 24.04를 사용한다.
기존 `workflow_dispatch`의 `runner_image=ubuntu-26.04`만 명시적 호환성 대조로 허용한다.
허용값 밖의 입력이나 선택 불일치는 checkout 전에 실패하며 자동 26.04 job은 추가하지 않는다.
새 OS의 runner 가용성은 live 실행으로 확인한다. GitHub workflow 실행은 승인 뒤 수행한다.

Fuzz의 sanitizer build와 run은 모두 `--codegen-units 16`을 사용한다. 같은 source·nightly의
로컬 대조에서 기본 단일 단위의 peak RSS는 16.64 GiB, 분할은 13.18 GiB였다. 이는
[표준 runner의 16 GB RAM](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)에
맞추기 위한 빌드 자원 보완이며, 원격 exit 143의 OOM 원인을 확정하는 근거는 아니다.
ASan·coverage·debug/overflow 검사, 기본 60초·입력별 30초·RSS 2 GiB는 유지한다.
RSS 2 GiB는 퍼징 프로세스의 제한이며 컴파일러 메모리 한도가 아니다. 빌드 단계에서
`free -m`·`nproc`와 GNU time의 실제 peak RSS를 남긴다. cache 상태·host/proc-macro
재사용·CPU 차이를 기록하고 로컬 시간만으로 원격 완료나 같은 퍼징 throughput을 단정하지 않는다.

네이티브 build cache의 key와 restore prefix에는 `ubuntu-24.04` 또는 선택한 OS를 넣는다.
일반 `Linux-` prefix로 이전 OS의 산출물을 복원하지 않는다. 기존 cache를 삭제할 필요는 없으며,
새 namespace의 첫 실행은 cold build와 cache 생성 비용을 관찰한다.

Native host Linux 패키지는 24.04에서 빌드하고 `scripts/verify-linux-abi.py`로 실제 ELF의
glibc 요구 버전이 2.39 이하인지 로드 전에 검사한다. 이후 기존 capability·패키징·headless
편집·저장·재열기 검증을 수행한다. 자세한 명령과 소비 의존성은
[Native 패키징 안내](../../bindings/Native/examples/PACKAGING.md)를 따른다.

devel 반영만으로 main의 schedule·태그 배포 workflow가 바뀌지는 않는다. main 승격은 별도
승인된 PR과 해당 source 검증으로 진행하고, 성공한 devel 검사나 로컬 Docker 실행을
main·GitHub runner 실행 성공으로 대신하지 않는다. Fuzz의 과거 exit 143은 종료 계기가
확정되지 않았으므로 OS 기준 보완을 그 종료 원인의 입증이나 영구 해결로 기록하지 않는다.

### 10.3 Git LFS

LFS quota와 smudge 실패는 Actions cache 문제와 별개다. pointer만 있는 파일을 정상 blob으로 오인하거나,
작업트리의 거짓 `M` 상태를 정리하려고 재커밋·migrate하지 않는다. LFS 사용량·대상 pointer·원격 객체
존재를 먼저 조사하고 quota 조치는 별도 승인받는다.

## 11. release와 자동 mutation workflow

GitHub Release 생성, tag push, Pages 배포, npm·extension publish는 O4다. 실행 전에는 반드시
[배포 가이드](publish_guide.md)의 버전·산출물·OIDC·스토어 절차를 읽는다.

Issue close, stale run cancel, cache 삭제처럼 GitHub 상태를 자동으로 바꾸는 workflow도 배포와 같은 방식으로
취급한다.

- trigger가 정확한 branch·event로 제한되는지 확인한다.
- API 대상이 현재 run의 repository·head·Issue인지 검증한다.
- write permission을 mutation job에만 둔다.
- dry-run 또는 read-only 계산 단계와 실제 mutation 단계를 분리한다.
- idempotency와 재실행 결과를 정의한다.
- 부분 성공 뒤 재실행이 중복 close·publish·delete를 만들지 확인한다.

## 12. 장애와 운영 핫픽스

반복 실행, 비용 폭증, PR 전체 pending, 잘못된 자동 mutation, 배포 위험이 관찰되면 먼저 확산을 멈춘다.
workflow 취소·비활성화도 원격 mutation이므로 대상과 영향을 제시하고 승인을 받는다.

```bash
gh run cancel <run-id> --repo edwardkim/rhwp
gh workflow disable <workflow-file> --repo edwardkim/rhwp
# 복구 뒤
gh workflow enable <workflow-file> --repo edwardkim/rhwp
```

핫픽스 순서:

1. 실패 run URL·head SHA·event·실행된 job을 보존한다.
2. 중복 run 또는 위험 mutation을 멈출 최소 조치를 정한다.
3. 작은 O2 수정이면 운영 단축 경로로 trigger·policy test만 검증한다.
4. 최신 `devel` 기반 PR로 수정하고, admin 직접 반영은 메인테이너가 명시한 예외에서만 사용한다.
5. 적용 후 같은 입력과 source 혼합 입력을 모두 관찰한다.
6. 원인이 해소되지 않거나 required check가 사라지면 즉시 rollback한다.

긴 원인 분석이나 반복 가능한 장애 처방은 `mydocs/troubleshootings/`에 남기고, 확정된 장기 규칙만 이
매뉴얼에 반영한다.

## 13. 운영 변경 기록 템플릿

~~~markdown
## GitHub 운영 변경

- 등급: O0 | O1 | O2 | O3 | O4
- 근거: Issue 또는 작업지시
- 기준 시각 / SHA:
- 대상 workflow·설정:
- 현재 상태:
- 기대 상태:
- 영향 event·branch·required check:
- 변경 파일 또는 실행할 `gh` 명령:
- 로컬 검증:
- 적용 승인:
- 적용 결과와 run URL:
- 관찰 창과 완료 조건:
- rollback 조건과 명령:
~~~

기록에는 완료된 검증과 아직 실행하지 않은 GitHub 동작을 분리한다. “CI 통과 예정”을 완료 근거로 쓰지
않고 실제 head SHA와 run URL을 남긴다.

## 14. 완료 체크리스트

- [ ] 변경 등급과 권위 문서를 선택했다.
- [ ] live 설정, 기준 SHA, 최근 run을 확인했다.
- [ ] source 변경과 운영 변경의 검증 범위를 분리했다.
- [ ] required check와 fork 신뢰 경계를 확인했다.
- [ ] secret 값이나 private 자료가 diff·로그·artifact에 없다.
- [ ] 변경에 대응하는 정책·workflow 테스트가 통과했다.
- [ ] remote mutation별 메인테이너 승인을 받았다.
- [ ] mutation 직후 동일 대상을 재조회했다.
- [ ] 예상 event의 run 또는 no-run과 실제 job·step을 확인했다.
- [ ] rollback이 가능하며 완료 조건을 충족했다.

## 15. 문서 유지 규칙

이 문서에는 반복 가능한 운영 판단만 둔다. 현재 workflow 개수, 최근 run ID, 현재 required context처럼
변하는 값은 작업 기록에 남기고 live 조회한다. 제품별 명령은 배포·로컬 검증 가이드에 유지하며 여기서
복제하지 않는다.

새 GitHub 운영 절차가 생기면 먼저 이 문서의 기존 등급과 수명주기로 표현할 수 있는지 확인한다. 별도
매뉴얼이 필요하면 이 문서에 경계와 라우팅만 추가한다. 정보구조 또는 canonical 관계를 바꾸면
[문서 링크와 메타데이터 로컬 검사](markdown_link_check_guide.md)를 실행한다.

## PR CI 요약 코멘트

devel 대상 PR에는 CI, CodeQL, Render Diff의 현재 head·run·attempt를 확인한 보고 코멘트 하나를 유지한다. 실패 job과 실제 완료된 시각 검증 단계는 GitHub 실행 기록에 연결한다. 검증 항목, 결과, 리뷰 포인트, 근거를 한 표에 표시한다. 실패 단계와 취소 작업을 먼저 표시하고 해당 head에서 확인한 실행만 포함한다. «최근 실행 갱신»은 표에 포함된 GitHub 실행의 가장 최근 updated_at을 UTC로 표시한다. 이 코멘트의 게시 여부는 병합 판정에 사용하지 않는다.

Render Diff는 `output/render-diff-build/evidence.json`(schema_version 1)을 수치와 출처의 공통 색인으로 쓴다. `run_id`, `run_attempt`, `pr_head`, `tested_sha`로 실행을 구별한다. `comparisons`의 검사별 `metrics`, `pages`, `evidence` 및 `files`의 경로별 SHA-256을 사용하면 Markdown 없이 결과를 읽을 수 있다. 빌드와 실행 증거는 `build`, `native_build`, `consumption`에 기록한다. 실제 측정이 확인된 Print만 포함하며, 측정 커밋과 TSV 해시·쪽·점수가 일치해야 한다.

새로 생성한 색인의 `pr_event_base`는 PR 이벤트에 기록된 기준 SHA이고, `tested_tree`는 실제 측정 checkout의 tree SHA다. `tested_merge_first_parent`는 측정 커밋에 부모가 두 개 있고 두 번째 부모가 제출 head와 일치할 때 기록한다. 이벤트 base가 실행 사이에 전진할 수 있으므로 두 값을 별도로 대조한다. PR merge로 확인할 수 없으면 첫 부모는 `null`이며, 과거 색인에는 세 필드가 없을 수 있다.

보고 workflow는 현재 attempt가 올린 소형 `render-diff-index-<run_id>-<attempt>`의 JSON만 읽는다. 압축을 디스크에 풀거나 PR 코드를 실행하지 않는다. 결과 파일이 없는 완료 단계는 결과 미확인으로 표시한다. 기본 브랜치 반영 뒤 실제 PR에서 최초 코멘트 ID와 재실행 뒤 ID가 같은지 확인한다.
