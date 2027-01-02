---
kind: canonical
status: active
canonical: mydocs/manual/pr_review_workflow.md
last_verified: 2026-12-13
---

# PR 리뷰 · 통합 워크플로우 매뉴얼

**대상**: rhwp 메인테이너, collaborator, 외부 PR 처리 담당
**역할**: 공통 계약과 조건별 절차의 라우터

이 문서는 안정적인 canonical 진입 경로다. 세부 명령과 역할별 절차를 모두 반복하지 않는다.
PR review를 시작하는 에이전트는 이 문서와 [조건별 가이드 선택표](pr_review/README.md)를 먼저 읽고,
선택표가 가리키는 자식 문서를 **작업 전에** 모두 읽는다.

## 1. 공통 계약

새 PR 준비·생성 전에는 [본인 미병합 PR 우선 처리](codex/docs_and_git_workflow.md#새-pr-생성-전에-확인할-항목)를
먼저 수행한다. **이미 리뷰어가 지정된 PR은 예외**로 구분하고, 나머지 기존 PR의 lint를 포함한
모든 CI 실패·오류를 신규 PR보다 우선 보정한다. 충돌·base 문제는 최신 `upstream/devel`로 rebase해 커밋·필수 검증·최신
head CI를 완료한 뒤 신규 PR을 진행한다. 메인터너 보정 요청과 원격 승인 조건도 위 정본을 따른다.

**새 PR 생성 전에는 제출 후보와 리뷰어 미지정인 본인 열린 PR 전체의 병합 시뮬레이션을
완료한다.** Draft도 검사하되 이미 리뷰어가 지정된 PR은 작업 중이므로 제외한다. 검사 대상의
충돌·실행 실패·미확인이 있으면 제출을 보류한다. 목록·제외 근거·고정 SHA·결과 기록은 위 정본의
[제출 전 병합 시뮬레이션](codex/docs_and_git_workflow.md#4-제출-후보와-본인-열린-pr의-병합-시뮬레이션)을 따른다.

리베이스로 새 devel의 PR을 반영하면 **현재 작업의 개선과 반영 PR의 기능 유지·개선**을 함께
검증한다. 충돌이 없었거나 CI가 통과했다는 사실만으로 기능 보존을 판정하지 않는다.
[리베이스 후 기능 보존 절차](pr_review/local_validation.md#리베이스로-반영한-pr의-기능-보존-검증)에 따라
새 base와 후보의 실제 동작·출력을 대조한다. 양쪽 요구를 충족하면 진행하며, 후퇴하면 보정 후
재검증한다. 후퇴·필수 증거 부족이 남으면 준비 완료·PR 생성·승인·통합을 보류한다.

모든 정식 PR review는 역할·작성자·PR 규모와 관계없이
[조판 원칙 준수 검토](pr_review/intake_and_review.md#27-조판-원칙-준수-검토)를 공통 항목으로 기록한다.
실제 diff와 PR 주장을 근거로 적용 여부를 먼저 판단하고, 적용 대상은 `AGENTS.md`의 공통 조판 원칙을
검토 head의 코드·증거와 대조한다. 비해당도 이유를 적는다. maintainer 일반, collaborator self,
collaborator 매개 외부 PR 모두 같은 기준을 사용하며, CI 통과가 이 검토를 대체하지 않는다.

조판·렌더링 영향 PR은 최신 SHA를 고정한 `upstream/devel`의 전쪽 Native/fresh WASM TSV를
후보 head와 같은 조건·페이지로 비교한다. **한 쪽·한 경로라도 2%p 초과 하락하면 90% 이상이어도
PR을 재검토하고 승인·통합을 보류한다.** 평균 상승·CI 통과로 상쇄하지 않는다.
계산·증거·base 갱신은 [devel 대비 실루엣 하락 재검토](verification/visual_verification_governance.md#upstream-devel-대비-페이지별-실루엣-하락-재검토)를 따른다.

collaborator·maintainer의 조판·렌더링 PR 검토에는
[정본 보호 TSV의 공식 두 자리 표시값 보존](verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)을
추가 적용한다. 페이지별 상승·동일만 허용하며 하락 시 준비 완료·PR 생성·승인·통합을 보류한다.
이 특별 보호 검증이나 원본 OTF 설치를 일반 사용자·외부 contributor의 제출 의무로 요구하지 않는다.

검증에 사용한 HWP/HWPX/PDF는 [검증 입력 커밋 확인](pr_review/intake_and_review.md#28-검증-입력-커밋-확인)을
모든 정식 PR review의 공통 항목으로 점검한다. 수용 근거로 쓴 파일은 검토 대상 commit에 포함하고,
실제로 실행한 파일과 commit의 내용이 같은지 확인한다. 단, **50 MiB(52,428,800바이트) 이상 PDF는
로컬에만 보관하고 PR에 포함하지 않으며**, 공통 입력 확인의 로컬 파일·SHA·전쪽 검증 증거로 점검한다.
그 외 파일은 `korea_downloads`, 임시 output 또는 외부 첨부에만 두고 검증을 완료 처리하지 않는다.
기존에 커밋된 동일 파일은 재사용하며 중복 사본을 추가하지 않는다.

rhwp의 PR 처리는 외부 contributor PR, collaborator self PR, collaborator가 매개하는 외부 PR을
구분한다. 권한과 변경 위치가 다르므로 한 경로의 예외를 다른 경로에 일반화하지 않는다.

- **maintainer**는 원본 저장소의 admin 또는 branch-protection bypass 권한을 가진 사람이다.
  코드 동작을 바꾸지 않는 merge 후 운영 기록만 devel에 직접 반영할 수 있다.
- **collaborator**는 write 권한이 있지만 branch protection을 우회하지 않으며, 원칙적으로 PR로
  변경을 반영한다.
- **contributor**는 외부 fork 또는 contributor branch에서 PR을 제출한 사람이다.

소스, 테스트, CI workflow, golden/baseline, 기존 샘플 변경은 maintainer라도 일반 PR과 최신 CI를
기본으로 한다. GitHub review, comment, push, ready 전환, merge, close는 각각 작업지시자의 명시 승인을
받은 뒤에만 수행한다. PR 병합과 후속 처리가 승인되면 해당 작업 전용 local branch/worktree 및 원본 저장소의
임시 원격 head branch 정리는 `post_merge.md` 7.7의 안전 조건을 확인한 뒤 별도 승인 질문 없이 수행한다.
기본·보호 branch, 다른 작업의 branch 및 contributor fork는 자동 삭제 대상이 아니다.
병합 뒤 nextest 실행 시간 자료를 갱신하는 동안 후속 문서와 증적은 로컬에서 준비한다.
[병합 SHA별 게시 결과](github_operations.md#nextest-실행-시간-자료-게시-확인)를 확인해 진행 조건을
충족한 뒤에만 후속 문서 커밋을 push하거나 후속 기록 PR을 병합한다. 관련 이슈와 원 PR에
증적과 검토 결과를 게시하고 종료 상태를 확인한 뒤 브랜치를 정리한다.
[후속 처리 실행 순서](pr_review/post_merge.md#7-필수-실행-순서)를 따른다.

Rust source 또는 Rust test/baseline helper가 바뀐 PR은 `local_validation.md` 4.3의 Rust lint 묶음
(format, native Clippy, WASM32 Clippy, workspace all-target Clippy)을 **PR 생성 전에** 통과해야 한다.
focused test 또는 과거 녹색 CI는 이 선행 lint gate를 대체하지 않는다. GitHub Full CI 재사용은 정확한
기존 code head를 재검토할 때의 광범위 회귀 생략 규칙일 뿐, maintainer 보정이나 새 code/test/baseline
commit의 lint 생략 규칙이 아니다.

렌더링 회귀의 추가·변경에는 역할과 관계없이 관련 모든 페이지의 Native/fresh WASM 일치율
90% 이상을 먼저 입증한다. 기존 회귀가 실패하면 **원본 출력 보정 → 독립 한컴 Print PDF로
90% 이상 확인 → 필요한 검사 변경** 순서로 처리하며, 실물 배치는 절대 px 좌표·고정 px 영역 대신
소유·순서·보존·포함·겹침 관계로 검사한다. 기여자·메인터너·콜라보레이터와 승인된 보정에 모두
적용한다. 다만 **완료된 페이지**의 Native/fresh WASM 2px 관용 실루엣 일치율이 각각98% 이상이고
독립 PDF와 직접 확대 판독을 마쳤으면 해당 쪽의 독립 기대 좌표를 ±2px 오차로 고정할 수 있다.
문서 전체98% 이상은 요구하지 않는다. [페이지별 px 회귀 조건](pr_review/visual_fixture_evidence.md#완료-페이지의-98-이상-실루엣과-px-좌표-회귀)을 따른다.
상세 조건은 [시각 선행 조건](pr_review/visual_fixture_evidence.md#렌더링-회귀-테스트-신규-추가의-시각-검증-선행-조건)과
[기존 기대값 재검토](pr_review/visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)를 따른다.

고정한 `upstream/devel`에서 이미 90% 미만인 원본에 등록되어 있던 부적합한 회귀는
[새 이슈 이관](pr_review/visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관) 절차로 처리한다.
동일 입력의 base/head 비교로 기존 미달을 확인하며 현재 수정으로 발생한 회귀는 구현을 고친다.
base의 시각 근거가 없으면 이관 판정을 보류한다.

90% 이상이어도 [수식·간격 확대 판독](pr_review/visual_fixture_evidence.md#90-통과-후-수식간격의-확대-판독)은
필수다. 변경 영역·알려진 차이·사용자 지적 영역의 모양·장평·미세 간격을 같은 배율로 대조하고,
확인된 결함은 점수 통과로 면제하지 않는다. 점수와 판독 결과를 분리해 완료·승인 여부를 판정한다.

### 1.1 최종 판정 용어와 원격 조치의 분리

모든 정식 `pr_N_review.md`는 최종 판정을 아래 셋 중 **정확히 하나**로 적는다. `close`,
`rebase 요청`, `comment 게시`, GitHub review의 `approve`, `merge`는 판정명이 아니라 그 판정 뒤에
작업지시자 승인을 받아 수행할 수 있는 별도 조치다.
review 문서는 제목 바로 다음 첫 절을 `## 최종 판정`으로 둔다. 현재 판정과 blocker 또는
merge 전 조건을 먼저 보여주고, 접수 정보·검증·증적은 아래에서 근거로 전개한다.

| 최종 판정 | 의미 | review 문서에 반드시 남길 내용 |
| --- | --- | --- |
| `승인` | 현재 검토 대상 head 또는 명시한 통합 head가 주장 범위의 증적과 적용 검증을 충족한다. | 검증한 SHA·범위·잔여 risk, merge 전 최신 head CI와 작업지시자 승인 조건 |
| `머지 보류` | 현재 head는 병합하면 안 된다. 증적 부족, 재현된 결함, CI 실패, 범위 밖 위험 중 적어도 하나가 blocker다. | blocker와 근거, 보류를 해제할 정확한 증적·수정·CI 조건, 원격 조치를 하지 않는다는 상태 |
| `메인터너 보정 후 수용 가능` | contributor 원 head 자체는 그대로 수용할 수 없지만, 범위를 제한한 maintainer 보정 commit을 적용한 통합 head는 수용 후보가 될 수 있다. | 원 head와 보정 SHA의 구분, 보정 이유·소유자, 보정 뒤 필요한 검증과 통합 PR 경로 |

`승인`은 GitHub의 review event 또는 admin merge 권한 행사를 뜻하지 않는다. 세 판정 어느 것도
최신 head의 required check, mergeability 재확인, 작업지시자의 원격 승인 게이트를 생략하지 않는다.
`메인터너 보정 후 수용 가능`은 원 contributor PR을 직접 merge해도 된다는 뜻이 아니며, 보정이 포함된
명시적 integration head만 다음 단계의 검토 대상이 된다.

### 1.2 PR 번호 채번과 review 기록

PR 번호는 PR을 생성할 때 채번된다. 따라서 collaborator self PR의 번호 기반 review 기록은
다음 순서로 같은 PR에 포함한다.

단, 원 PR에 CI workflow·action·CI 실행/재사용 판정 정책 변경이 포함되면 아래 trailing 경로 대신
[옵션 2: 원 PR 병합 후 별도 후속 기록 PR](pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)을
적용한다. 원 코드의 Full CI와 실제 검토·merge 승인 조건은 그대로 충족한다.

1. 구현과 [로컬 사전 검증](pr_review/local_validation.md) 4.3 및 해당 보조 절차의 필수 검증을
   빠짐없이 완료한 후보 commit을 원격 작업 branch에 push한다. 실패·미실행은 PR CI에 넘기지 않는다.
2. 작업지시자의 PR 생성 승인 후 Open PR을 생성해 번호 `N`을 받는다. 완료된 후보에
   번호만 확보하려고 Draft를 생성하지 않는다.
3. 같은 PR의 정확한 code head SHA에 대한 required check와 변경 범위상 필요한 GitHub Actions가
   모두 완료되어 성공할 때까지 기다린다. 로컬 검증 성공이나 PR 채번만으로 다음 단계에 가지 않는다.
4. collaborator self PR은 reviewer를 지정하지 않고 `pr_N_review.md`와 필요한 review_impl·오늘할일에
   검증한 code SHA, CI run URL과 실제 결과를 기록한다. 문서-only trailing commit을 같은 source
   branch에 만들고 3.2.1의 push 전 검증을 통과한 뒤 push한다.
5. review 기록이 포함된 최신 trailing head의 required check를 확인하고, 작업지시자 승인 후 merge한다.

code head CI가 진행 중·실패·취소·미실행이면 review·오늘할일 trailing commit을 만들거나 push하지
않는다. 코드 보정이 필요하면 새 code head의 CI 성공을 먼저 확인한다. 상세 순서는
[collaborator self PR의 기록 시점](pr_review/collaborator_self_merge.md#821-pr-채번과-오늘할일-생성갱신-시점)을 따른다.

외부 contributor PR처럼 PR이 이미 존재하는 경우에는 발급된 번호로 바로 review 접수를 시작한다.
체리픽 통합은 원 PR별 archive 검토 문서를 로컬에서 작성·커밋한 뒤 통합 PR을 생성한다.
[여러 PR 체리픽 누적 검토](pr_review/multi_pr_update_branch.md#421-여러-pr-체리픽-누적-검토)를 따른다.
조판·렌더링 영향이 있으면 원 PR마다 제출한 Native·fresh WASM 전쪽 TSV를 최종 통합 후보와 같은 페이지끼리
비교한다. 한 쪽이라도 원 PR보다 낮으면 하락폭에 관계없이 원인을 검사하고 해결한 뒤 전쪽을 재검증한다.
하락 또는 대응 증적 누락이 남아 있으면 통합 PR의 제출·승인·병합을 보류한다.
[원 PR 대비 시각 하락 확인](pr_review/multi_pr_update_branch.md#원-pr-대비-시각-하락-확인)을 따른다.
**일반 제출은 검증을 완료한 Open PR이며, 특별한 사유 없는 Draft 생성은 금지한다.** Draft는
미완성 설계 논의·WIP 공유 목적과 그 상태 변경을 작업지시자가 명시적으로 승인한 경우에만 사용한다.
일반 PR 생성 승인, 번호 확보·CI 시작·대기와 필수 검증 실패·미완료는 예외 사유가 아니다.
예외 Draft의 본문에도 목적·미완료 항목·완료 계획을 적고, Ready 전환 전 필수 검증을 모두 완료한다.
정확한 생성 순서와 승인 게이트는
[문서와 Git 워크플로우](codex/docs_and_git_workflow.md#internal-task-pr-approval)를 따른다.

### 1.3 문서 trailing commit을 위한 반복 동기화 금지

다른 PR의 `devel` 병합이나 오늘할일 갱신만을 이유로 검토 중인 source branch에
`upstream/devel`을 반복 merge/rebase하지 않는다. CI를 통과한 code head를 유지하고,
최신 devel의 해당 오늘할일 변경 구간을 읽되 전체 파일이나 다른 PR 기록을 source branch에
복사하지 않는다. 변경되지 않은 경계에 이번 기록만 추가하고, 3.2.1의 **push 전 병합·링크 검증**을
통과한 문서-only trailing commit만 push한다. 실제 충돌·branch protection의 필수 최신화·명시적인 코드 통합 지시는 별도로
판단하며, 상세 순서는 [review-only의 base 전진 처리](pr_review/review_only_fast_pass.md#a0-검토-중-base-전진과-오늘할일-갱신)를 따른다.

## 2. 필수 라우팅

라우팅 판정에는 PR·이슈 metadata, diff, CI 상태를 읽는 행위만 사용한다. 이 판정 단계에서는 reviewer
assign, branch fetch, comment, push 같은 상태 변경을 하지 않는다.

1. 이 모 문서와 [조건별 가이드 선택표](pr_review/README.md)를 읽는다.
2. 아래 표에서 **기본 경로 하나**를 고른다.
3. 변경 범위와 현재 상태에 해당하는 **보조 경로를 모두** 고른다.
4. reviewer assign, local fetch, review 문서 작성, GitHub 변경처럼 상태를 바꾸기 전에 다음 형식으로
   상태 보고 또는 review 문서에 기록한다.

~~~text
base route: <문서명>
modifiers: <없음 또는 문서명 목록>
loaded documents: pr_review_workflow.md, pr_review/README.md, ...
current head: <작성 시점 참고 SHA 또는 재확인 필요>
~~~

| 기본 경로 | 적용 조건 | 반드시 읽을 문서 |
| --- | --- | --- |
| maintainer 일반 | maintainer가 외부 PR을 검토·통합·후속 처리 | [maintainer 일반 경로](pr_review/maintainer_general.md) |
| collaborator self-merge | collaborator가 본인 PR을 merge 후보로 준비 | [collaborator self-merge](pr_review/collaborator_self_merge.md) |
| collaborator 매개 외부 PR | collaborator가 contributor PR head에 검토 기록 또는 보정을 더함 | [collaborator 매개 외부 PR](pr_review/collaborator_external_pr.md) |

| 보조 경로 | 적용 조건 | 반드시 읽을 문서 |
| --- | --- | --- |
| 접수·리뷰 기록 | 모든 정식 PR review | [PR 접수와 리뷰 기록](pr_review/intake_and_review.md) |
| 로컬 검증 | fetch, merge simulation, Cargo, npm, fixture 검증을 수행 | [로컬 검증](pr_review/local_validation.md) |
| 첫 기여자 외부 PR | rhwp에 처음 기여하는 외부 contributor PR | [첫 기여자 외부 PR 처리](pr_review/first_time_contributor.md) |
| 시각·fixture 증적 | renderer/layout/paint, HWP/HWPX/PDF sample, 기준 PDF, 페이지·표·wrap·clipping 주장 | [시각·fixture 증적](pr_review/visual_fixture_evidence.md) |
| 다수 PR·update branch | 대량 유입, 누적 cherry-pick, stale SHA CI 취소, update branch 발생 | [다수 PR과 update branch](pr_review/multi_pr_update_branch.md) |
| review-only fast-pass | code PR 뒤 review 기록만 추가하거나 PR 전체가 문서·허용된 신규 기준 자료뿐임 | [review-only fast-pass](pr_review/review_only_fast_pass.md) |
| merge 후 | 원 코드 PR 또는 후속 기록 PR이 merge됨 | [merge 후속 처리](pr_review/post_merge.md) |
| 재작업·예외 | close/rework, Dependabot, 오래된 base, 대형 PR | [재작업과 예외](pr_review/rework_and_exceptions.md) |

기본 경로 또는 보조 경로가 애매하면, 상태 변경 없이 필요한 metadata를 더 확인한 뒤 작업지시자에게
판단을 요청한다. 편의상 모든 자식 문서를 읽는 방식은 금지한다. 기본 경로 하나와 실제 조건에 맞는 보조
문서만 읽어야 누락과 불필요한 절차를 함께 줄일 수 있다.

## 3. 병렬 실행과 순차 게이트

모든 OS에서 Cargo 검토 명령은 기본 rhwp 작업공간의 `target/pr-review` 한 곳을 공유해 **순차 실행**한다.
서로 다른 review worktree에서도 같은 절대 target 경로를 전달하며 PR·이슈별 target은 만들지 않는다. 긴 baseline은 별도
Cargo 명령을 동시에 띄우지 말고 `.config/nextest.toml`의 nextest priority로 같은 run 안에서 먼저
스케줄한다. 이는 고정 target cache의 재사용과 실행 중 산출물의 무결성을 함께 보장한다.

### 3.1 GitHub Actions의 실제 병렬 구조

[CI workflow](../../.github/workflows/ci.yml)는 다음 의존 그래프로 동작한다. PR review 담당자는 CI가
모든 job을 순차 실행한다고 가정하지 않는다.

~~~text
CI preflight
    ├─ Frontend unit/package gate (해당 mode만 실행)
    ├─ Lint (rust=true일 때만)
    ├─ Native Skia tests (native=true, lint 결과를 조건부 확인)
    └─ Rust builders (rust=true, lint success, frontend 예상 결과)
                         │
          Default-feature tests: slow + 일반 shard 1/3, 2/3, 3/3
          (자기 builder success, Native는 required→success / 미해당→skipped)
                         │
                 Build & Test 영향축 집계
~~~

- Frontend unit/package gate는 `frontend_mode`에 맞는 job 하나만 실행하고, Rust lint는
  `rust_required=true`일 때만 실행한다. 둘은 preflight 뒤 서로 독립적으로 시작할 수 있다.
- slow+`2` builder, regular `1` builder, regular `3` builder는 Rust가 필요하고 lint가 성공했으며,
  frontend job이 mode에 맞게 success 또는 skipped인 뒤 실행한다. 각 builder는 자기 Cargo test
  target만 빌드해 `slow`, `1`, `2`, `3` archive 중 맡은 항목만 upload한다.
- Native Skia job은 `native_skia_required=true`일 때만 실행한다. Rust lane이 같이 필요하면 lint success,
  Rust가 불필요하면 lint skipped를 요구하고 frontend mode의 예상 결과도 확인한다.
- `slow shard`와 일반 `2/3`은 slow+`2` builder, 일반 `1/3`은 regular `1` builder, 일반 `3/3`은
  regular `3` builder 성공 뒤 시작한다. Native가 필요하면 Native success, 필요하지 않으면
  skipped를 요구한다. 네 worker는 독립 job이며 집계 job이 각 영향축의 `success|skipped` 조합을 확인한다.
- review-only fast-pass는 heavy job이 skipped일 수 있다. 이때도 preflight와 branch protection이
  요구하는 집계 상태를 최신 PR head 기준으로 확인한다.

CodeQL, Render Diff 등 별도 workflow의 결과도 같은 PR head 기준으로 관찰할 수 있다. 이전 head의 run은
현재 head의 required check로 취급하지 않으며, update branch가 있으면 해당 보조 경로의 stale-run 규칙을
따른다.

### 3.2 CI 대기 중 병렬로 가능한 일

아래 작업은 같은 최신 head를 기준으로 하고 결과를 다시 확인하는 조건에서 CI 대기와 병렬로 수행할 수 있다.

- PR/이슈 metadata, diff, 기존 보고서, 기존 CI log의 읽기 전용 조사
- review 문서의 사실·검증 계획 초안, 시각 증적의 출처와 SHA-256 목록 작성
- merge 후 사용할 issue/PR comment의 **초안** 작성
- 다른 PR의 접수 분류. 단, 각 PR의 reviewer assign과 최종 판단은 해당 PR별로 기록한다.

CI가 끝난 뒤 또는 contributor가 새 commit을 push한 뒤에는 head SHA, mergeable 상태, required check를
다시 읽는다. 초안·이전 CI 결과를 최신 head의 최종 판정으로 재사용하지 않는다. 새 head가 최신
`devel` 병합 또는 update branch를 포함하면 로컬 `devel`과 visibility review branch도 같은 기준선으로
갱신하고, PR 고유 diff와 재실행할 검증 범위를 다시 판정한다. 상세 절차는
[다수 PR과 update branch](pr_review/multi_pr_update_branch.md)의 "2.6 검토 중 기준선 갱신"을 따른다.
collaborator가 contributor PR head에 review-only 기록을 직접 push할 예정이면, 최종 archive review·오늘할일·
증적 commit은 새 head를 fetch하고 reviewer 기록을 그 위의 단순 trailing commit으로 정렬한 뒤에만 만든다.
문서 기록만 만들기 위해 최신 `devel`을 contributor branch에 merge하거나 rebase하지 않는다. branch가 최신
base 반영을 강제하지 않는 정책이면, 같은 PR·같은 source repository·같은 code candidate SHA의 녹색 aggregate를
재사용해 trailing review-only commit을 fast-pass할 수 있다. contributor가 source·test를 새로 push한 경우에는
그 새 code head의 CI를 먼저 통과시킨 뒤 review 기록을 한 번만 이어 붙인다.

PR 자체가 workflow·action·CI impact 정책을 바꾼 경우에는 PR head의 이 판단을 그대로 신뢰하지 않는다.
기본 브랜치 trusted controller가 exact Full candidate와 review-only tail을 증명한 same-repository PR만
[review-only fast-pass의 A.1](pr_review/review_only_fast_pass.md#a1-ci-실행-정책을-바꾼-pr의-trusted-재사용)에
따라 예외 처리한다. controller가 아직 `main`에 활성화되지 않았거나 status가 불완전하면 Full CI를 기다린다.

단, GitHub의 `MERGEABLE` 표시는 텍스트 충돌이 없다는 참고값일 뿐 최신 `devel`과의 컴파일·테스트 호환을
보장하지 않는다. source가 공용 struct·trait·API를 바꾼 뒤 최신 `devel`이 그 API의 초기화·호출부를
추가했다면 current-base merge tree의 CI가 실패할 수 있다. 이 사실이 `git merge-tree` 또는 최신 PR head의
GitHub CI로 확인된 경우에는 문서 기록 경로가 아니라 코드 호환 보정 경로로 전환한다. 외부 contributor commit은
재작성하지 않고, 필요한 경우에만 현재 contributor source branch에 정확한 최신 `upstream/devel`을 merge한 뒤
호환 보정 code/test commit을 분리한다. 이 경로는 [collaborator 매개 외부 PR의 최신 `devel` 호환 보정](pr_review/collaborator_external_pr.md#9314-최신-devel-호환-보정)을
따르며, 새 code head는 반드시 Full CI를 다시 통과해야 한다.

#### 3.2.1 최신 `devel` 오늘할일을 보존하는 trailing 기록

contributor source branch의 `mydocs/orders/YYYYMMDD.md`가 최신 `upstream/devel`보다 오래될 수 있다.
이 경우 review 기록을 추가하려고 최신 `devel`의 오늘할일 전체를 source에 복사하거나 `devel`을 merge/rebase하면,
source에 없는 archive link를 도입하거나 today add/add 충돌과 불필요한 full CI를 만들 수 있다.

1. `git fetch upstream devel` 뒤 `git diff HEAD..upstream/devel -- mydocs/orders/YYYYMMDD.md`로 최신 base의
   변경 구간을 확인한다.
2. contributor source에 이미 있는 오늘할일은 보존하고, 현재 PR의 항목만 위 diff에서 변경되지 않은 section
   경계에 추가한다. 최신 `devel`의 다른 PR 기록을 source branch에 복사하지 않는다.
3. trailing 문서 commit을 **로컬에만** 만든 뒤 정확한 base/head SHA를 고정하여 merge simulation을
   수행한다. **remote push 전에** 충돌 없는 종료 코드 0, merge tree의 `git diff --check`, 변경한
   오늘할일·review 문서의 Markdown 링크 검사가 모두 통과해야 한다. 검사하는 링크 대상은 source
   checkout이 아니라 실제 merge tree다. 실패·미실행·결과를 확인할 수 없는 경우 push하지 않는다.
4. merge tree의 오늘할일에 최신 base의 기존 기록과 이번 PR 기록이 함께 있고 삭제·중복이 없는지
   확인한다. 새 파일의 add/add와 기존 파일의 동일 EOF append 모두 충돌할 수 있다. 최신 파일을 읽었거나
   두 내용을 문자열로 합쳤다는 사실, staged whitespace 통과, 이전 head의 `MERGEABLE`은 대체 증거가 아니다.
5. push 직전에 원격 base SHA와 원 PR head가 검사 기준에서 바뀌지 않았는지 다시 조회한다. base가
   전진했으면 새 base를 fetch하고 위 simulation·링크·기록 보존 검사를 다시 수행한다. contributor head가
   바뀌었으면 덮어쓰지 않고 새 head 기준으로 기록을 정렬한다. push 뒤에는 새 head의 GitHub mergeability와
   required CI를 확인한다. 검사 이후의 원격 변경까지 영구적으로 충돌이 없다고 보장하지 않는다.

병합 시뮬레이션의 최소 실행 형태는 다음과 같다. `--write-tree`는 source branch나 작업 파일을 병합하지
않고 Git object만 계산한다. 종료 코드를 무시하거나 파이프의 마지막 명령 성공으로 덮지 않는다.

```sh
git fetch upstream devel
base_sha=$(git rev-parse upstream/devel)
head_sha=$(git rev-parse HEAD)
if ! merge_result=$(git merge-tree --write-tree "$base_sha" "$head_sha"); then
  printf '%s\n' "$merge_result" >&2
  exit 1  # 충돌 또는 계산 오류: push 금지
fi
merge_tree=$(printf '%s\n' "$merge_result" | sed -n '1p')
git diff --check "$base_sha" "$merge_tree" -- mydocs || exit 1
# 이어서 merge_tree의 변경 문서 링크 및 오늘할일 기록 보존을 검사한다.
# push 직전 원격 base/head SHA를 재조회해 기준이 달라졌으면 다시 검증한다.
```

`base SHA / local trailing head SHA / merge tree SHA / 충돌·공백·링크·기록 보존 결과`를 상태 보고 또는
검토 기록에 남긴다. GitHub에서 DIRTY가 된 뒤 고치는 것은 이 사전 게이트의 정상 절차가 아니다.
오늘할일 충돌만 있으면 source의 기존 기록을 유지하고 이번 항목을 양쪽에서 변경되지 않은 다른 section
경계로 옮겨 다시 검사한다. CI를 재사용하려고 충돌을 무시하거나 다른 작업의 항목을 삭제하지 않는다.

이 방식은 source history를 선형으로 유지하면서, 실제 merge tree에는 최신 `devel`의 기존 오늘 기록과
현재 PR 기록이 함께 남는지 확인한다. 변경되지 않은 경계를 찾을 수 없거나 simulation이 충돌하면 source에
`devel`을 억지로 병합하지 말고 작업지시자에게 보고한다. 불가피하게 current base를 병합해 오늘할일 충돌을
해소한 경우에는 [review-only fast-pass](pr_review/review_only_fast_pass.md)의 `mydocs/` 한정 bridge 검증을
따르며, source·test·workflow·증적 파일 충돌 해소에는 이 예외를 적용하지 않는다.

#### 3.2.2 녹색 GitHub code head의 중복 로컬 전체 회귀 생략

외부 또는 collaborator PR을 **검토**하는 단계에서, 정확한 code head가 이미 GitHub의 Full CI와
변경 범위에 맞는 별도 required check(CodeQL, Render Diff 등)를 모두 통과했고, 검토자가 그 뒤에
source·test·fixture·workflow 보정을 추가하지 않았다면 같은 전체 Rust 회귀를 로컬에서 다시 실행하지
않는다. 이 예외는 contributor의 PR 생성 전 사전 검증이나 maintainer 보정 뒤의 검증 의무를 줄이지 않는다.

다음 조건을 모두 확인해야 한다.

1. review 문서에 기록한 code candidate SHA와 GitHub 녹색 run의 head SHA가 정확히 같다.
2. candidate 뒤의 변경은 review·오늘할일 등 review-only 문서이거나, 검증한 current-base merge tree의
   `mydocs/` 한정 bridge다. 코드, test, fixture, baseline, workflow, PDF/asset 보정은 하나도 없다.
3. 현재 `upstream/devel`과의 merge simulation이 충돌 없이 통과했거나, 허용된 `mydocs/` bridge 검증을
   통과했다. 이때도 `git diff --check`와 변경 문서 링크 검사는 실행한다.
4. renderer/layout 계열이면 focused Rust test와 실제 WASM/브라우저 또는 동등한 시각 검증을 별도로
   실행해, GitHub 전체 회귀가 놓칠 수 있는 이번 검토의 핵심 경로를 확인한다.

이 조건에서는 [로컬 검증의 `release-test` 전체 nextest 회귀](pr_review/local_validation.md)와 Native Skia 전체 묶음처럼 이미 같은 code
candidate에서 성공한 광범위 로컬 회귀를 중복 실행하지 않는다. 이미 시작한 명령을 중지했다면 결과를
`PASS`로 기록하지 말고 중지 사실과 이유를 적는다. review 문서에는 candidate SHA, 재사용한 GitHub
run URL 또는 run 번호, 실행한 focused 검증, 생략한 전체 검증과 사유를 모두 남긴다. 최신 head의
fast-pass 또는 Full CI aggregate 성공은 여전히 merge 직전 다시 확인한다.

### 3.3 순차로 유지할 일

공유 상태를 바꾸거나 선행 결과가 필요한 작업은 아래 순서를 지킨다.

- checkout·worktree가 달라도 같은 기본 작업공간의 `target/pr-review`를 공유하는 cargo test, cargo clippy, cargo build,
  wasm-pack은 [공용 빌드 대기열](pr_review/local_validation.md#공용-빌드-대기와-검토-sha-재확인)에서
  순차 실행한다. 전체 회귀 전에 임시 글꼴과 Skia fixture 접근을 확인한다. 비용이 큰 검증 직전과
  완료 직후에는 후보·원 PR 전체·devel의 고정 SHA를 대조한다. 장시간 테스트는
  `.config/nextest.toml`의 우선순위로 같은 nextest 실행 안에서 먼저 시작한다.
- 전체 integration 회귀를 `cargo test --profile release-test --tests`로 대체하지 않는다. 이 명령은
  unsharded libtest 경로이며, 표준 PR review 경로는
  [로컬 검증](pr_review/local_validation.md#고정-review-target과-실행-환경)의 `--locked` nextest
  명령이다. `cargo test`는 해당 문서가 이름을 지정한 focused 또는 Native Skia lib 검증에만 사용한다.
- branch fetch 이후의 merge simulation, cherry-pick, conflict resolution, commit, push, update branch,
  merge와 stale run force-cancel은 대상 SHA를 확인한 뒤 순차로 실행한다.
- 실제 GitHub review/comment, issue close, PR close는 승인과 선행 조건이 갖춰진 뒤에만 게시한다.
- merge 후에는 merge SHA 확인 → 문서·asset의 devel 반영 → 최종 devel sync → issue 상태 확인 및
  comment → branch/worktree/임시 산출물 정리 순서를 지킨다. 임시 산출물은
  [`output/` 전체 제거](pr_review/post_merge.md#77-branch-worktree-검토-전용-target-정리)를
  수행하며 필수 증거를 밖으로 보존한 뒤 디렉터리의 부재까지 확인한다. 공유 `target/pr-review`는 보존한다. 이때 worktree 정리에는 commit을
  만들지 않았더라도 이번 PR의 diff·CI·재현·검증만을 위해 만든 local 검토 worktree를 포함한다. raw image
  URL을 쓰는 comment는 asset이 devel에 존재한 뒤에만 게시한다.

서로 다른 host, worktree, CARGO_TARGET_DIR, Cargo home이 실제로 분리된 경우에도 로컬 Cargo 병렬 실행은
이 매뉴얼의 기본 경로가 아니다. 필요하면 별도 작업 계획과 작업지시자 승인을 받아 lock·disk·결과 귀속을
명확히 한 뒤에만 사용한다.

### 3.4 GitHub Markdown 본문 전송

사용자와 기여자에게 공개되는 PR 본문·review·PR comment·issue comment는 한국어 **존댓말**로 작성한다.
감사·보정 사유·검증 결과·남은 차이를 `합니다/했습니다` 문장으로 설명하고, 반말이나 명령형으로
기여자에게 책임을 돌리지 않는다. review 문서의 comment 계획도 게시할 문안을 존댓말로 준비한다.
이 규칙은 사실관계와 검증 범위를 정확히 적어야 하는 기존 요건을 대체하지 않는다.

여러 단락의 review·comment·issue comment에는 실제 LF 줄바꿈을 전송한다. 셸 큰따옴표 안의 `\n`은
줄바꿈이 아니라 문자 그대로이므로 `--body "...\n..."` 또는 `--comment "...\n..."`로 게시하지 않는다.

- PR review와 PR comment는 실제 줄바꿈을 담은 임시 Markdown 파일을 만들고 `--body-file`로 보낸다.
  `gh pr review N --repo edwardkim/rhwp --approve --body-file <review.md>`,
  `gh pr comment N --repo edwardkim/rhwp --body-file <comment.md>`처럼 실행한다.
- 여러 단락의 issue 후속 기록은 `gh issue close N`과 `gh issue comment N --body-file <comment.md>`로
  분리한다. `gh issue close --comment`는 한 줄의 짧은 기록에만 쓴다.
- `gh api --input <json>`을 쓸 때는 JSON의 `\n` escape가 실제 LF로 해석되는 유효 JSON인지 확인한다.
- 게시 직후 해당 review/comment API의 `body`를 읽어 literal `\\n`이 남지 않았는지 확인하고, 임시 본문
  파일은 정확한 경로만 정리한다.

#### 3.4.1 Windows PowerShell 한글 본문

Windows PowerShell 5.1의 here-string을 `gh ... --body-file -`에 직접 pipe하면 현재 console code page나
UTF-8 BOM이 `gh` 표준입력에 섞일 수 있다. 그러면 GitHub에는 한글이 `??`로 치환되거나 본문 첫 글자
앞에 보이지 않는 BOM이 남는다. 한글을 포함한 다단락 PR 본문·review·comment에는 **UTF-8 without BOM
파일 경로**만 사용한다.

```powershell
$body = @'
## 변경 요약

- 한글 본문 예시
'@
$bodyPath = Join-Path $env:TEMP "rhwp-pr-body-$PID.md"
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($bodyPath, $body, $utf8NoBom)

# 생성 또는 수정 중 하나를 사용한다.
gh pr create --repo edwardkim/rhwp --base devel --head <branch> --body-file $bodyPath
gh pr edit <N> --repo edwardkim/rhwp --body-file $bodyPath

$posted = (gh pr view <N> --repo edwardkim/rhwp --json body | ConvertFrom-Json).body
if ($posted.Length -eq 0 -or [int][char]$posted[0] -eq 0xFEFF -or $posted.Contains('??')) {
    throw 'PR 본문 UTF-8 전송을 다시 확인하세요.'
}
Remove-Item -LiteralPath $bodyPath
```

`<N>`은 `gh pr create`가 성공한 뒤 실제 번호로 바꾼다. create 직후 본문을 검증할 때는 같은 방식으로
`gh pr view`를 실행한다. `??`가 문서 내용으로 의도된 경우에는 그 검사 대신 예상한 한글 제목·문장을
`Contains()`로 확인한다. 임시 파일은 정확한 `$bodyPath`만 정리하며, `.env`·token·server URL을 본문이나
검증 출력에 넣지 않는다.

## 4. review 산출물의 공통 규칙

PR review 문서는 merge 후에도 모순되지 않아야 한다. draft, mergeable, head SHA, CI 상태는
작성 시점 참고값으로만 적고, 최종 조건에는 항상 최신 head의 CI와 작업지시자 승인을 둔다.

### 4.1 완료한 검증의 시제

로컬 CI 성격의 검증(Cargo, npm, lint, fixture, 시각 검증)을 이미 실행해 종료 결과를 얻었다면,
review 문서에는 계획형이나 미래형으로 쓰지 않는다. 실행한 명령, 대상 head, 결과를 과거형 사실로
기록한다.

- 올바른 예: "로컬 검증의 `release-test` 전체 nextest 회귀를 실행해 통과했다."
- 잘못된 예: "PR 전에 전체 테스트를 실행할 예정이다."

아직 실행하지 않은 GitHub Actions, contributor의 새 push, 작업지시자 승인 뒤의 ready 전환·merge·
후속 정리는 미래 조건으로 분리해 적을 수 있다. 완료된 로컬 결과와 대기 중인 외부 조건을 한 문장에
섞어 검증 상태가 불명확해지지 않게 한다.

review 문서 경로, review_impl 작성 조건, 사전 판단 report의 범위는 선택한 기본 경로와
[PR 접수와 리뷰 기록](pr_review/intake_and_review.md)을 따른다. 시각 검증을 실제 판단 근거로 사용하면
문서 비교 절차의 정본으로 [PDF/SVG visual sweep 가이드](verification/visual_sweep_guide.md#github-merge-comment)를
사용한다. 임시 output 경로만 남기지 말고, 대표 review PNG를 mydocs/pr/assets 아래 안정 경로에 보존한 뒤
그 경로를 review 문서와 실제 GitHub comment에 사용한다. **PR 생성·검토 요청 전에는** 최종 PR head의
repository와 SHA로 고정한 review·overlay PNG를 PR 본문 Markdown 이미지로 표시한다. head가 바뀌면
새 캡처·새 URL로 본문을 갱신하고, `gh pr view --json body` 및 asset API 조회와 PR 화면으로 표시를 확인한다.
merge 후에는 같은 asset을 merge SHA 고정 URL로 바꾸어 contributor comment에 남긴다. 이때 대표 review PNG 자체를 열어 도구 라벨,
한글 glyph, 수치 표기, overlay legend가 판독 가능한지 확인하고, 깨진 라벨이나 판정 오해 소지가 있으면
merge 전 보정하거나 별도 issue로 분리해 review 문서에 적는다. merge 후 comment에는 Visual Sweep 정본
link와 review 문서의 실제 수치·결론을 함께 남기며, PNG는 merge commit SHA 고정 raw URL로 표시한다.

renderer/layout/typeset/paint 등 사용자-visible 렌더링 변경에 HWP/HWPX/PDF fixture가 붙어 있으면
"시각 검증을 판단 근거로 사용한 경우"가 아니라 **시각 검증 필요 후보**로 먼저 분류한다. 이때 원 PR의
before/after 이미지나 한컴 수치만 확인하고 maintainer의 직접 visual sweep 또는 동등한 판정 없이
최종 판정을 `승인`으로 내리지 않는다. 직접 수행하지 못했으면 review 문서와 PR comment에
`visual sweep 미실행`, `원 PR 증적만 확인`, `보류/조건부 보류` 중 하나를 명시한다.

### 4.2 시각 증적 PR comment 계획

시각 검증을 `승인`의 근거로 사용한 개별 review 문서는 제목 바로 아래의 `## 최종 판정`에
현재 결론을 먼저 표시하고, 상세 근거 절에 `Merge 후 contributor PR comment 계획`을 포함해야 한다.
이 절은 merge 뒤 새로 추정하거나 임시
output에서 수치를 옮기는 일을 막기 위한 사전 기록이며, 최소한 다음을 적는다.

1. [Visual Sweep의 GitHub merge comment 정본](verification/visual_sweep_guide.md#github-merge-comment) direct link
2. 실제 확인한 대상 페이지, flagged 후보 수, `pixel_match`, `visual_accuracy_proxy_percent`, 사람의 판정과 수치의 한계
3. `mydocs/pr/assets/` 아래 representative review PNG의 안정 경로와 `<merge-commit-sha>`를 넣은 raw URL 형식
4. asset이 merge commit을 통해 `devel`에 존재하고 최신 head의 merge가 완료된 뒤에만 `--body-file`로 게시하며,
   게시 뒤 API 재조회로 실제 Markdown과 이미지를 확인한다는 조건

시각 검증을 실행하지 못한 경우에도 같은 절에 미실행 범위와 보류 사유를 적는다. 이 상태에서는 없는 수치나
이미지 URL을 계획으로 만들지 않으며, 최종 판정을 `승인`으로 쓸 수 없다. 임시 `output/` 경로만 적거나
merge 뒤 게시할 comment를 review 기록에 남기지 않는 것은 완료된 시각 증적으로 인정하지 않는다.

## 5. 기존 절 번호 대응

기존 링크 경로인 이 파일은 유지한다. 과거 review 문서와 보고서에 남은 절 번호를 해석할 때는 아래 표를
사용한다. 역사 문서를 이관만을 이유로 일괄 수정하지 않는다.

| 이전 절 | 현재 문서 |
| --- | --- |
| 2.0, 2.5, 4.2.1 | [다수 PR과 update branch](pr_review/multi_pr_update_branch.md) |
| 2.1–2.4, 3.1–3.4 | [PR 접수와 리뷰 기록](pr_review/intake_and_review.md) |
| 2.6, 3.5, 3.5.1 | [시각·fixture 증적](pr_review/visual_fixture_evidence.md) |
| 4.1, 4.1.1, 4.2, 4.3, 4.3.1, 4.3.2, 4.4 | [로컬 검증](pr_review/local_validation.md) |
| 5–6 | [maintainer 일반 경로](pr_review/maintainer_general.md) |
| 7, 7.1–7.8 | [merge 후속 처리](pr_review/post_merge.md) |
| 8, 8.2.1 | [collaborator self-merge](pr_review/collaborator_self_merge.md) |
| 9, 9.2.1, 9.3.1 | [collaborator 매개 외부 PR](pr_review/collaborator_external_pr.md) |
| 9.3.2 | [review-only fast-pass](pr_review/review_only_fast_pass.md) |
| 10–13 | [재작업과 예외](pr_review/rework_and_exceptions.md) |

## 6. 문서 유지 규칙

새 규칙은 공통 계약이면 이 문서에, 특정 역할·변경 범위·상태에서만 필요한 절차이면
pr_review/의 해당 자식 문서에 둔다. 같은 명령과 조건을 모 문서와 자식 문서에 복제하지 않는다.

새 자식 문서를 추가하거나 조건을 바꿀 때는 이 문서의 라우팅 표, pr_review/README.md,
mydocs 문서 지도와 AGENTS.md의 로딩 지침을 같은 변경에서 함께 갱신한다. 정보구조 변경이므로
문서 링크와 메타데이터 검사를 수행한다.
