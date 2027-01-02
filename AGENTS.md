# rhwp 작업 지침

이 파일은 저장소 안에서 재현 가능한 작업 부트스트랩이다. 세부 절차는 아래 권위 문서를 우선한다.

> **에이전트 진입점**: rhwp 를 도구로 부리는 에이전트는 루트 [`llms.txt`](llms.txt)와
> [에이전트 지식 지도](mydocs/manual/agent_knowledge_map.md)에서 시작한다.

## 문서 로딩 순서

1. `CLAUDE.md`
2. Codex는 프로젝트 메모리 덤프 `mydocs/manual/codex/MEMORY.md`
3. `mydocs/README.md`
4. 작업 성격에 맞는 `mydocs/manual/README.md` 또는 `mydocs/tech/README.md`
5. GitHub Actions·저장소 설정·branch protection·cache·runner 운영은
   `mydocs/manual/github_operations.md`
6. 개발·문서·Git 작업은 `mydocs/manual/codex/docs_and_git_workflow.md`
7. PR 검토·merge·후속 처리는 `mydocs/manual/pr_review_workflow.md`를 먼저 읽고,
   `mydocs/manual/pr_review/README.md`의 선택표가 지정한 기본·보조 자식 문서를 작업 전에 모두 읽는다.
   rhwp 첫 외부 contributor PR이면
   `mydocs/manual/pr_review/first_time_contributor.md`를 추가로 읽는다.
8. 로컬 빌드·WASM 검증은 `mydocs/manual/dev_environment_guide.md`,
   변경 범위별 검증 게이트는 `mydocs/manual/pr_review/local_validation.md`의 4.3
9. CLI 작업은 `mydocs/manual/cli_commands.md`
10. 시각 검증은 `mydocs/manual/verification/visual_verification_governance.md`와 `mydocs/manual/verification/visual_sweep_guide.md`

더 구체적인 문서가 이 요약과 다르면 그 문서를 따른다.

## Studio 브라우저 검증

