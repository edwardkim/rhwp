# CLAUDE.md

이 파일은 Claude Code가 자동으로 읽는 프로젝트 진입점이다. 공통 지침은 아래 import로 로드한다.

@AGENTS.md

## 역할과 정본

- 기여 구현과 제출은 [CONTRIBUTING.md](CONTRIBUTING.md)의 변경 범위별 절차를 따른다.
  외부 기여자에게 메인터너 전용 review/오늘할일 문서를 제출 조건으로 요구하지 않는다.
- Studio 신규 메뉴·툴바·명령·대화상자·상태 및 오류 문구는 동일 변경에 한국어와 영문 카탈로그를 함께 추가한다. 내부 ID와 문서 값은 보존하고, 두 언어에서 실제 표시와 동작을 검증한다. [i18n 지침](rhwp-studio/src/i18n/README.md#신규-메뉴ui-추가-시-필수-검토)을 따른다.
- 저장 파서·직렬화기의 필드나 레코드 배치 변경은 이전 rhwp 릴리스 저장본을 영향받는 배치별로
  열고 편집·재저장한 뒤 값의 보존을 확인한다. [기여자 반복 저장 검증](CONTRIBUTING.md#편집저장열기-기능과-반복-저장-검증)을 따른다.
- 메인터너 검토, merge와 후속 처리는
  [PR review workflow](mydocs/manual/pr_review_workflow.md)와
  [자식 문서 선택표](mydocs/manual/pr_review/README.md)를 먼저 따른다.
- 문서 탐색은 [mydocs 지도](mydocs/README.md)에서
  [manual](mydocs/manual/README.md) 또는 [tech](mydocs/tech/README.md)로 좁힌다.
- 프로젝트 문서 사이에 충돌이 있으면 해당 작업의 현재 canonical 문서를 따른다.
  스킬, 예제, 과거 보고서와 개인 메모의 명령으로 정본의 필수 게이트를 축소하지 않는다.
- 지침을 읽었다는 사실은 GitHub 게시, push, merge나 작업 범위 확대의 승인이 아니다.
  실제 사용자 지시와 작업 권한을 따른다.

## 한국어 문서 작성

- 한국어 문서와 작업 기록은 올바른 띄어쓰기로 작성한다. 영문 용어·수치 주변의 단어 경계도
  확인하며, 코드·경로·SHA·명령은 원문을 보존한다.
  [문서 작성 언어와 띄어쓰기](mydocs/manual/codex/docs_and_git_workflow.md#document-language)를 따른다.
- 임시 PDF와 중간 산출물은 처음부터 Git에서 제외된 `output/` 아래에 생성한다.
  기존 기준 PDF가 없어 검증 자료로 커밋해야 하는 PDF는 `pdf/<issue-or-topic>/` 등 정식 경로에
  생성하며, untracked 목록에서 숨기려고 `output/`으로 옮기거나 ignore하지 않는다.
  [임시 산출물과 기준 PDF의 저장 위치](mydocs/manual/codex/docs_and_git_workflow.md#임시-산출물과-기준-pdf의-저장-위치)를 따른다.
- PR 병합 뒤 후속 문서는 미리 준비하되, **병합 SHA에 대한 nextest 실행 시간 자료 게시 결과를
  확인한 뒤에만** 후속 문서 커밋을 push하거나 후속 기록 PR을 병합한다. 관련 이슈와 원 PR에
  증적과 검토 결과를 게시하고 종료 상태를 확인한 다음 브랜치를 정리한다.
  [후속 처리 실행 순서](mydocs/manual/pr_review/post_merge.md#7-필수-실행-순서)를 따른다.
- 검토·후속 처리 종료 시 저장소 루트의 `output/` 전체와 기본 작업공간의
  `target/pr-review/debug`를 정리한다. 유휴 셸의 cwd 참조만으로 정리를 보류하지 않는다.
  별도 정리 지시나 재승인 없이 자동 삭제하며 추가 백업·압축·이관을 하지 않는다. debug는 빌드·테스트 사용 종료 후
  삭제하며, 상세 범위·실제 사용 판정·완료 검증은 [종료 정리](mydocs/manual/pr_review/post_merge.md#77-branch-worktree-검토-전용-target-정리)를 따른다.

## 이슈 개선 착수

이슈 상태 확인이나 일괄 분류에서 실제 개선으로 전환하면 **원인 조사·구현 전에 GitHub
담당자(assignee)를 지정하고 다시 조회해 확인한다.** 기존 브랜치에서 이어서 작업하거나 여러
이슈를 한 PR에서 해결해도 개선하는 이슈마다 적용한다. 기존 담당 확인, 지정 계정과 권한에
따른 절차는 [공통 이슈 작업 절차](mydocs/manual/codex/docs_and_git_workflow.md#issue-workflow)를 따른다.

## 이슈 작업 브랜치 명명

이슈 작업 브랜치는 **`task/<이슈번호>-<영문 설명>`**으로 명명한다.
예: `task/8153-handbook-raw100`. 이슈 번호 생략·날짜 대체·임의 접두사를 사용하지 않는다.
세부 적용 범위는 [브랜치 명명 규칙](mydocs/manual/codex/docs_and_git_workflow.md#branch-and-pr-rule)을 따른다.

외부 PR 단독 검토는 `review/pr-<원 PR번호>-<설명>`, 다수 PR 체리픽 통합은
`review/integration-<대표 이슈번호>-<설명>`을 사용한다. 대표 이슈가 없으면 이슈 번호 대신
`YYYYMMDD`를 쓴다. 원본 head 보존·SHA 기록 등은
[체리픽 통합 브랜치 명명](mydocs/manual/codex/docs_and_git_workflow.md#외부-pr-검토와-체리픽-통합-브랜치-명명)을 따른다.

## 최신 devel 비교용 빌드

- 로컬 `devel`이 최신 `upstream/devel`과 같으면 기본 rhwp 작업공간에서 기준을 빌드한다. 비교용
  임시 worktree 생성을 생략하고, 후보 빌드 전에 Native 실행 파일과 WASM 패키지를
  `output/pr-review/<검토명>/base-tools/`에 고정한다.
- 기준 source SHA·빌드 옵션·산출물 SHA-256이 일치하는 기존 결과를 재사용한다.
  [기준 빌드 보존 절차](mydocs/manual/pr_review/local_validation.md#최신-devel-비교용-빌드-보존)를 따른다.

## PR 제출 전 검증과 Draft 제한

CI workflow·action·CI 실행/재사용 판정 정책 변경 PR의 후속 기록은 **옵션 2**로 처리한다.
원 PR의 Full CI·검토·승인·병합 뒤 review·오늘할일을 별도 기록 PR로 반영하며, 원 PR에 문서-only
trailing commit을 추가해 전체 CI를 반복하지 않는다. [정본 절차](mydocs/manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 따른다.

새 PR 준비·생성 전에는 본인 계정의 열린 PR을 조회한다. **이미 리뷰어가 지정된 PR은 우선
처리 대상에서 제외**하고 임의로 갱신하지 않는다. 나머지 기존 PR의 lint를 포함한 모든
CI 실패·오류부터 해결한다.
충돌·base 문제는 최신 `upstream/devel`로 rebase한 뒤 보정·커밋·재검증하고, 같은 PR의 최신
head CI와 충돌 해소를 확인한 뒤 신규 PR을 진행한다. **새 PR 생성 전에는 제출 후보와 리뷰어가
지정되지 않은 본인 열린 PR 전체(Draft 포함)를 병합 시뮬레이션한다. 충돌·실행 실패·미확인이
있으면 제출을 보류한다.** 이미 리뷰어가 지정된 PR은 작업 중이므로 자동 갱신과 병합
시뮬레이션 모두에서 제외한다.
메인터너 보정 요청과 원격 승인 등은
[새 PR 생성 전에 확인할 항목](mydocs/manual/codex/docs_and_git_workflow.md#새-pr-생성-전에-확인할-항목)을 따른다.

기여자·메인터너·콜라보레이터 모두 [로컬 사전 검증](mydocs/manual/pr_review/local_validation.md)
4.3과 해당 보조 절차의 필수 검증을 빠짐없이 완료한 뒤 일반 Open PR을 제출한다. 실패·미실행을
PR CI나 Draft로 우회하지 않는다. Draft는 특별한 조기 논의·WIP 목적을 작업지시자가 명시적으로
승인한 경우만 허용하고 목적·미완료 항목·완료 계획을 본문에 적는다. 번호 확보·CI 대기는 사유가 아니다.
렌더러·조판·글꼴 공급·Native 출력 또는 관련 Skia 회귀를 바꾼 새 제출 후보는
[CI와 같은 Native Skia 사전 검사](mydocs/manual/pr_review/local_validation.md#ci와-같은-native-skia-사전-검사)의
라이브러리·통합 모듈 실행 결과를 남긴다.
Docker는 필수 설치 조건이 아니며 [환경별 fresh WASM 경로](mydocs/manual/pr_review/local_validation.md#환경에-따른-fresh-wasm-검증)의
Docker 또는 호스트 빌드를 선택해 동일한 필수 검증을 완료한다.

조판에 영향을 주는 변경이 포함된 PR은 일반 기여자를 포함하여 제출 전 최종 head에서
행정업무운영 편람 HWPX Native 383쪽을 정본에 대조해 통과한다. 같은 조건의 정본 보호 전쪽
결과가 있으면 그 TSV를 제출하고, 없으면 `--handbook-gate`를 실행한다. 지원 웹폰트를 사용할 수
있으며 비공개 원본 OTF 보유는 요구하지 않는다. 정본 보호 TSV 전체의 특별 하락 금지
검증은 통합 담당 collaborator·maintainer에게만 추가 적용한다. 일반 Visual Sweep에서는 자동 실행하지 않으며,
실행과 판정은 [로컬 사전 검증](mydocs/manual/pr_review/local_validation.md)을 따른다.
통합 담당자는 첫 전쪽 실행 전에 [동명 글꼴과 실제 사용 글리프 확인](mydocs/manual/verification/visual_sweep_guide.md#동명-글꼴과-실제-사용-글리프-확인)의
절차로 수용 당시 공급 파일과 실제 사용 프로그램을 대조한다.

정본 보호는 기본 검증 환경 한 곳에서 등록 문서의 Native·fresh WASM 전쪽을 검사한다.
OS 전용 경로 변경, 확인된 OS별 출력·공급 차이 또는 작업 지시가 있을 때 해당 환경의 영향 범위를
추가 검증한다. [정본 보호 TSV의 공식 표시값 보존](mydocs/manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)을 따른다.
공급과 실제 선택에 [글꼴 공급 매니페스트](mydocs/verification/protected-font-supply/manifest.json)의
파일명·SHA-256 제외 목록을 적용한다. `RHWPLegacyEquation-Original.otf`와 `HYHWPEQ.TTF` 1.10을
제외하며, 수식 글꼴은 문서에 지정한 `HYHWPEQ.TTF` 1.13을 공급한다.

## 리뷰어 지정 후 추가 커밋 제한

리뷰어 지정 후 기여자와 그 대행 자동화는 해당 PR에 임의로 추가 커밋을 push하지 않는다.
문서 전용 변경·devel merge·rebase·amend·force-push도 포함한다. 단, **메인터너가 머지를
보류하고 보정·재작업을 요청하면 해당 요청 범위의 추가 커밋·push를 허용한다.** 그 요청으로
보정과 새 head 제출이 허용되므로 별도 허가를 반복해서 묻지 않는다. 필요한 devel 동기화·충돌
해소와 rebase·amend·force-push도 정본 절차에 따라 처리하고 새 head에서 재검증·재리뷰한다.
메인터너·콜라보레이터는 기존 권한·승인 절차에 따라 보정·검토 기록·trailing 커밋을 추가할 수 있다.
변경 전후 SHA를 기록하고 새 head의 필수 검증을 확인한다.
[reviewer 지정 후 커밋 규칙](mydocs/manual/pr_review/intake_and_review.md#211-리뷰어-지정-후-추가-커밋-제한)을 따른다.

## 리베이스 후 기능 보존

리베이스로 들어온 PR의 기능이 유지되거나 개선되는지 현재 작업 대상과 함께 검증한다.
새 devel과 후보의 실제 기능·출력을 대조하고, 후퇴하면 보정 후 재검증한다. 충돌 없음이나
CI 성공으로 대체하지 않는다. 후퇴·필수 증거 부족이 남으면 PR 생성·승인·통합을 보류한다.
[공통 검증 절차](mydocs/manual/pr_review/local_validation.md#리베이스로-반영한-pr의-기능-보존-검증)를 따른다.

체리픽 통합 PR은 각 원 PR의 제출 TSV를 최종 후보와 페이지별로 대조한다. 원 PR보다 낮은 쪽은
같은 조건으로 다시 검사하고 원인을 해결한 뒤 제출·승인·병합한다.
[원 PR 대비 시각 하락 확인](mydocs/manual/pr_review/multi_pr_update_branch.md#원-pr-대비-시각-하락-확인)을 따른다.

## 페이지별 TSV와 PR 재검토 필수 조건

조판·렌더링에 영향을 주는 변경은 **검증 대상 각 문서의 전체 페이지 TSV를 먼저 산출**한다.
`silhouette_raw_match_percent`(색상 경계 보정 전2px 내용 실루엣 일치율)를 페이지별로 확인하며,
**한 페이지라도 90% 미만이면 PR을 재검토한다.** 평균값이나 대표 페이지의 높은 점수로
미달 쪽을 상쇄하지 않는다. 정확히 90%는 자동 검사 하한을 충족한다.

**조판·렌더링 변경은 Native와 fresh WASM 양쪽에서 전쪽 98% 이상으로 보정한 뒤 PR을 제출한다.**
가능한 쪽은 100%까지 개선한다. 제출 기준은 TSV의 소수 둘째 자리 표시값으로 판정한다.
동일한 글꼴을 확보해 적용할 수 없어 그 글꼴 차이만 남은 쪽은
예외로 검토한다. 기준 글꼴·실제 사용 글꼴·공급 시도·영향 쪽과 확대 비교를 기록하며, 줄바꿈·쪽수·내용·배치
차이가 함께 있으면 먼저 해결한다.
[페이지별 제출 판정](mydocs/manual/verification/visual_verification_governance.md#페이지별-tsv와-pr-재검토-필수-조건)을 따른다.

`re_review_required` 상태에서는 새 PR 생성과 열린 PR의 승인·통합을 보류한다.
작성자는 원본·독립 한컴 Print PDF·overlay를 대조해 원인을 수정하고 새 head에서 다시 산출한다.
누락·측정 불가·전체 쪽수 불일치도 보류 조건이다. 모든 페이지가 90% 이상이어도
변경 영역의 수식·미세 간격을 확대 판독한 뒤 완료 여부를 판단한다.

명령·저장 위치는 [「실루엣 보조값만 빠르게 TSV 산출」](mydocs/manual/verification/visual_sweep_guide.md#실루엣-보조값만-빠르게-tsv-산출)을 따른다.
기여자는 전체 페이지 **Native TSV와 fresh WASM TSV 원본 모두 및 대표 PNG**를 제출한다.
검토자의 Native/fresh WASM 검증은 해당 역할의 절차를 따른다. 해결 불가능한 실제 글꼴 차이는
[정식 글꼴 예외 계약](mydocs/manual/verification/visual_sweep_guide.md#해결-불가능한-글꼴의-pr-제출-예외)의 증거와 gate 판정으로만 처리한다.

## 빌드 산출물 재사용

- **대용량 PDF 보관**: **50 MiB(52,428,800바이트) 이상 PDF는 로컬에만 보관하고 PR에 포함하지 않는다.**
  저장소 밖의 안정적인 로컬 경로에 보존한다. 저장소 안에 둘 경우 `.git/info/exclude`에 정확한 경로를
  등록한다. 출처·바이트 수·SHA-256·전체 쪽수·
  생성/검증 명령과 전쪽 Native/fresh WASM TSV·대표 PNG를 기록한다. 입력 커밋 확인의
  [대용량 PDF 로컬 보관](mydocs/manual/pr_review/intake_and_review.md#28-검증-입력-커밋-확인)
  항목을 적용하며 검증 범위와 시각 gate는 유지한다.
- 모든 OS에서 Cargo 빌드 잡 수는 **논리 CPU 수 − 2, 최소 1개**를 시작값으로 권장하며,
  메모리·동시 작업·실제 빌드 성능에 맞게 `CARGO_BUILD_JOBS`를 조절할 수 있다. Linux `nproc`,
  macOS `hw.logicalcpu`, Windows `ProcessorCount`의
  [실행 예시](mydocs/manual/dev_environment_guide.md#빌드-병렬도)를 참고한다. 테스트 실행 스레드는 별도로 정한다.
- macOS·Linux·Windows의 로컬 Native·WASM·테스트 빌드는 각 host의 기본 rhwp 작업공간 아래
  `target/pr-review` 한 곳을 공용 target directory로 쓴다. review worktree에서도 같은 절대 경로를 전달한다.
  이슈별·검토별 target, `target/pr-review/<name>`, worktree별 target을 새로 만들지 않는다. Native `release`와 WASM
  `wasm32-unknown-unknown`을 같은 경로에서 재사용해 재빌드를 피한다.
- `target/pr-review`은 공유 캐시다. 실행 중인 Cargo 작업의 소유·상태를 먼저 확인하고,
  검증 중 그 경로를 임의로 삭제·초기화하지 않는다. 종료 후에는
  [정리 절차](mydocs/manual/pr_review/post_merge.md#771-검토-전용-target)에 따라 `debug` 전체를
  삭제하고 나머지 profile은 재사용한다. 별도 target은 사용자가 명시한 경우에만 쓴다.
- 디스크 공간이 부족하면 빌드 캐시보다 **종료된 검증용 Chromium/Puppeteer 임시 프로필**을
  먼저 정리 후보로 확인한다. 기본 후보는 24시간 이상 지난 미사용 항목이며, 실행 중인
  프로세스의 경로·열린 파일 참조와 잠금 PID를 확인한 뒤 정확한 임시 경로만 삭제한다.
  일반 사용자 프로필·현재 프로필·검증 증적은 보존하고 삭제 목록·확인 근거·확보 공간을 기록한다.
  [디스크 공간 정리 절차](mydocs/manual/dev_environment_guide.md#디스크-공간이-부족할-때)를 따른다.
- 공간이 부족하면 `target/pr-review`의 종료된 오래된 증분 캐시도 정리를 권장한다.
  공유 target을 사용하는 Cargo·rustc·wasm-pack·wasm-opt 작업이 모두 종료됐는지 확인한 뒤
  사용하지 않는 정확한 `incremental` 하위 캐시 경로만 삭제하고 목록·확보 공간을 기록한다.
  target 전체·프로필 디렉터리·실행 파일·`deps`·`.fingerprint`와 다른 작업의 산출물은 보존한다.
  이 증분 캐시 정리와 별도로 검토 종료 시 `target/pr-review/debug` 전체를 정리한다.
- `rhwp-studio` 개발 서버에서 Rust/WASM 변경을 확인할 때는 반드시 **저장소 루트
  (`scripts/`·`pkg/`·`rhwp-studio/`가 함께 있는 디렉터리)**에서
  `CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" scripts/wasm-pack-locked.sh --target web --out-dir pkg`를
  실행한다. `rhwp-studio/` 안에서 실행하면 wrapper 경로와 출력 `pkg/`가 모두 달라져 실패하거나
  개발 서버가 이전 bundle을 읽는다. Vite의 기본 `@wasm`은 저장소 루트 `pkg/`를
  직접 읽는다. `public/`을 직접 제공하는 배포 경로는 빌드 뒤 `scripts/sync_studio_wasm.py`로
  명시적으로 동기화한다. 브라우저 새로고침 뒤 실제 수신 WASM의 SHA-256을 빌드 산출물과
  대조하고 동작을 확인한다. target 산출물만 만든 상태는 Studio 반영 검증이 아니다.

## 수정 전에 확정할 것

- HWP/HWPML/HWPX 처리는 휴리스틱 대신 해당 버전 사양의 단위·속성·계산 규칙과 원본
  저장값을 따른다. 실제 결과와 다르면 원본 바이트·참조 구현·독립 한컴 출력으로 확인하고,
  사양 오류가 입증되면 원문 PDF를 보존하면서 사양 설명본·정오표·매뉴얼을 함께 수정한 뒤
  구현을 재검증한다. 임시 휴리스틱으로 불일치를 우회하거나 확인된 사양 오류의 문서 정정을
  생략하지 않는다. [공통 처리 절차](mydocs/manual/codex/docs_and_git_workflow.md#사양-우선과-실제-결과-불일치-처리)를 따른다.
- 기존 이슈·회귀 실패는 [해결 PR의 선행 분석](mydocs/manual/codex/docs_and_git_workflow.md#기존-이슈와-해결-pr의-선행-분석)부터 한다.
  이슈 전체 논의, 원 PR과 실제 통합·메인터너 보정, 독립 기대값·수정 전후 증거를 읽고 현재
  base/head와 대조한다. 여러 실패와 리베이스 반영 기능도 각각 확인한 뒤 코드·기대값·골든을 판정한다.
  필수 근거·보정·재검증을 완료하지 않은 항목은 PR 제출 전에 해결한다. `미검증` 기록이나 범위 밖·
  별도 이슈 분류만으로 승인된 작업을 완료 처리하지 않는다.
- 회귀 테스트는 실행 시스템에 특정 글꼴이 설치돼 있다는 가정에 의존하지 않는다. 글꼴이
  없는 환경에서도 검사할 수 있게 작성하고, 글꼴 프로그램 자체를 검증해야 할 때만 저장소에
  포함된 라이선스 확인 테스트 자원을 명시적으로 공급한다. 설치 여부에 따라 검사를 조용히
  건너뛰지 않는다. 독립 Print 시각 측정에 사용한 글꼴 환경은 별도로 기록한다.
  전체·집중 회귀는 [최소 글꼴 환경](mydocs/manual/pr_review/local_validation.md#회귀-테스트의-최소-글꼴-환경)에서 실행하고 실제 노출된 글꼴을 확인한다.
  macOS 격리 프로필은 공식 테스트 fixture(예: `ttfs/redistributable/happiness-sans/HappinessSansVF.ttf`)의
  실제 읽기를 허용하고 개인 글꼴은 차단한다. 전체 컴파일 전에 양쪽 파일 접근과 글꼴 노출 목록,
  `review_font_preflight.py isolated`의 성공을 확인한다.
  보호문서 일괄 실행 계획에는 `linked_images`도 이관한다. `sample10` WASM의 연결 그림 3개를
  전쪽 실행 전에 확인하며 [Visual Sweep 지침](mydocs/manual/verification/visual_sweep_guide.md)을 따른다.
  OTF를 포함한 글꼴 파일은 출처·라이선스·재배포 권한과 필요한 고지 절차를 확인하기 전에는
  저장소나 배포물에 넣지 않는다. 시스템에 설치돼 있다는 사실은 배포 허가가 아니다.
- 새 회귀 테스트 파일은 **첫 줄부터** 실제 시각 측정 결과와 근거를 주석으로 기록한다.
  Rust 파일은 `//!` 모듈 문서 주석을 사용하며 첫 줄에 관계형 또는 고정형을 구분해 적는다.
  다음 줄에 주석 갱신의 날짜·시각·시간대를 기록하고, 기존 파일에 처음 추가할 때는 Git에서
  확인한 직전 파일 변경 커밋의 시각과 SHA도 적는다. 측정 시각과 구분하고 추정하지 않는다.
  실제 assertion을 확인해 관계형과 고정형을 구분하고 두 검사가 함께 있을 때만 둘 다 적는다.
  비교 대상 사이의 관계는 관계형, 독립 절대 좌표·고정 영역·쪽수·golden 기대값은 고정형이다.
  실제 페이지의 절대 px 좌표·고정 영역은 Native/fresh WASM 양쪽 raw 98% 이상과 독립 PDF
  확대 판독을 완료한 경우에만 ±2px로 고정한다. 양쪽이 100.00%로 표시되는 페이지는
  독립 좌표를 ±1px로 고정할 수도 있으며, 이는 선택 사항이다. 유형 표기는 조건을 면제하지 않는다.
  이어서 측정일·raw 측정 방법과 DPI·대상 쪽의
  Native/fresh WASM 각각의 수치·전체 쪽수와 두 경로의 전쪽 최저값·정식 증거 경로를 적는다.
  여러 원본은 각각 구분하고, 미측정 수치를 추정하지 않는다. 형식과 확인 사항은
  [회귀 테스트 파일 첫머리의 측정 근거](mydocs/manual/pr_review/visual_fixture_evidence.md#회귀-테스트-파일-첫머리의-측정-근거)를 따른다.
- 렌더링·조판·페이지 배치 변경의 새 회귀 테스트나 fixture/golden은 같은 원본·독립 한컴 PDF의
  Native/fresh WASM Visual Sweep에서 검증 범위의 **최저 일치율이 90% 이상**일 때만 추가한다.
  관련 모든 페이지·fixture·출력 경로 중 하나라도 90% 미만이거나 측정 불가이면 추가를 보류하고
  실제 출력을 먼저 개선한다. 쪽수 검사는 전체 페이지를 비교한다. 평균값·글꼴 예외·CI 통과로
  대신하지 않는다. 기존 검사·파일의 이관은 아래 별도 이슈 절차로 처리한다. 세부 증거는
  [회귀 추가 선행 조건](mydocs/manual/pr_review/visual_fixture_evidence.md#렌더링-회귀-테스트-신규-추가의-시각-검증-선행-조건)을 따른다.
- 이슈의 실제 입력, 기대 결과, 수정 범위와 비범위를 확인한다. 구현 결과를 보고 기대값을
  역으로 정하지 않는다. 사양, 유효한 기준 문서 또는 독립적인 기존 계약으로 정답을 정한다.
- 관련 기존 회귀 테스트도 잘못된 기대값을 고정했을 수 있다. 독립 PDF와 수정 전·후 Visual Sweep으로
  [기대값의 적절성](mydocs/manual/pr_review/visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)을 확인하고 실제 회귀·기대값 오류·미검증을 구분한다.
  새 회귀를 등록할 때도 같은 원본·동작의 기존 검사를 함께 정리한다. 잘못된 기대값은 수정하고,
  잘못된 전제나 유효한 검증 목적이 없는 assertion은 근거와 보호 범위를 확인해 제거한다.
  잘못된 기존 검사를 둔 채 새 검사만 추가하지 않는다. 정확한 검사와 시각 선행 조건은 유지한다.
  실패한 렌더링·페이지 검사는 **원 회귀 테스트의 원본 입력 출력 보정 → 버전에 맞는 독립 한컴
  Print PDF와 Native/fresh WASM Visual Sweep에서 관련 모든 페이지가 90% 이상인지 확인 →
  독립 기대값에 따라 필요한 회귀 검사 변경** 순서를 따른다. 쪽수 검사는 전체 페이지를 비교한다.
  90% 미만·측정 불가이면 기대값·baseline 갱신은 보류한다. **SHA를 고정한 `upstream/devel`에서
  이미 90% 미만인 원본에 등록되어 있던 회귀 검사**가 부적합한 경우에만 같은 원본·증상의 기존 이슈 등록 여부를 먼저 확인하고
  해당 검사와 HWP/HWPX/PDF를 활성 검증 경로에서 제거·이관한다. 같은 원본·독립 Print PDF의
  base/head 비교로 기존 미달과 현재 수정의 회귀를 구분한다. 현재 수정으로 발생한 회귀는 구현을
  고치며, base가 미검증이면 이관 판정을 보류한다. 해당 이슈에서 보정·90% 이상·확대 판독을
  충족한 뒤 관계형 회귀로 복원한다.
  [별도 이슈 이관](mydocs/manual/pr_review/visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)을 따른다.
  정확한 기존 검사는 유지하고 구현을 고친다. 기여자·메인터너·콜라보레이터 모두 적용하며,
  사용자가 승인한 메인터너 보정도 이 선행 조건을 면제하지 않는다. 정확히 90%는 통과한다.
현재 브랜치에서 전쪽 Native/fresh WASM 최저 90% 이상·독립 PDF 쪽수 일치·직접 판독을
확인한 문서는 실패 검사를 먼저 재검토한다. **쪽수 검사도 포함**하며, 잘못된 px·고정 영역·과거
쪽수 핀은 문단·줄·개체 소속, 내용 순서·보존·포함·겹침 관계로 수정한다. 정확한 독립 기대값은
유지하고 구현을 고친다. 이미 보정한 문서는 과거 base 미달이나 이슈 등록만으로 제거하지 않는다.

전쪽 Native/fresh WASM 검증과 직접 판독을 마친 **현재 보정 대상 문서**는 기존 회귀가
통과 중이어도 그 문서를 사용하는 절대 px 좌표·고정 영역 검사를 확인하고 관계 검사로
바꾼다. 다만 완료된 페이지의 Native/fresh WASM `silhouette_raw_match_percent`(색상 경계 보정 전2px 실루엣 일치율)이 각각 98% 이상이고
독립 PDF와 직접 확대 판독까지 완료됐으면, 해당 쪽의 독립 기대 좌표를 ±2px 오차로 유지·추가할 수 있다.
양쪽 raw가 소수 둘째 자리에서 각각 100.00%로 표시되는 쪽은 ±1px도 선택할 수 있다.
100.00%라는 이유만으로 좌표 검사나 전쪽 검사를 의무화하지 않는다.
좌표 검사 자격은 해당 페이지에서 판정하며 PR 제출에는 위 전쪽 시각 기준을 적용한다.
[페이지별 px 회귀 조건](mydocs/manual/pr_review/visual_fixture_evidence.md#완료-페이지의-98-이상-실루엣과-px-좌표-회귀)을 따른다.
문서마다 변경한 핵심 위치를 보호하며, 같은 핵심 동작을 검증할 수 있는 완료 페이지는
Native/fresh WASM 양쪽 raw 일치율의 최솟값이 **100% → 99%대 → 98%대**인 순서로 우선 선정한다.
표 시작·이어받기·종료·후속 본문·수식·각주 등 해당 변경의 중요한 경계도 검사에 포함한다.
고정한 쪽은 양쪽 98% 이상을 유지해야 한다. 100%로 개선은 허용하며 98% 미만으로 떨어지면 회귀로 판정한다.
대상 문서의 원본 경로를 따라 검사·공용 corpus 참조를 확인하며 다른 문서로 범위를
확장하지 않는다. 기존 검사 함수 안에서 쪽 소속·내용 순서·누락·중복·포함·겹침을 보호하고,
독립 PDF 쪽수 대조에는 대응 내용 보존을 함께 검사한다. 원본 글자모양·셀 속성에서 계산한
크기와 실제 줄·개체의 포함 또는 비율 관계는 유지할 수 있다. 소스 단위를 px로 환산했다는
이유만으로 이 원본 계약을 제거하지 않는다. 변경 보고에는 기존에 이미 관계 검사였던 범위,
실제로 교체한 핀, 새로 보완한 내용 관계와 재사용한 시각 증거를 구분해 기록한다.

미달 문서는 **같은 원본·같은 미해결 범위가 기존 이슈에 등록되어 있는지 먼저 확인**한다.
등록되어 있으면 제거 전 검사 모듈 전체를 helper와 함께 `.rs.txt`로 보존하고, source commit·Git blob·
SHA-256·이전/보존 경로·활성 유지/제거 목록·복원 조건을 기록한다. 입력·PDF·검증 근거를 해당 이슈에
연결한 뒤 해당 회귀 함수·assertion·baseline/manifest 및 자동 수집 참조를 제거하고 남은 검증을 계속한다. 원본·PDF와 범위 밖의 정상 검사는 보존한다. 관련 이슈가 없을 때만
별도 이슈를 등록하며, **개인의 작업 이슈를 공통 이관 대상으로 자동 지정하지 않는다.**
상세 판정·기록은 [기존 기대값 재검토](mydocs/manual/pr_review/visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)와
[기존 이슈 확인·처리](mydocs/manual/pr_review/visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)를 따른다.

- 증상이 발생한 계층과 원인을 추적한다. 렌더링·조판 수정과 그 PR review에는
  [공통 조판 원칙](AGENTS.md#조판-수정과-검토-원칙)을 적용한다.
- 특별한 예외 상황을 제외하고 원인은 공통 로직에서 수정한다. 예외는
  [구현 근거와 범위](AGENTS.md#구현-근거와-범위)의 독립 근거·적용 범위·반례·검증 조건을 따른다.
- 저장 조판 정보를 바꾸면 [유효성 확인](AGENTS.md#저장-조판-정보의-유효성-확인)을 구현 전에 수행하고
  입력 생성 방식·독립 기준·관측값을 기대 결과에 연결한다.
- 성공 사례뿐 아니라 변경 조건이 적용되면 안 되는 반례와 관련 경계를 정한다.
  일반/특수 객체 혼재, 반복 호출, 빈 값/누락 값, 저장 후 재열기처럼 해당 수정에 필요한 사례를 고른다.
- 좌표·높이를 바꿀 때는 [소비 지점 확인](AGENTS.md#좌표높이-변경의-소비-지점-확인)을 실행한다.
  측정 helper에서 멈추지 말고 실제 paint 직전 원점 선택까지 따라가며, 그 사이 상태를 혼동하는
  조건을 찾는다. 예를 들어 `가시 글자 없음`이 `줄 점유 높이 없음`을 뜻하는지 대조한다.

## 구현과 검증의 완료 기준

- 한 번만 처리할 데이터는 실제 소유 범위에서 한 번 처리하며 내부 반복문마다 초기화하지 않는다.
- 파서와 저장 변경에서는 null, 빈 문자열, 0, 참조 번호를 구별한다. 문자열 길이의 바이트/UTF-16
  단위, 재귀 깊이와 자원 제한, round-trip 보존을 관련 계약에 맞춰 다룬다.
- 실물 문서 회귀는 쪽·영역별 문단/개체 소속, 순서·누락·중복, 번호 보존을 검사한다.
  위 페이지별 98% 이상 조건을 충족하지 않은 신규 검사와 기존 검사의 변경은 화면의 절대 px 좌표·고정 px 영역으로 대상을 선택하거나
  전체 SVG 해시로 잠정 배치를 고정하지 않는다. 배치 결함은 셀 내부
  포함·앞뒤 순서·겹침 같은 관계를 검사하고 실제 위치와 모양은 독립 PDF의 Visual Sweep으로
  확인한다. 기존 px 고정 검사를 관계 검사로 바꾸는 경우에도 위 90% 선행 조건을 먼저 충족한다.
  기존 검사는 승인된 검토 범위에서 근거를 남겨 교정하며 일괄 제거하지 않는다.
- 회귀 테스트는 수정 전 결함을 드러내고 수정 후 독립적인 기대 결과를 만족해야 한다.
  fixture 누락 시 조용히 return하거나 실행 대상이 0건인 결과를 통과 증거로 삼지 않는다.
- 위 소비 경로에서 찾은 반례는 제출 전에 정식 `tests/cases/` 검사로 실행한다. 정상 입력의
  Top/Center/Bottom만 통과한 결과로 빈 줄 등 다른 상태의 원점 선택까지 검증했다고 쓰지 않는다.
  완료 보고에는 실제 검사 이름과 수정 전후 결과를 연결한다. CI 녹색은 누락한 assertion을 대신하지 않는다.
- 렌더링의 공통 결과·반례 검증·baseline 변경 근거는 위 공통 조판 원칙을 따른다.
  차트 변경은 종류와 축 등 해당 변경이 주장한 의미도 직접 확인한다.
- **90% 이상은 시각 완료 판정 전체가 아니다.** 독립 한컴 Print PDF와 변경 전·후 Native/fresh WASM의
  같은 영역을 같은 배율로 확대해 수식 기호·장평·정체/이탤릭·기준선·첨자·화살표·장식과 관계 기호
  양쪽·앞뒤 본문·보기 번호·탭·줄 사이 간격을 확인한다. 변경 영역·알려진 차이·사용자 지적 영역을
  반드시 포함하고 점수와 직접 판독을 별도로 기록한다. 결함이 보이면 점수 통과로 면제하지 않고
  출력 보정·재검증 후 회귀 추가/변경·완료·승인 여부를 판정한다. 기여자·메인터너·콜라보레이터와
  승인된 보정 모두 [90% 통과 후 확대 판독](mydocs/manual/pr_review/visual_fixture_evidence.md#90-통과-후-수식간격의-확대-판독)을 따른다.
- 조판·렌더링 영향 변경은 파일 경로와 관계없이 Native/fresh WASM Visual Sweep·TSV를 반드시 실행한다.
  편집 command·parser·model·serializer도 실제 조판 소비 경로에 영향을 주면 적용한다.
  기준 PDF는 저장 버전에 맞는 한컴 [Print 출력 계약](mydocs/manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)을 따른다.
  편집 변경은 동일하게 편집한 저장본을 Print 출력한다. PDF 부족은 미검증이며 비해당이 아니다.
  작업 중 TSV·실행 로그·중간 JSON은 ignored `output/pr-review/<id>/`에 보존한다.
  최종 제출용 TSV는 PR 본문에 파일별 `tsv` 코드 블록으로 전체 원문을 넣을 수 있다.
  본문 크기 제한에 걸리면 원본을 `mydocs/pr/assets/issue_<이슈번호>/<문서이름>_silhouette.tsv`
  등에 바이트 그대로 복사해 커밋하고 정확한 head SHA의 raw 다운로드 링크로 제출한다.
  Native/fresh WASM과 base/후보는 하위 폴더나 파일명으로 구분한다. 실행 로그·중간 JSON은 커밋하지 않는다.
  [TSV 원본 보존·링크](mydocs/manual/verification/visual_sweep_guide.md#tsv-원문-본문-삽입과-저장소-링크)를 따른다.
- 페이지별 TSV 명령·저장 위치는 [「실루엣 보조값만 빠르게 TSV 산출」](mydocs/manual/verification/visual_sweep_guide.md#실루엣-보조값만-빠르게-tsv-산출)를 따른다. Native/fresh WASM 예제를 각각 실행한다.
  검증 대상 전체 페이지의 Native/fresh WASM TSV에서 최저값·98% 미만·누락 쪽을 기록하고,
  미달/구조 차이/대표 경계만 비교 PNG를 추가 생성해 직접 판독한다. 대표 PR 이미지 제출은 유지한다.
  실루엣 계산 방법·이진화 원값·색상 경계 대조 픽셀 수도 함께 기록한다.
  TSV 성공·`not_evaluated`만으로 승인하지 않으며 각주 수량·문단 소속·누락·중복·전체 쪽수를 별도 검증한다.
  기존 PNG 재사용 결과와 최신 코드 재출력을 구분하고 입력 해시·빌드/글꼴 출처를 보존한다.
- **렌더링 변경은 [Visual Sweep](mydocs/manual/verification/visual_sweep_guide.md)으로 검증한다.**
  PDF 비교에는 Native와 fresh WASM의 인쇄 프로필을 사용한다. 빈 누름틀 안내문은
  출력 단계에서 제외하고 실제 입력된 본문은 비교한다. 프로필과 증적 기록 방식은
  [인쇄 프로필 절](mydocs/manual/verification/visual_sweep_guide.md#pdf와-같은-인쇄-프로필)을 따른다.
  외부 기여자는 [CONTRIBUTING.md의 렌더링 PR 제출 절차](CONTRIBUTING.md#메인터너-검토-기록과의-구분)에 따라
  원 PR을 생성·갱신하기 전에 제출할 code head의 영향 페이지를 캡처한다. 대표 review·overlay PNG를
  안정 경로에 커밋하고, 원 PR 본문에 그 head의 repository·SHA로 고정한 raw URL의 실제
  `![...](...)` 이미지 두 종류와 입력·기준 PDF·페이지·결과를 넣는다. 게시 후 본문과 이미지를
  실제 PR 화면에서 확인한다. 증적이나 기준 PDF가 없으면 제출 완료로 표시하지 않는다.
  동일 입력·페이지의 기준 PDF와 수정 전후 Native/fresh WASM 출력을 비교하고, compare·standalone
  overlay·review를 산출해 직접 연다. 표 외곽·앞뒤 문단·줄바꿈·겹침·누락 등 변경 주장을 판독한다.
  실행한 source SHA·입력/PDF·페이지·명령·대표 PNG와 남은 차이를 기존 결과보고에 연결한다.
  reviewer가 실제 결과를 열어 볼 수 있게 대표 review·overlay PNG를 PR 본문에 Markdown 이미지로
  표시한다. 경로·임시 output·review 문서 링크만으로 대신하지 않고, PR head repository와 정확한
  head SHA로 고정한 raw URL을 사용한다. code head가 바뀌면 캡처와 본문 URL도 갱신한다.
  원 PR의 시각 review·comment는 첫 게시부터 그 PR이 주장한 문서·페이지별 review·overlay 이미지를
  정확한 commit SHA의 raw URL로 표시한다. 게시 전 입력·페이지·이미지 응답·해시를 대조하고 게시 후
  본문과 표시를 재확인한다. 증적이 없으면 준비할 때까지 게시를 보류한다. [comment 정본](mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)을 따른다.
  코드 변경 뒤에는 영향 페이지를 다시 캡처하며, CI 녹색·자동 픽셀 점수만으로 대체하지 않는다.
  `scripts/visual_sweep.py`의 색상 경계 보정 전2px 내용 실루엣 일치율이 대표 review PNG 중 하나라도
  90% 미만이거나 측정 불가이면 새 PR을 만들지 않고 이미 열린 PR은 승인·통합하지 않는다. 기여자가 자기 branch에서
  원인을 재검토·수정하고 새 head에서 gate를 통과한 뒤에만 PR을 생성·갱신한다. reviewer는 보류를 기록하며
  메인터너 보정으로 대신하지 않는다.
  같은 원본·출력 환경의 한컴 PDF와 rhwp **전체 페이지 수**가 다르면 영향 쪽의 점수가
  통과해도 PR을 재검토한다. 누락·추가된 쪽의 시작 경계와 앞뒤 내용을 확인해 원인을 고치고,
  새 head의 페이지 수와 시각 증적을 다시 검증한다. 글꼴 예외는 페이지 수 차이를 면제하지 않는다.
  차트가 OLE 컨테이너에 있어도 편집 가능한 `c:chartSpace`가 있으면 일반 OOXML 차트
  경로로 그린다. 미리보기는 값·레이블의 정본이 아니며, 레거시 `Contents`는 별도
  파서의 지원 범위로 분류한다. 차트 변경은 값축·범주·계열·백분율·데이터 레이블과
  차트 뒤 캡션 위치를 한컴 PDF에서 확인하고, 값 변경 후 낡은 미리보기 반례를 검사한다.
  상세 분류는 [차트 OLE v1 경계](mydocs/tech/chart_ole_v1_boundary.md)를 따른다.
  검증 대상 TSV의 한 페이지라도 **90% 미만** 또는 측정 불가이면 작성자가 자기 branch에서
  원인을 재검토·수정하고 새 head로 재실행한다. 정확히 90%는 자동 검사 하한을 충족하며,
  제출에는 위의 전쪽 98% 기준을 적용한다.
  동일한 글꼴을 확보해 적용할 수 없고 그 글꼴 차이만 남았다면 [PR 제출 예외 계약](mydocs/manual/verification/visual_sweep_guide.md#해결-불가능한-글꼴의-pr-제출-예외)의
  JSON 증거를 `--font-mismatch-evidence`로 기록해 `font_mismatch_exception`으로 90% 미만이어도 제출할 수 있다.
  측정 불가·쪽수 불일치·배치 차이는 면제하지 않는다.
  PDF와 rhwp의 표 괘선·문단 시작·그림 경계를 같은 좌표계에서 대조하고 위치 차이는 먼저 고친다(#7359 p14).
  `RHWP_FONT_PATH`의 모든 경로가 존재하고 입력 face를 공급하는지 확인한다. 존재하지 않는 과거 font
  경로의 fallback은 예외가 아니라 올바른 글꼴 공급으로 재실행할 사유다.
  동명 전체판·소형판의 실제 사용 글리프와 폭을 확인하고 필요한 원본 프로그램 하나를 기준·후보에 공급한다.
  [동명 글꼴과 실제 사용 글리프 확인](mydocs/manual/verification/visual_sweep_guide.md#동명-글꼴과-실제-사용-글리프-확인)을 따른다.
  직접 판독에서 큰 차이가 남으면 비용이 큰 전체 회귀를 시작하기 전에 원인을 수정하고 다시
  캡처한다. 작은 정렬 불변식의 PASS로 외곽선·뒤 문단·줄바꿈 차이를 승인하지 않는다.
  기준 입력을 재생성할 때는 기존 실패 입력을 보존하고 바뀐 저장 정보를 공개하며, 새 입력의
  시각 일치를 원본의 일치로 보고하지 않는다.
  유효한 기준 PDF가 없거나 합성 입력 자체의 출력이 비정상이면 그 한계를 기록하고 시각 일치
  완료를 선언하지 않는다. 증적 보존은 위 공통 원칙과 시각 증적 정책을 따른다.
- 분할·이어받기 변경은 [경로·컷·높이·종료 입증](AGENTS.md#분할이어받기-변경의-입증)을 제출 전
  수행한다. helper를 공유했다는 설명 대신 일반/특수 호출 분기와 실제 소비·예약·배치 값을 대조한다.
  목표 셀뿐 아니라 앞뒤 조각과 다음 내용의 보존을 먼저 작은 테스트·Visual Sweep으로 확인한다.
- 완료 보고 전에 [구현 주장과 검증 증거의 대조](AGENTS.md#구현-주장과-검증-증거의-대조)를 수행한다.
  증적의 존재뿐 아니라 실제 검사 항목이 PR 본문의 주장을 입증하는지 확인한다. 부족한 필수 근거는
  자료 확보·추가 실행으로 보완하고 보정·재검증까지 완료한 뒤 PR을 제출한다. 메인터너 보정에도 적용한다.
- 공식 기준 PDF는 한컴 2020·2024의 `Hancom PDF` 인쇄본을 기본으로 수용한다.
  MCP가 인쇄 오류를 검출해 같은 엔진의 검증된 PDF 저장본을 반환하면
  [한컴 Print 버그 예외](mydocs/manual/verification/visual_verification_governance.md#한컴-print-오류-시-mcp-대체-저장본-수용)를 기록하고 Visual Sweep을 계속한다.
  전쪽 TSV·쪽수·일치율·확대 판독 기준은 유지한다. Cairo 출력은
  원본 저장 제품에 맞는 MCP 엔진으로, `Creator: Hwp 2022` 출력은 MCP 2024로 다시 인쇄한다.
  일반 기여자는 한컴 2020 또는 2024에서 직접 인쇄한 PDF와 원본 HWP/HWPX를 함께 첨부한다.
  [기준 PDF 재사용·재출력](mydocs/manual/pr_review/visual_fixture_evidence.md#35-시각-검증-원칙) 절차를 따른다.
  [시각 증적 정책](mydocs/manual/pr_review/visual_fixture_evidence.md)에 따라
  보존용 증거와 임시 로그/중간 산출물을 분리한다.
- 작성자 검증은 CONTRIBUTING의 현재 범위별 게이트를 충족한다. Rust 변경을 native Clippy와
  focused test만으로 완료하지 않는다. 메인터너의 기존 증거 재사용 여부는 review 절차로 판정한다.
- 검증한 source SHA, 명령, 결과와 미실행/중단 항목을 구분한다. 검증 뒤 코드 변경은 이전 결과에
  포함하지 않는다. 생성 suite/manifest와 진단 로그를 source 변경처럼 stage하지 않는다.
- 남은 실패와 지원하지 않는 범위를 숨기지 않는다. 부분 해결이면 issue 전체를 닫지 않으며,
  로컬 검증 완료, 최신 head CI 완료와 merge 승인도 각각 구분한다.

## 프로젝트와 아키텍처

rhwp는 Rust로 HWP/HWPX/HWP3 문서를 읽고 편집·렌더링하며 WebAssembly에서도 동작하는 문서 엔진이다.
모든 포맷 파서는 공통 `Document` IR을 반환한다.

[파서 아키텍처](mydocs/tech/parser_architecture.md)에 따라 HWP3 전용 해석은
`src/parser/hwp3/`에서 끝낸다. 렌더러, 레이아웃, 문서 코어에 HWP3 전용 분기를 추가하지 않는다.

## 작업별 진입점

- GitHub Actions, 저장소 설정, branch protection과 runner:
  [github_operations.md](mydocs/manual/github_operations.md)
- 문서와 Git: [docs_and_git_workflow.md](mydocs/manual/codex/docs_and_git_workflow.md)
- 로컬 빌드와 WASM: [dev_environment_guide.md](mydocs/manual/dev_environment_guide.md)
- 메인터너 변경 범위별 검증: [local_validation.md](mydocs/manual/pr_review/local_validation.md)의 4.3
- CLI: [cli_commands.md](mydocs/manual/cli_commands.md)
- 시각 검증: [verification/README.md](mydocs/manual/verification/README.md)
- Studio UI 명칭과 CSS 접두어:
  [rhwp_studio_ui_conventions.md](mydocs/manual/rhwp_studio_ui_conventions.md)