- 작업지시자가 Windows Chrome을 열어 두었거나 화면 확인을 요청하면
  [CDP 가이드](mydocs/manual/e2e-cdp.md#21-wsl2에서-windows-chrome에-연결)를 따른다.
  WSL2에서는 먼저 `curl.exe`로 Windows의 `/json/version`을 확인한다.
  Windows에서만 응답이 오면 Windows용 `node.exe`로 연결한다.
  `WSLENV`로 `CHROME_CDP`와 `VITE_URL`을 전달하고 `--mode=host`를 명시한다.
  테스트 전용 프로필과 루프백 주소를 사용하고, 검사가 연 탭만 닫는다.
- 화면 확인이 필요 없는 자동 검사는 [로컬 headless 모드](mydocs/manual/e2e-cdp.md#23-headless-모드-ci용)로 실행한다.
  호스트 연결이 실패하면 [연결 진단 결과](mydocs/manual/e2e-cdp.md#cdp-연결-실패)를 남긴다.
  실행 모드별로 통과·실패·건너뛴 항목을 구분하고, 호스트에서 확인하지 못한 동작을 명시한다.
- 기능 검사는 개발 서버(기본 7700), Lighthouse 측정은
  [배포 빌드 확인 서버](mydocs/manual/dev_environment_guide.md#studio-production-확인-환경-11365)(7701)를 사용한다.
  커밋 전에 `git diff --cached --name-only`로 Chrome 프로필과 임시 산출물이 섞이지 않았는지 확인한다.

## 공통 원칙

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
- 구현 전에 관련 이슈, 기존 계획·보고서·트러블슈팅을 확인한다.
- Studio의 신규 메뉴·툴바·대화상자·상태 문자열은 한국어와 영문 카탈로그를 같은 변경에 함께 추가하고 실제 두 언어의 표시·동작을 검증한다. 내부 값과 문서 내용은 보존한다. [i18n 지침](rhwp-studio/src/i18n/README.md#신규-메뉴ui-추가-시-필수-검토)을 따른다.
- **이슈 개선 착수 시 해당 GitHub 이슈의 담당자(assignee)를 지정하고 다시 조회해 확인한다.**
  상태 확인·일괄 분류에서 개선으로 전환할 때도 적용한다. 기존 브랜치에서 이어서 작업하거나 한
  브랜치에서 여러 이슈를 해결할 때도 실제 개선하는 이슈마다, 원인 조사·구현을 시작하기 전에
  [이슈 작업 절차](mydocs/manual/codex/docs_and_git_workflow.md#issue-workflow)에 따라 처리한다.
- 기존 이슈·회귀 실패는 코드나 기대값을 바꾸기 전에 **원 해결 PR → 통합·메인터너 보정 커밋 →
  독립 검증 근거**를 추적하고 현재 base/head와 대조한다. 여러 실패는 각각 확인하며, 리베이스로
  반영한 기능도 포함한다. 기여자·메인터너·콜라보레이터 모두
  [기존 이슈와 해결 PR의 선행 분석](mydocs/manual/codex/docs_and_git_workflow.md#기존-이슈와-해결-pr의-선행-분석)을 따른다.
- 승인된 작업 범위의 필수 항목은 근거 확보·보정·실제 재검증까지 완료한 후 PR을 제출한다.
  `미검증` 기록이나 범위 밖·별도 이슈 분류로 완료를 대신하지 않는다. 미해결 필수 항목이 남으면
  PR 생성·승인·통합을 보류하고 해결을 계속한다.
- 사용자 또는 다른 도구가 만든 변경은 임의로 되돌리거나 삭제하지 않는다.
- 작업 브랜치는 최신 `upstream/devel`을 기준으로 만들고, 일반 변경은 PR로 통합한다.
- 로컬 `devel`이 최신 `upstream/devel`과 일치하면 기본 작업공간에서 비교용 빌드를 만들어 `output`에
  고정하고, 비교용 임시 worktree 생성을 생략한다. [기준 빌드 보존 절차](mydocs/manual/pr_review/local_validation.md#최신-devel-비교용-빌드-보존)를 따른다.
- 새 PR 준비·생성 전에는 본인 계정의 열린 PR을 먼저 확인한다. **이미 리뷰어가 지정된 PR은
  우선 처리 대상에서 제외**하고 임의로 갱신하지 않는다. 나머지 기존 PR의 lint를 포함한
  모든 CI 실패·오류를 신규 PR보다 우선 해결한다. 충돌·base 문제는 최신 `upstream/devel`로 rebase해 보정·커밋·
  재검증하고, 같은 PR의 최신 head CI와 충돌 해소를 확인한 뒤 신규 PR을 진행한다.
  **제출 후보와 리뷰어가 지정되지 않은 본인 열린 PR 전체(Draft 포함)의 병합 시뮬레이션도
  생성 전에 완료한다. 충돌·실행 실패·미확인이 있으면 새 PR을 제출하지 않는다.** 이미 리뷰어가
  지정된 PR은 작업 중인 대상으로 보아 자동 갱신과 병합 시뮬레이션 모두에서 제외한다.
  메인터너 보정 요청, 다른 작업 보존과 원격 승인 조건은
  [새 PR 생성 전에 확인할 항목](mydocs/manual/codex/docs_and_git_workflow.md#새-pr-생성-전에-확인할-항목)을 따른다.
- 이슈 작업 브랜치는 **`task/<이슈번호>-<영문 설명>`**으로 명명한다.
  예: `task/8153-handbook-raw100`. 이슈 번호 생략·날짜 대체·임의 접두사를 사용하지 않는다.
  세부 적용 범위는 [브랜치 명명 규칙](mydocs/manual/codex/docs_and_git_workflow.md#branch-and-pr-rule)을 따른다.
- 외부 PR 단독 검토는 `review/pr-<원 PR번호>-<설명>`, 다수 PR 체리픽 통합은
  `review/integration-<대표 이슈번호>-<설명>`을 사용한다. 대표 이슈가 없으면 이슈 번호 대신
  `YYYYMMDD`를 쓴다. 원본 head 보존·SHA 기록 등은
  [체리픽 통합 브랜치 명명](mydocs/manual/codex/docs_and_git_workflow.md#외부-pr-검토와-체리픽-통합-브랜치-명명)을 따른다.
- **PR 제출 전에는 [로컬 사전 검증](mydocs/manual/pr_review/local_validation.md) 4.3과 해당 보조
  절차의 필수 검증을 빠짐없이 완료한다.** 기여자·메인터너·콜라보레이터 모두 적용한다. 실패·미실행
  항목을 PR CI에 넘기거나 Draft로 우회하지 않는다. 일반 제출은 검증을 완료한 Open PR이다.
  Draft는 조기 설계 논의·WIP 공유 등 특별한 목적과 작업지시자의 명시적 Draft 지시가 있는 경우만
  허용하며 목적·미완료 항목·완료 계획을 기록한다. 번호 확보·CI 대기는 예외 사유가 아니다.
- 저장 필드나 레코드 배치를 바꾸는 파서·직렬화기 변경은 이전 rhwp 릴리스의 저장본도 배치별로
  검증한다. 새 코드에서 읽기·편집·재저장·재열기 뒤 필드가 보존되는지 확인하고 이전 저장 버전 또는
  커밋을 기록한다. [반복 저장 검증](mydocs/manual/pr_review/local_validation.md#편집저장열기-기능의-실제-경로와-반복-저장-검증)을 따른다.
- 렌더러·조판·글꼴 공급·Native 출력 또는 관련 Skia 회귀를 바꾼 새 제출 후보는
  [CI와 같은 Native Skia 사전 검사](mydocs/manual/pr_review/local_validation.md#ci와-같은-native-skia-사전-검사)에
  따라 라이브러리와 CI 통합 모듈을 실행하고 모듈별 실행 건수를 확인한다.
- 조판에 영향을 주는 변경이 포함된 PR은 일반 기여자를 포함하여 제출 전 최종 head에서
  행정업무운영 편람 HWPX Native 383쪽을 정본에 대조해 통과한다. 같은 조건의 정본 보호 전쪽
  결과가 있으면 그 TSV를 제출하고, 없으면 `--handbook-gate`를 실행한다. 지원 웹폰트를 사용할 수
  있으며 비공개 원본 OTF 보유는 요구하지 않는다. 정본 보호 TSV 전체의 특별 하락 금지
  검증은 통합 담당 collaborator·maintainer에게만 추가 적용한다. 일반 Visual Sweep에서는 자동 실행하지 않으며,
  실행과 판정은 [로컬 사전 검증](mydocs/manual/pr_review/local_validation.md)을 따른다.
  통합 담당자는 첫 전쪽 실행 전에 [문서별 글꼴 공급 조건](mydocs/verification/protected-font-supply/manifest.json)을 확인하고,
  [실제 글리프 확인 절차](mydocs/manual/verification/visual_sweep_guide.md#동명-글꼴과-실제-사용-글리프-확인)에 따라 공급 조건과 실제 선택 기록을 대조한다.
  정본 보호의 Native·fresh WASM 공급 및 실제 선택에 글꼴 공급 매니페스트의 파일명·SHA-256 제외 목록을
  적용한다. 수식 글꼴은 문서에 지정한 `HYHWPEQ.TTF` 1.13을 공급한다.
  기본 검증 환경 한 곳에서 등록 문서의 Native·fresh WASM 전쪽을 검사한다.
  OS 전용 경로 변경, 확인된 OS별 출력·공급 차이 또는 작업 지시가 있을 때만 해당 환경의 영향 범위를 추가 검증한다.
- Docker 설치는 로컬 검증의 필수 조건이 아니다. 사용 가능 환경과 불가 환경의
  [fresh WASM 실행 경로](mydocs/manual/pr_review/local_validation.md#환경에-따른-fresh-wasm-검증)를
  구분하고, 호스트 경로도 최적화·브라우저·시각 검증까지 동일하게 완료한다.
- 리베이스 후에는 현재 작업의 개선과 새 devel에서 반영한 PR의 기능 유지·개선을 함께 검증한다.
  자동 적용·충돌 해소·컴파일 성공만으로 완료하지 않는다. 새 base와 후보의 실제 동작·출력을
  대조해 유지·개선이면 진행하고, 후퇴하면 보정 후 양쪽을 재검증한다. 필수 증거 부족도 보류한다.
  [리베이스 후 기능 보존 절차](mydocs/manual/pr_review/local_validation.md#리베이스로-반영한-pr의-기능-보존-검증)를 따른다.
- 체리픽 통합 PR은 각 원 PR의 제출 TSV를 최종 후보와 페이지별로 대조한다. 낮아진 값은 같은 조건으로
  검사해 원인을 확인하고 해결한 뒤 제출·승인·병합한다.
  [원 PR 대비 시각 하락 확인](mydocs/manual/pr_review/multi_pr_update_branch.md#원-pr-대비-시각-하락-확인)을 따른다.
- collaborator·maintainer의 예외 처리와 오늘할일·PR review 문서는 `pr_review_workflow.md`의
  라우팅 결과에 해당하는 역할별 자식 절차를 따른다. 모 문서만 읽고 세부 경로를 추정해 진행하지 않는다.
- 작업 단계가 바뀌면 현재 단계의 변경을 커밋한 뒤 다음 단계 문서를 시작한다.
- CI workflow·action·CI 실행/재사용 판정 정책을 수정한 PR의 후속 기록은 **옵션 2**로 처리한다.
  원 PR의 Full CI·검토·승인·병합 뒤 review·오늘할일을 별도 기록 PR에 반영한다. 원 PR에 문서-only
  trailing commit을 추가해 전체 CI를 반복하지 않는다. [정본 절차](mydocs/manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 따른다.
- 새 테스트는 기존 자동 수집·suite·Native 실행 경로를 먼저 확인하고, `ci.yml`에
  불필요한 개별 호출이나 중복 검증을 추가하지 않는다. 실제 실행 누락이 있을 때의 추가 기준은
  [CI 테스트 호출 추가 기준](mydocs/manual/github_operations.md#531-ci-테스트-호출-추가-기준)을 따른다.
- GitHub comment, remote push, PR 생성은 사용자 승인을 받은 뒤 수행한다.
- **리뷰어 지정 후 기여자와 그 대행 자동화는 해당 PR에 임의로 추가 커밋을 push하지 않는다.**
  문서 전용 변경·devel merge·rebase·amend·force-push도 포함한다. 단, **메인터너가 머지를
  보류하고 보정·재작업을 요청하면 해당 요청 범위의 추가 커밋·push를 허용한다.** 그 요청으로
  보정과 새 head 제출이 허용되므로 별도 허가를 반복해서 묻지 않는다. 필요한 devel 동기화·충돌
  해소와 rebase·amend·force-push도 정본 절차에 따라 처리하고 새 head에서 재검증·재리뷰한다.
  메인터너·콜라보레이터는 기존 권한·승인 절차에 따라 보정·검토 기록·trailing 커밋을 추가할 수 있다.
  변경 전후 SHA를 기록하고 새 head의 필수 검증을 확인한다.
  [reviewer 지정 후 커밋 규칙](mydocs/manual/pr_review/intake_and_review.md#211-리뷰어-지정-후-추가-커밋-제한)을 따른다.
- Windows PowerShell에서 한글을 포함한 여러 단락의 PR·review·comment 본문은 here-string을
  `gh --body-file -`로 직접 pipe하지 않는다. UTF-8 **without BOM** 임시 Markdown 파일을
  `--body-file`로 전달하고, 게시 뒤 API로 한글·선두 BOM·`??` 치환 여부를 확인한다. 정확한
  명령과 정리 절차는 `mydocs/manual/pr_review_workflow.md`의 3.4.1을 따른다.

## 페이지별 TSV와 PR 재검토 필수 조건

조판·렌더링에 영향을 주는 변경은 **검증 대상 각 문서의 전체 페이지 TSV를 먼저 산출**한다.
`silhouette_raw_match_percent`(색상 경계 보정 전2px 내용 실루엣 일치율)를 페이지별로 확인하며,
**한 페이지라도 90% 미만이면 PR을 재검토한다.** 평균값이나 대표 페이지의 높은 점수로
미달 쪽을 상쇄하지 않는다. 정확히 90%는 자동 검사 하한을 충족한다.
제출 전 글꼴로 설명되지 않는 차이는 Native·fresh WASM 전쪽 98% 이상으로 보정하고 가능한 쪽은
100%까지 개선한다. 제출 기준은 TSV의 소수 둘째 자리 표시값으로 판정한다.
동일한 글꼴을 확보해 적용할 수 없어 그 글꼴 차이만 남은 쪽은 예외로
검토한다. [페이지별 제출 판정](mydocs/manual/verification/visual_verification_governance.md#페이지별-tsv와-pr-재검토-필수-조건)을 따른다.

`re_review_required` 상태에서는 새 PR 생성과 열린 PR의 승인·통합을 보류한다.
작성자는 원본·독립 한컴 Print PDF·overlay를 대조해 원인을 수정하고 새 head에서 다시 산출한다.
누락·측정 불가·전체 쪽수 불일치도 보류 조건이다. 모든 페이지가 90% 이상이어도
변경 영역의 수식·미세 간격을 확대 판독한 뒤 완료 여부를 판단한다.

명령·저장 위치는 [「실루엣 보조값만 빠르게 TSV 산출」](mydocs/manual/verification/visual_sweep_guide.md#실루엣-보조값만-빠르게-tsv-산출)을 따른다.
기여자는 전체 페이지 **Native TSV와 fresh WASM TSV 원본 모두 및 대표 PNG**를 제출한다.
검토자의 Native/fresh WASM 검증은 해당 역할의 절차를 따른다. 해결 불가능한 실제 글꼴 차이는
[정식 글꼴 예외 계약](mydocs/manual/verification/visual_sweep_guide.md#해결-불가능한-글꼴의-pr-제출-예외)의 증거와 gate 판정으로만 처리한다.

## 조판 수정과 검토 원칙

이 절은 Claude·Codex의 공통 구현 원칙이며, 모든 정식 PR review는 역할에 관계없이
[조판 원칙 준수 검토](mydocs/manual/pr_review/intake_and_review.md#27-조판-원칙-준수-검토)로
적용 여부와 근거를 확인한다. 세부 검증 명령·증적 보존·최종 판정은 해당 canonical 절차를 따른다.

### 구현 근거와 범위

- **휴리스틱으로 판정하거나 수치를 맞추지 않고 HWP/HWPML/HWPX의 해당 버전 사양을 따른다.**
  공식 단위·속성·계산 규칙과 원본 저장값을 근거로 구현한다. 실제 결과가 사양과 다르면 원본
  바이트·참조 구현·독립 한컴 출력으로 원인을 확인한다. 확인된 사양 오류는 공식 원문 PDF를
  보존하면서 프로젝트의 사양 설명본·정오표·관련 매뉴얼을 함께 정정하고 구현을 재검증한다.
  불일치를 임시 휴리스틱으로 우회하지 않으며, 구현만 수정한 채 확인된 사양 오류를 문서에
  남겨 두지 않는다.
  [사양 우선과 실제 결과 불일치 처리](mydocs/manual/codex/docs_and_git_workflow.md#사양-우선과-실제-결과-불일치-처리)를 따른다.
- 수정 전에 위반된 조판 규칙, 사양·유효한 한컴 출력 등 독립적인 근거, 원인 계층과 반례를
  짧게 정리한다. 이후 승인된 범위의 구현·검증을 계속하며 같은 작업의 재확인을 반복하지 않는다.
- **특별한 예외 상황을 제외하고 원인은 공통 로직에서 수정한다.** 같은 규칙을 적용하는 경로가
  기존의 줄 구성·메트릭·소유 정보 또는 현재 수정 범위에서 마련한 공통 결과를 소비하게 한다.
  문서별·호출 지점별 보정을 반복하거나 backend마다 같은 규칙을 따로 구현하는 방식으로 대신하지 않는다.
- 예외 처리는 형식·버전·backend의 독립적인 계약 차이 등으로 공통 처리가 부적절한 근거가
  있는 경우에만 허용한다. 기존 작업 기록에 해당 규칙, 공통 처리가 부적절한 이유, 적용·비적용
  범위와 반례, 수정 전후 및 정상 대조군의 검증 결과를 남긴다. 아직 실행하지 않은 검증은
  미검증으로 기록하며 예외의 타당성을 확인하기 전에는 완료로 판정하지 않는다.
- 특정 문서 ID·수치·우연한 속성 조합으로 화면을 맞추는 예외를 추가하지 않는다. 새 분기는
  조판 규칙상 필요한 조건과 적용되지 않아야 할 사례를 설명한다. 일반성 문제가 지적되면
  조건을 더 붙여 대상을 좁히기 전에 잘못된 가정을 제거한다.
- 잘못된 좌표를 clamp하거나 출력을 숨겨 겹침만 없애는 처리를 원인 해결로 간주하지 않는다.
  기존 줄 구성 정보를 재사용하거나 현재 수정 범위에서 공통 결과를 마련한다.
  전체 엔진 재작성은 이 원칙의 필수 조건이 아니다.

### 측정과 배치의 공통 결과

- 측정과 실제 배치는 동일한 줄 구성·메트릭 결과를 소비한다. 각 단계가 줄 소속을 따로 추측하거나
  기존 배치의 제한을 측정 조건에 복제하는 방식으로 일관성을 대신하지 않는다.
  레이아웃·paint·각 출력 backend의 적용 조건과 좌표계도 일치하는지 확인한다.
- `treat_as_char`는 글줄 흐름 참여 속성이다. 문단의 모든 표가 같은 줄에 있다는 근거로 사용하지 않는다.
  유효한 저장 LineSeg를 사용하는 경로는 줄 소속·위치를 보존하고, 재조판 경로는 텍스트와 객체의
  순서·명시적 개행·가용 너비·바깥여백을 반영한 줄 나눔 결과로 소속을 결정한다.
- 줄 높이는 해당 줄 요소들의 기준선 정렬과 여백을 포함한 점유 영역으로 계산한다.
  같은 줄의 표 높이를 세로로 합산하거나 선언 높이의 단순 최댓값만으로 결정하지 않는다.
  여러 줄의 문단 높이는 각 줄의 점유 높이와 줄간격을 반영한다.

### 좌표·높이 변경의 소비 지점 확인

- 구현 전에 변경할 값 하나를 골라 `생산 결과 → 측정의 소비 위치 → 실제 배치의 소비 위치 →
  최종 원점/높이를 바꾸는 분기`를 코드 위치로 추적한다. 같은 helper를 호출해도 그 뒤에 별도
  앵커 선택·덮어쓰기·clamp가 있으면 결과 공유가 끝난 것이 아니다. 기존 PR 설명이나 작업 기록에
  이 연결을 짧게 남기며 별도 양식·보고서 파일을 의무로 늘리지 않는다.
- 글자가 보이는지, 줄이 공간을 점유하는지, 개체가 흐름을 전진시키는지는 서로 다른 상태다.
  빈 문자열·공백만 있는 문단도 유효한 줄 상자·간격을 가질 수 있고 배경 개체는 보이면서도 흐름을
  밀지 않을 수 있다. 한 상태를 다른 상태의 대용으로 쓰는 조건이 변경 경로에 있으면, 두 상태가
  갈리는 입력을 먼저 실행한다. 모든 수정에 모든 조합을 요구하지 않는다.
- 측정에서 기존 배치의 제한을 흉내 내는 예외를 덧붙이지 않는다. 해당 범위의 실제 줄·개체 원점과
  점유 끝점을 공통 결과로 만들고, 측정과 배치가 이를 소비하게 한다. 남는 좌표 보정은 적용 경로와
  이유를 명시하고 같은 경계에서 최종 출력이 계약을 지키는지 확인한다.
- 제출 전 해당 반례를 `tests/cases/`의 정식 회귀 검사에 포함하고 최종 출력의 쪽·문단·개체 소속,
  내용 순서·누락·중복을 검사한다. 배치 결함은 셀 내부 포함·앞뒤 순서·겹침 같은 관계로 검사하며
  아래 완료 페이지의 98% 이상 조건을 충족하지 않은 실물 배치를 절대 픽셀 위치나 전체 SVG 해시로 고정하지 않는다. 실제 위치·모양은
  독립 PDF와 Visual Sweep으로 확인한다. 진단 스크립트·문서 표·helper 단위 assertion만으로 끝내지
  않는다. 수정 전 FAIL / 수정 후 PASS와 정상 대조군 결과를 기존 기록에 연결한다. 별도의 줄·높이
  계약 검사도 구현의 계산값을 재인용하지 말고 저장 줄 메트릭·독립 출력·정렬 불변식으로 설명한다.

### 분할·이어받기 변경의 입증

- 분할·이어받기에 영향을 주는 pagination, rowspan, clipping, continuation 변경은 구현자와 reviewer 모두 **실제 호출
  경로**를 대조한다. 공통 helper의 이름이나 같은 반환형만으로 공통 결과라고 판정하지 않는다.
  적용되는 일반/특수 분기별로 `시작·끝 컷과 소유 유닛 → 요구 높이 → 누적 예약 높이 →
  예산 실패 시 컷·이월 → 실제 배치`를 코드 위치와 함께 기록한다. 비해당 경로는 이유를 적는다.
- 이미 소비한 내용과 물리 공간을 구분한다. 내용 컷으로 표현되지 않는 빈 밴드, 시작 행의 남은
  물리 높이, 패딩·행 간격을 어디서 계상하는지 확인한다. 누적 높이는 실제 수용한 조각을 반영해야
  하며, 요구 높이가 안 맞는다는 이유로 작은 원래 높이를 수용한 뒤 paint에서 다시 늘리지 않는다.
- 해당 경계의 실행 증거를 남긴다: 원래 높이만 fit하는 예산, 시작/끝 컷이 있는 조각, 같은 조각에서
  여러 rowspan이 끝나는 경우, 마지막 유닛을 소비한 뒤의 종료. 관련 없는 조합을 전수 생성할 필요는
  없지만, 적용되는 경계는 실제로 테스트해 검증을 완료해야 한다. 합성 계약의 기대값은 독립 근거로 정한다.
- 완료 조건은 목표 글자의 셀 내부 표시뿐 아니라 조각의 본문 점유와 다음 내용까지 포함한다.
  앞 조각의 끝과 다음 조각의 시작에서 유닛 누락·중복, 표 외곽·뒤 문단, 불필요한 빈 페이지를 확인한다.
  종료를 바꿀 때는 남은 물리 공간·캡션·각주 등 실제 후속 내용의 보존도 대조한다.
- 작은 경계 테스트와 영향 페이지의 직접 Visual Sweep을 먼저 수행해 보정 방향을 확인한 뒤
  비용이 큰 전체 검증을 진행한다. 선행 진단은 최종 head의 필수 회귀·lint·fresh WASM·시각 증적을
  대체하지 않는다. 코드가 다시 바뀌면 영향받은 경계·시각 확인도 다시 수행한다.
  제출·검토 기록에는 위 자료를 짧은 표나 기존 증적 링크로 남기며 체크 표시만으로 대체하지 않는다.

### 저장 조판 정보의 유효성 확인

- 저장 LineSeg·폭·캐시의 수용 조건을 바꾸기 전에 입력이 실제 저장본인지, 수동 작성·수정한
  합성 입력인지 확인한다. 수동 메타데이터만으로 수용 조건을 완화하지 않는다. 독립적인 사양·
  정상 생성본·기준 출력과 다르면 입력의 가정부터 재검토한다.
- 저장 정보 재사용과 편집 후 재조판은 각각의 계약으로 검증한다. 두 경로가 공유하는 조판 규칙은
  독립 근거로 확인하고, 한 경로의 통과를 다른 경로의 증거로 대신하지 않는다.
- 구현 전에 `입력 생성 방식 → 독립 기준 출처와 관측값 → 기대 결과`를 짧게 기록하고,
  검증 뒤 수정 전후 결과를 연결한다. 근거가 부족한 범위는 독립 자료 확보와 실제 실행으로
  검증을 완료한 뒤 시각 개선 완료로 판정한다. 작성자·reviewer·메인터너 보정 모두에 적용한다.

### 증거와 기준값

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
  여러 원본을 검사하면 원본별로 구분한다. 수치나 근거가 없으면 추정하지 말고 측정을 먼저
  완료한다. 기록 형식과 확인 사항은 [회귀 테스트 파일 첫머리의 측정 근거](mydocs/manual/pr_review/visual_fixture_evidence.md#회귀-테스트-파일-첫머리의-측정-근거)를 따른다.
- 회귀 검사를 새로 등록할 때는 같은 원본·동작의 기존 검사도 함께 점검한다. 사양·독립 출력과
  맞지 않는 기대값은 기존 검사에서 수정하고, 잘못된 전제를 고정하거나 유효한 검증 목적이 없는
  assertion은 근거와 남는 보호 범위를 확인해 제거한다. 잘못된 기존 검사를 남겨 둔 채 새 검사만
  추가하지 않는다. 정확한 검사는 유지하고 구현을 고친다. 시각 선행 조건과 제거·이관 증거는
  [새 회귀 등록과 기존 검사 정리](mydocs/manual/pr_review/visual_fixture_evidence.md#새-회귀-등록과-기존-검사-정리)를 따른다.

- 렌더링·조판·페이지 배치 변경의 새 회귀 테스트나 fixture/golden은 같은 원본·독립 한컴 PDF의
  Native/fresh WASM Visual Sweep에서 검증 범위의 **최저 일치율이 90% 이상**일 때만 추가한다.
  관련 모든 페이지·fixture·출력 경로 중 하나라도 90% 미만이거나 측정 불가이면 추가를 보류하고
  실제 출력을 먼저 개선한다. 쪽수 검사는 전체 페이지를 비교한다. 평균값·글꼴 예외·CI 통과로
  대신하지 않는다. 기존 검사·파일의 이관은 아래 별도 이슈 절차로 처리한다. 세부 증거는
  [회귀 추가 선행 조건](mydocs/manual/pr_review/visual_fixture_evidence.md#렌더링-회귀-테스트-신규-추가의-시각-검증-선행-조건)을 따른다.

- 기존 렌더링 회귀 테스트가 실패하면 **해당 테스트의 원본 입력 출력을 먼저 보정 → 독립 한컴
  Print PDF와 Native/fresh WASM Visual Sweep에서 관련 모든 페이지가 90% 이상인지 확인 →
  독립 기대값에 따라 필요한 검사 변경** 순서를 따른다. 90% 미만·측정 불가이면 기대값·baseline
  갱신을 보류한다. **검증 기준으로 SHA를 고정한 `upstream/devel`에서 이미 90% 미만인 원본을
  대상으로 등록되어 있던 회귀 검사**가 정상 출력의 회귀 대상으로 부적합한 경우에만 같은 원본·증상의 기존 이슈 등록 여부를 먼저 확인하고 해당 검사와 HWP/HWPX/PDF를 활성 검증 경로에서 제거·이관한다. base와 현재 head를 같은
  원본·독립 Print PDF로 대조한다. 현재 수정으로 생긴 회귀는 구현을 고치며, base의 미달 근거가
  없으면 이관 대상으로 판정하지 않는다. 별도 이슈에서 90% 이상과 확대 판독 후 관계형 회귀를 복원한다.
  [별도 이슈 이관](mydocs/manual/pr_review/visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)을 따른다.
  신규 검사와 기존 검사의 변경은 문단·줄·개체의 소유, 내용 순서·보존, 포함·겹침 관계를 기본으로 한다.
  **완료된 페이지**의 Native/fresh WASM `silhouette_raw_match_percent`(색상 경계 보정 전2px 실루엣 일치율)이 각각 **98% 이상**이고 독립 PDF와
  직접 확대 판독까지 완료됐으면, 그 페이지는 독립 기대 좌표를 **±2px** 허용 오차로 고정할 수 있다.
  두 경로의 raw가 소수 둘째 자리에서 각각 **100.00%**로 표시되면 **±1px**도 선택할 수 있다.
  100.00%라는 이유만으로 좌표 검사나 전쪽 검사를 의무화하지 않는다.
  문서 전체가 98% 이상일 필요는 없다. 페이지·DPI·좌표계·SHA·TSV·PNG 증거를 기록하고 관계 검사도 유지한다.
  문서마다 변경한 핵심 위치를 보호한다. 같은 핵심 동작을 검증할 수 있는 완료 페이지 중
  Native/fresh WASM **양쪽 raw 일치율의 최솟값**이 **100% → 99%대 → 98%대**인 순서로 우선 선정한다.
  표 시작·이어받기·종료·후속 본문·수식·각주 등 해당 변경의 중요한 경계도 검사에 포함한다.
  고정한 쪽은 이후에도 양쪽 98% 이상을 유지해야 한다. 100%로 개선은 허용하며 한쪽이라도 98% 미만이면 회귀로 판정한다.
  [페이지별 px 회귀 조건](mydocs/manual/pr_review/visual_fixture_evidence.md#완료-페이지의-98-이상-실루엣과-px-좌표-회귀)을 따른다.
  정확한 기존 검사는 유지하고 구현을 고친다. 세부 절차는
  [기존 기대값 재검토](mydocs/manual/pr_review/visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)를 따른다.

현재 브랜치에서 전쪽 Native/fresh WASM 최저 90% 이상·독립 PDF 쪽수 일치·직접 판독을
확인한 문서는 실패 검사를 먼저 재검토한다. **쪽수 검사도 포함**하며, 잘못된 px·고정 영역·과거
쪽수 핀은 문단·줄·개체 소속, 내용 순서·보존·포함·겹침 관계로 수정한다. 정확한 독립 기대값은
유지하고 구현을 고친다. 이미 보정한 문서는 과거 base 미달이나 이슈 등록만으로 제거하지 않는다.

전쪽 Native/fresh WASM 검증과 직접 판독을 마친 **현재 보정 대상 문서**는 기존 회귀가
통과 중이어도 그 문서를 사용하는 절대 px 좌표·고정 영역 검사를 확인하고 관계 검사로
바꾼다. 다만 위 페이지별 98% 이상·직접 판독 조건을 충족한 쪽의 ±2px 좌표 검사는 유지·추가할 수 있다.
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

- 기대값은 수정 구현과 독립적인 근거에서 정한다. 중첩 표의 줄 구성 수정은 원본 사례와 함께 같은 줄의
  여러 표, 명시적 개행, 너비 부족에 따른 줄바꿈, 앞뒤 텍스트·여백 혼재를 검증한다.
  관련 없는 변경에는 이 사례들을 기계적으로 요구하지 않는다.
- 합성 입력의 계약 테스트와 정상 한컴 문서·출력 증거를 구분한다. 필수 사례의 자료를 확보하고
  해당 경로를 실제 실행해 검증을 완료한다. 테스트 통과를 한컴 출력과의 일치 증거로 승격하지 않는다.
- 동일 입력의 기준 출력과 변경 전후 실제 출력을 같은 페이지·영역에서 직접 비교한다.
  표 외곽·뒤 문단 위치·겹침·누락·줄바꿈 등 주장한 의미를 확인하며, 페이지 수·텍스트 추출·해시·
  픽셀 점수 또는 빈 줄에 보이는 글자가 없다는 이유만으로 시각 통과를 선언하지 않는다.
- **90% 이상이어도 수식·미세 간격의 직접 확대 판독은 필수다.** 독립 한컴 Print PDF와 변경 전·후
  Native/fresh WASM의 같은 영역을 같은 배율로 대조해 기호·장평·정체/이탤릭·기준선·첨자·장식과
  관계 기호 양쪽·앞뒤 본문·보기 번호·탭·줄 사이 간격을 확인한다. 변경 영역·알려진 차이·사용자
  지적 영역을 포함하고 점수와 판독 결과를 별도로 기록한다. 결함이 보이면 90% 통과로 면제하지
  않고 출력 보정·재검증 후 회귀 추가/변경·완료·승인 여부를 판정한다. 상세 절차는
  [90% 통과 후 확대 판독](mydocs/manual/pr_review/visual_fixture_evidence.md#90-통과-후-수식간격의-확대-판독)을 따른다.
- 페이지별 TSV 명령·저장 위치는 [「실루엣 보조값만 빠르게 TSV 산출」](mydocs/manual/verification/visual_sweep_guide.md#실루엣-보조값만-빠르게-tsv-산출)에 있다. Native/fresh WASM 예제를 각각 실행해 먼저 확인한다.
  검증 대상 전체 페이지의 Native/fresh WASM 최저값·90% 미만·누락 쪽을 기록하고, 해당 쪽과
  구조 차이·대표 경계의 PNG를 추가 생성해 직접 판독한다. 전쪽 overlay 합성을 기본 요구로 삼지 않는다.
  기존 PNG 재사용은 최신 head 재출력과 구분한다. TSV 성공·`not_evaluated`는 승인 판정이 아니며,
  각주 수량·문단 소속·누락·중복·전체 쪽수 차이를 점수로 면제하지 않는다.
- 조판·렌더링 영향 변경은 파일 경로와 관계없이 [Visual Sweep](mydocs/manual/verification/visual_sweep_guide.md)을 반드시 실행한다.
  편집 command·parser·model·serializer의 속성/저장 정보 변경도 실제 조판 소비 경로에 영향을 주면 적용한다.
  버전에 맞는 한컴 [Print PDF 출력 계약](mydocs/manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)을 따른다.
  편집 동작은 동일하게 편집한 저장본을 Print 출력한다. 기준 PDF 부족은 미검증이며 비해당이 아니다.
  작업 중 TSV·실행 로그·중간 JSON은 ignored `output/pr-review/<id>/`에 보존한다.
  최종 제출용 TSV는 PR 본문에 파일별 `tsv` 코드 블록으로 전체 원문을 넣을 수 있다.
  본문 크기 제한에 걸리면 원본을 `mydocs/pr/assets/issue_<이슈번호>/<문서이름>_silhouette.tsv`
  등에 바이트 그대로 복사해 커밋하고 정확한 head SHA의 raw 다운로드 링크로 제출한다.
  Native/fresh WASM과 base/후보는 하위 폴더나 파일명으로 구분한다. 실행 로그·중간 JSON은 커밋하지 않는다.
  [TSV 원본 보존·링크](mydocs/manual/verification/visual_sweep_guide.md#tsv-원문-본문-삽입과-저장소-링크)를 따른다.
  영향 페이지의 Native/fresh WASM compare·standalone overlay·review를 산출해 직접 확인하고,
  source SHA·입력/기준 PDF·페이지·명령·대표 PNG·남은 차이를 결과보고에 연결한다. PR review를
  요청하기 전에는 대표 review·overlay PNG를 **PR 본문에서 실제 Markdown 이미지로 표시**한다.
  경로·임시 output·review 문서 링크만으로 대체하지 않으며, PR head repository와 정확한 head SHA로
  고정한 raw URL을 쓴다. code head가 바뀌면 시각 증적과 본문 URL도 다시 만든다. merge 뒤에는
  같은 asset을 merge SHA로 고정한 URL로 contributor comment에 다시 남긴다.
  원 PR의 시각 review·comment는 첫 게시부터 그 PR이 주장한 문서·페이지별 review·overlay 이미지를
  정확한 commit SHA의 raw URL로 표시한다. 게시 전 입력·페이지·이미지 응답·해시를 대조하고 게시 후
  본문과 표시를 재확인한다. 증적이 없으면 준비할 때까지 게시를 보류한다. [comment 정본](mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)을 따른다.
  검증 범위의 전체 TSV와 대표 review PNG 중 색상 경계 보정 전2px 내용 실루엣 일치율이 하나라도 **90% 미만**이거나 측정 불가이면
  `scripts/visual_sweep.py`의 `pr_review_gate`가 `re_review_required`가 된다. 이 상태에서는 새 PR을 만들지 않고,
  이미 열린 PR은 승인·통합하지 않는다. 기여자는 PDF/overlay 원인을 자기 branch에서 재검토·수정하고 새 head에서
  재실행한 뒤 gate를 통과할 때만 PR을 생성·갱신한다. reviewer는 보류를 기록하며 기여자 변경을 메인터너 보정으로
  대신하지 않는다. **정확히 90%는 통과**한다. 사용자가 승인한 메인터너 보정도 같은 검증 기준을 따른다.
  올바른 글꼴 공급으로 해결 불가능한 실제 글꼴 문제는 [PR 제출 예외 계약](mydocs/manual/verification/visual_sweep_guide.md#해결-불가능한-글꼴의-pr-제출-예외)의
  UTF-8 JSON 증거를 `--font-mismatch-evidence`로 해시 고정해 `font_mismatch_exception`으로
  90% 미만이어도 PR을 제출할 수 있다. 측정 불가·쪽수 불일치·배치 차이는 면제하지 않는다.
  PDF와 rhwp의 표 괘선·문단 시작·그림 경계를 같은 좌표계에서 비교한다. 이 위치가
  어긋나면 글꼴이 달라도 배치 결함을 먼저 수정하고 다시 캡처한다(#7359 p14).
  `RHWP_FONT_PATH`를 쓰면 각 디렉터리가 존재하고 입력 문서의 face를 실제 공급하는지 먼저 확인한다.
  존재하지 않는 과거 font 경로로 생긴 fallback은 예외가 아니라 올바른 글꼴 공급으로 재실행할 사유다.
  동명 전체판·소형판의 실제 사용 글리프와 폭을 확인하고 필요한 원본 프로그램 하나를 기준·후보에 공급한다.
  [동명 글꼴과 실제 사용 글리프 확인](mydocs/manual/verification/visual_sweep_guide.md#동명-글꼴과-실제-사용-글리프-확인)을 따른다.
  변경 후 이전 캡처를 재사용하지 않으며 CI나 자동 점수만으로 직접 판독을 대신하지 않는다.
  영향 페이지에서 큰 위치·줄바꿈·외곽선 차이가 보이면 전체 회귀보다 이 차이의 원인 확인과
  재캡처를 먼저 한다. 기존 차이 또는 합성 입력이라는 분류만으로 보류 사유를 해소하지 않는다.
  기준 입력의 저장 정보가 무효라면 원본과 실패 증거를 보존하고, 독립적으로 재생성한 대조군의
  생성 절차와 변경점을 공개한다. 대조군 통과를 원본 입력의 일치로 바꾸어 보고하지 않는다.
- 공식 기준 PDF는 Windows 데스크톱 한컴 2020·2024의 `Hancom PDF` 인쇄본을 기본으로 수용한다.
  MCP가 인쇄 오류를 검출해 같은 엔진의 검증된 PDF 저장본을 반환하면
  [한컴 Print 버그 예외](mydocs/manual/verification/visual_verification_governance.md#한컴-print-오류-시-mcp-대체-저장본-수용)를 기록하고 Visual Sweep을 계속한다.
  전쪽 TSV·쪽수·일치율·확대 판독 기준은 유지한다.
  Cairo 출력은 원본 저장 제품에 맞는 MCP 엔진으로, `Creator: Hwp 2022` 출력은 MCP 2024로
  다시 인쇄한다. 제품·인쇄 경로와 PDF 형식 버전을 구분하고
  [기준 PDF 재사용·재출력](mydocs/manual/pr_review/visual_fixture_evidence.md#35-시각-검증-원칙) 절차를 따른다.
- 테스트 통과를 목적으로 baseline·golden·래칫 허용치를 완화하지 않는다. 변경이 필요하면
  발생 환경·전후 노드와 경계 좌표·독립적인 기준 출력·의도된 변화의 근거를 분리해 제시한다.
  실제 회귀나 원인 미상의 증가분을 기준값 갱신으로 숨기지 않는다.
  [조판 규칙과 기준값 변경 증거](mydocs/manual/pr_review/visual_fixture_evidence.md#조판-규칙과-기준값-변경-증거)를 따른다.

### 완료 보고와 review

- 적용한 규칙과 공통 결과, 검증한 source SHA·명령·결과·증적과 기준값 변경 사유를 기록한다.
  필수 검증을 모두 완료한 뒤 완료 보고한다. 검증 후 코드 변경에는 이전 결과를 그대로 적용하지 않는다.
- 실행으로 검출한 회귀, 코드 검토상 우려, 필수 증거 부족을 구분한다. 원본 샘플의 개선이나
  CI 통과만으로 원칙 준수를 단정하지 않으며, reviewer는 정확한 검토 head의 코드와 증거로 판정한다.

### 구현 주장과 검증 증거의 대조

조판 변경의 작성자, reviewer, 메인터너 보정에 동일하게 적용한다. 기존 테스트·PR 본문·증적의
구체적인 위치를 연결하며, 같은 내용을 별도 보고서나 표에 중복 작성하지 않는다.

- 검증 범위는 수정한 함수뿐 아니라 변경된 값·조건을 소비하는 실제 호출 경로에서 정한다.
  공통 helper 이후의 값 재계산·덮어쓰기, 조기 반환, 별도 배치 경로도 확인한다.
- 변경한 동작별로 `구현 주장 → 적용/비적용 경로 → 독립 기대값 → 실제 검사 항목 →
  수정 전후 관측값`을 연결한다. 주장한 경로의 증거가 부족하면 독립 자료와 실제 실행으로 보완한다.
- 반례는 구현의 핵심 가정을 깨는 사례로 고른다. 좌표 겹침만으로 객체 소유를, 같은 형태만으로
  같은 생성 출처나 배치 규칙을 입증할 수 없다. 해당 변경이 사용하는 가정의 반례를 검증하며,
  관련 없는 조합을 전수 생성하지 않는다.
- 결함 검출을 주장하는 회귀 테스트는 수정 전 코드에서 의도한 원인으로 실패하고 수정 후
  통과하는지 확인한다. 빌드·환경 실패는 결함 재현으로 세지 않는다. 수정 전에도 통과하면
  해당 결함의 검출 증거로 인정하지 않는다. 실행 환경과 입력을 확보해 수정 전후 검증을 완료한다.
- 검사 항목이 구현 주장의 의미를 직접 확인하는지 대조한다. 내용 존재 검사는 위치·테두리의
  정확성을, 단조 증가하는 컷은 유닛의 완전한 보존을, 오류 건수 유지는 오류 크기의 무회귀를
  입증하지 않는다. Visual Sweep은 주장한 의미에 맞는 같은 페이지·영역의 실제 출력을 확인한다.
- reviewer는 작성자의 경로 목록을 실제 코드와 대조하고 핵심 가정이 깨지는 적용 경계가
  증거에 포함됐는지 확인한다. 없으면 필요한 자료를 확보하고 반례를 실행해 검증을 완료한다.
  기존 증거가 충분하면 같은 검사를 반복 실행할 필요는 없다.
- 판정은 `충족 / 미충족 / 미검증 / 비해당`으로 구분한다. 미충족에는 실행으로 확인한 결함과
  코드 검토상 규칙 위반을 구별해 적는다. 필수 증거 부족은 자료 확보·추가 실행으로 해소하고,
  확인된 결함은 보정·재검증한다. CI 통과·증적 문서 존재·체크 표시로 실제 검증을 대신하지 않는다.
- 승인된 작업 범위의 필수 항목을 모두 검증·충족한 뒤 PR을 생성·승인·통합한다. 필수 증거 부족이나
  미해결 결함을 남기거나 작업 범위를 임의로 줄여 완료로 보고하지 않는다.

## 문서와 검증

- **대용량 PDF 보관**: **50 MiB(52,428,800바이트) 이상 PDF는 로컬에만 보관하고 PR에 포함하지 않는다.**
  저장소 밖의 안정적인 로컬 경로에 보존한다. 저장소 안에 둘 경우 `.git/info/exclude`에 정확한 경로를
  등록한다. 출처·바이트 수·SHA-256·전체 쪽수·
  생성/검증 명령과 전쪽 Native/fresh WASM TSV·대표 PNG를 기록한다. 입력 커밋 확인의
  [대용량 PDF 로컬 보관](mydocs/manual/pr_review/intake_and_review.md#28-검증-입력-커밋-확인)
  항목을 적용하며 검증 범위와 시각 gate는 유지한다.
- **빌드 병렬도 권장값**: Linux·macOS·Windows의 Cargo 빌드 잡 수는
  **논리 CPU 수 − 2, 최소 1개**를 시작값으로 권장한다. 고정된 의무값이 아니며 메모리 여유,
  동시 작업, 실제 빌드 성능에 맞게 `CARGO_BUILD_JOBS`를 조절한다. Linux는 `nproc`, macOS는
  `sysctl -n hw.logicalcpu`, Windows PowerShell은 `[Environment]::ProcessorCount`로 계산한다.
  테스트 실행의 `--test-threads`와 구분하며, OS별 예시와 fresh WASM의 `codegen-units=16`
  권장값은 [빌드 병렬도](mydocs/manual/dev_environment_guide.md#빌드-병렬도)를 참고한다.
- **로컬 Rust·WASM 산출물 재사용**: 일반 개발·이슈 수정·PR review의 기본
  `CARGO_TARGET_DIR`/`--target-dir`는 모든 운영체제에서 **각 host의 기본 rhwp 작업공간 아래
  `target/pr-review` 한 곳**이다. worktree 검증에서도 그 동일한 절대 경로를 전달한다. 이 경로의
  `release`, `release-test`, `debug`, `wasm32-unknown-unknown`을 Native와 WASM이 함께
  재사용한다. 이슈 번호나 review 이름으로 `target/<name>`, `target/pr-review/<name>` 또는
  worktree별 `target/pr-review`를 새로 만들지 않는다. 준비 방법은
  [고정 review target](mydocs/manual/pr_review/local_validation.md#고정-review-target과-실행-환경)을 따른다.
  다른 실행 중인 Cargo 작업의 산출물과 충돌할 우려가 있으면 새 경로를 만드는 대신
  실행 중인 작업·소유자를 먼저 확인하고, 필요할 때만 사용자가 별도 경로를 지시한다.
  검증 중 `target/pr-review`를 임의로 삭제·초기화하지 않는다. 종료 후에는
  [정리 절차](mydocs/manual/pr_review/post_merge.md#771-검토-전용-target)에 따라 `debug` 전체를
  삭제하고 공유 target의 나머지 profile은 재사용한다.
- **디스크 공간 부족 시 Chromium 임시 프로필 정리 권고**: 빌드 캐시 정리에 앞서 종료된
  검증용 Chromium/Puppeteer 임시 프로필의 용량을 확인하고 삭제를 검토한다. Linux Snap의
  `/tmp/snap-private-tmp/snap.chromium/tmp/` 등이 대상이며, 기본 후보는 24시간 이상 지난
  미사용 항목이다. 경과 시간만으로 종료를 판단하지 않고 실행 중인 프로세스의 경로·열린 파일
  참조와 잠금 PID를 확인한다. 현재 사용 중인 프로필·일반 사용자 프로필·검증 증적은 보존하며,
  삭제 경로·사용 중 아님을 확인한 근거·전후 여유 공간을 기록한다. 구체적인 절차는
  [디스크 공간 정리](mydocs/manual/dev_environment_guide.md#디스크-공간이-부족할-때)를 따른다.
- **종료된 증분 캐시 정리 권고**: 디스크 공간이 부족하면 `target/pr-review` 안의 종료된
  오래된 증분 캐시도 정리 후보로 확인한다. 공유 target을 사용하는 Cargo·rustc·wasm-pack·
  wasm-opt 작업이 모두 종료된 뒤, 사용하지 않는 정확한 `incremental` 하위 캐시 경로만
  지정해 삭제한다. target 전체·프로필 디렉터리·실행 파일·`deps`·`.fingerprint`와 다른 작업의
  산출물은 보존한다. 삭제 목록·확인 근거·전후 여유 공간을 기록하며 캐시는 이후 빌드에서
  재생성될 수 있다. 세부 확인은 위 디스크 공간 정리 절차를 따른다.
  이 증분 캐시 정리와 별도로 검토 종료 시 `target/pr-review/debug` 전체를 정리한다.
- **Studio 개발 서버에 WASM 반영**: Rust/WASM 변경을 `npx vite --host 0.0.0.0 --port 7700`
  같은 `rhwp-studio` 개발 서버에서 확인할 때는 반드시 **저장소 루트
  (`scripts/`·`pkg/`·`rhwp-studio/`가 함께 있는 디렉터리)**에서
  `CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" scripts/wasm-pack-locked.sh --target web --out-dir pkg`를
  실행한다. `rhwp-studio/` 안에서는 `scripts/wasm-pack-locked.sh`가 없고 그곳의 `pkg/`는
  개발 서버 입력이 아니므로 사용하지 않는다. Vite의 기본 `@wasm`은 저장소 루트 `pkg/`를
  직접 읽는다. `public/`을 직접 제공하는 배포 경로는 빌드 뒤 `scripts/sync_studio_wasm.py`로
  명시적으로 동기화한다. 브라우저 새로고침 뒤 실제 수신 WASM의 SHA-256을 빌드 산출물과
  대조하고 동작을 확인한다. Rust target만 빌드한 상태를 Studio 검증으로 보고하지 않는다.
- **Rust source 또는 Rust test/baseline helper를 바꾼 모든 PR·push 직전 필수**: 포맷만 확인하고
  Clippy를 CI에 넘기지 않는다. PR review worktree에서 파생 integration suite를 준비한 뒤 아래
  Rust lint 묶음을 **순차로** 모두 통과시킨다. `cargo clippy -- -D warnings`만으로는
  WASM 전용 cfg와 workspace member·integration target을 놓치므로 CI `Lint (fmt, clippy, WASM
  check)`의 세 Clippy 단계를 각각 확인한다.
  ```
  git fetch upstream devel
  rhwp_review_base_sha="$(git rev-parse upstream/devel)"
  node scripts/rust-test-suite-manifest.mjs --prepare
  cargo fmt --all
  cargo fmt --all -- --check
  cargo clippy --locked --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" -- -D warnings
  cargo clippy --locked -p rhwp --lib --target wasm32-unknown-unknown \
    --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" -- -D warnings
  cargo build --locked --workspace --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
  cargo clippy --locked --workspace --all-targets --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" -- -D warnings
  node scripts/rust-test-suite-manifest.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
  ```
  새 integration test source를 추가한 경우 `--prepare`가 만든 파생 파일은 검증 뒤 review
  worktree에서만 복원하고 PR에 stage하지 않는다. 한 단계라도 실패하면 수정·재실행 전에는 push 또는
  PR을 만들지 않는다. 세부 범위와 예외는 `mydocs/manual/pr_review/local_validation.md`의 4.3을
  따른다.
- **source-side test 변경 시 추가**: `src/**` 또는 `crates/*/src/**`의 `#[cfg(test)]`를 변경하면
  `node scripts/rust-unit-test-tiers.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"`를 실행한다. 이 검사는 source와 정책만 읽고
  파생 inventory를 만들지 않는다. 진단용 `--generate` 결과는 `tests/generated/unit-test-tiers.json`에
  남으며 커밋하지 않는다.
- 정책 검사에는 위에서 고정한 PR base SHA를 전달한다. `--check` 단독은 PR base 대비 증가를
  검사하지 않아 CI와 동등하지 않다. base가 바뀌면 해당 비교를 다시 실행하고 base/head SHA를
  기록한다. 준비·예외·기여자 경로는 [정책 base 비교](mydocs/manual/pr_review/local_validation.md#정책-검사의-base-고정)를 따른다.
- **review·maintainer worktree와 CI 전용**: 새 integration source는 `tests/cases/` 원본만 PR에
  포함한다. `node scripts/rust-test-suite-manifest.mjs --prepare`와 manifest `--check`는
  파생 suite를 준비한 review worktree와 CI에서만 수행한다. generated suite·manifest는
  검증 증적일 뿐 source PR에 stage하지 않는다. 기본 `--prepare`는 root `Cargo.toml`을 바꾸지 않으며,
  통합 불가 예외 target registry를 갱신하는 메인터너 전용 PR만 `--sync-cargo-targets`로 Cargo marker
  블록을 동기화할 수 있다. 세부 절차는 `CONTRIBUTING.md`와
  `mydocs/manual/pr_review/local_validation.md`의 integration test 절을 따른다.
- 문서 역할·생명주기·canonical 관계는 `mydocs/README.md`의 manifest를 따른다.
- 문서 이동·정보구조 리팩토링의 링크와 메타데이터 검사는
  `mydocs/manual/markdown_link_check_guide.md`를 따른다. 일반 Markdown 추가·수정에는 자동 CI를 실행하지 않는다.
- 렌더링·레이아웃 변경은 시각 검증 정책에 따라 PDF/SVG 또는 동등한 근거를 남긴다.

## 작업 증빙 — 에이전트 기본 경로 (권장)

LLM 에이전트가 이 저장소에서 문서를 실제로 편집·생성하는 작업의 기본 경로다.
전부 devel 에 병합된 기능이며, **권장이지 제출 조건이 아니다**. 도구별 지침 파일
(`.github/copilot-instructions.md`·`.cursor/rules/rhwp.mdc`·`GEMINI.md`·
`.windsurfrules`·`.clinerules`)은 전부 이 절을 가리키는 얇은 포인터다 — 실질
내용은 여기 한 곳에서만 고친다.

이 경로는 [에이전트 작업 표준(AWS) 1.0](mydocs/tech/standards/agent_work_standard.md)의
**레퍼런스 구현**이다 — 아래 영수증·계보·서명·앵커·정산이 표준의 AW-L1~AW-L5 다.
표준은 도구 무관하고 열려 있다(준수는 강요가 아니라 유용성 때문). 기계용 정본은
[`agent_work_standard.json`](mydocs/tech/standards/agent_work_standard.json).

- **영수증**: 편집 계획을 세우고 실행은 캡슐과 함께 남긴다 —
  `rhwp replay --plan-json <계획> --capsule work.capsule.json --json`.
  캡슐 하나가 "어떤 입력에서 어떤 계획으로 어떤 산출이 나왔나"를 3해시
  (입력·계획·산출)로 고정하고, 제3자가 재실행으로 검증할 수 있다.
- **계보**: 연속 작업은 `--parent 이전.capsule.json` 으로 잇고
  `rhwp lineage <머리캡슐> --json` 으로 검증한다.
- **회계**: 캡슐 폴더의 전수 재검증은 `rhwp audit <폴더> --json` — 재현율이
  수치로 나온다.
- **PR 증빙**: 관련 `--json` 봉투 원문 또는 캡슐 파일을 PR 본문에 붙인다
  (PR 템플릿 체크리스트). 리뷰어는 주장 대신 재계산으로 확인한다.
- **확장 축**: 서명·앵커·게이트·연합·선택적 공개·정산·감사 표준은 검증 사다리
  좌표 [#4463](https://github.com/edwardkim/rhwp/issues/4463)를 본다 — 병합 전
  기능은 규약이 아니라 로드맵이다.
- 기여 절차 전체는 Claude Code 스킬 `rhwp-contributor` 가 체크리스트로 안내한다.
