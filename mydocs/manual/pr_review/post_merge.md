---
kind: guide
status: active
canonical: mydocs/manual/pr_review_workflow.md
last_verified: 2026-12-13
---

# Merge 후속 처리

이 가이드는 원 코드 PR 또는 후속 기록 PR이 merge된 뒤의 종료 절차다. 과거 review 기록의 참조 호환을 위해
7.x 절 번호를 유지하지만, 이 파일의 상세 절은 **실제 실행 순서**로 배치한다. comment 초안이나 read-only
확인은 병렬로 준비할 수 있지만, close·comment 게시·branch 삭제는 선행 gate를 앞지르지 않는다.

## 7. 필수 실행 순서

1. 원 코드 PR의 merge 완료와 merge SHA를 확인한다. 검증 CI는 병합 전 PR에서 완료한다.
   병합 뒤 CI·CodeQL·Adapter·Proptest·Oracle 검증을 시작하거나 재실행하지 않는다.
   예상 밖 실행은 트리거 회귀로 조사한다. [실행 경계](../github_operations.md#병합-후-자동-실행-정책-7070)를 따른다.
2. 검토 문서·증적·오늘할일의 후속 반영 필요 여부를 결정한다. nextest 실행 시간 자료를
   갱신하는 동안 문서 이동, 증적 준비와 로컬 커밋까지 진행할 수 있다.
3. **후속 문서 커밋을 push하기 전에** 원 PR의 병합 SHA로
   [nextest 실행 시간 자료 게시 결과](../github_operations.md#nextest-실행-시간-자료-게시-확인)를 확인한다.
   게시 완료 또는 표에 명시된 진행 조건을 확인한 뒤 메인테이너 직접 반영 또는 후속 기록 PR을 진행한다.
   후속 기록 PR을 병합할 때도 최신 `devel`에 대해 같은 조건을 확인한다.
4. 최종 devel을 upstream/devel로 fast-forward한다.
5. 미리 준비한 증적의 merge SHA와 게시 링크를 확인한다. 완전히 해결된 관련 issue에 증적과
   해결 근거를 게시한 뒤 닫고, 종료 상태를 확인한다.
6. 기여자에게 검토 결과와 증적을 게시한다. 통합으로 반영한 원 PR은 각각
   [리뷰 요청을 정리한 뒤 종료](#통합-pr로-반영한-원-pr-종료)하고, 게시 결과와 종료 상태를 확인한다.
7. 관련 issue와 원 PR의 게시·종료 확인을 모두 마치면 local·remote branch, worktree,
   검토 전용 target을 정리한다. 아래 7.7에 따라 저장소 루트의 `output/` 전체를 제거하고 잔여 여부를 검증한다.

후속 문서만 `devel`에 반영해도 SHA가 바뀌어 이전 측정값 게시가 생략될 수 있다.
실행 링크와 실제 게시 결과 또는 생략 근거를 기록한다. 후속 문서 반영이 필요 없는 경우에는
게시 상태를 추적하면서 4–7단계를 진행할 수 있다.

시각 asset URL을 comment에 쓰면 asset이 devel에 실제 존재한 뒤에만 게시한다. 이미 완료된 원 PR의 기록만
담는 별도 fast-pass PR은 5–6과 오늘할일 갱신을 반복하지 않고, devel sync와 cleanup만 수행한다.

작업지시자가 PR 병합과 `merge 후 후속 처리`를 함께 승인한 경우, 7번은 선택 보고가 아니라 완료 전 실행
게이트다. 해당 PR만을 위해 만든 clean한 local branch와 local worktree의 제거는 별도 승인 없이 이 단계에서
수행한다. 이번 작업에서 원본 저장소에 만든 PR 전용 임시 원격 head branch도 7.7의 안전 조건을
충족하면 별도 승인 질문 없이 자동 정리한다. 기본 작업공간·공유 산출물·사용자 또는 다른 도구 소유 대상과
contributor fork branch의 삭제는 포함하지 않는다.

## 7.5 renderer golden 선행조건

renderer 영향 PR의 golden 재생성은 원 PR merge 전에
[로컬 검증](local_validation.md)의 svg_snapshot 절차로 완료하는 것이 원칙이다. 이 단계에서 누락을 발견하면
merge를 진행하지 않고 원 PR head에 별도 commit으로 반영한 뒤 최신 CI를 확인한다. 이미 merge된 뒤 발견했으면
golden/baseline을 maintainer 운영 기록으로 직접 push하지 않고 전용 후속 PR을 만든다.

## 7.1 후속 문서 처리 결정

원 코드 PR merge SHA를 확인한 즉시 아래 중 하나를 상태 기록에 남긴다.

- **PR head에 이미 포함**: collaborator 경로에서 review·오늘할일·report가 함께 merge됐다. merge 뒤에만
  확정되는 SHA, issue close, supersede close 누락만 확인한다.
- **maintainer 직접 반영**: admin 또는 bypass maintainer가 archive review, 오늘할일, mydocs/pr/assets만
  devel에 한 운영 기록 commit으로 반영한다.
- **후속 기록 PR 필요**: collaborator이거나 직접 반영 범위를 넘는 경우, mydocs와 허용된 신규 기준
  sample/PDF만 포함하는 fast-pass 후보 PR로 반영한다.
- **추가 문서 불필요**: review/report/오늘할일에 merge 뒤 확정값 누락이 없다. 이 판단도 기록한다.

direct 반영은 source, test, workflow, golden/baseline, 기존 sample 수정, 신규 LFS 자료를 포함할 수 없다.
그 범위를 넘으면 후속 PR로 전환한다.

### 7.1.1 CI 변경 PR은 옵션 2로 후속 기록

**옵션 2는 원 코드 PR을 검증·병합한 뒤 review·오늘할일·후속 증적을 별도 기록 PR로 반영하는 경로다.**
원 PR의 전체 diff에 `.github/workflows/**`(예: `ci.yml`), `.github/actions/**`, CI 실행·재사용 판정
정책 또는 검사기의 변경이 포함되면 처음부터 이 경로를 적용한다. 이 경우 문서-only trailing commit도
전체 CI를 다시 실행할 수 있으므로, 원 PR에 후속 기록을 push해 재사용 가능 여부를 시험하지 않는다.

1. 원 PR의 최신 code head에서 필요한 Full CI·required check와 실제 검토를 완료한다. 원 PR 본문의
   검증·시각 증적과 merge 승인 조건은 유지하며, 옵션 2로 실패·미검증을 우회하지 않는다.
2. 승인된 원 PR을 해당 head로 merge하고 merge SHA를 확인한다. 후속 기록만을 위해 원 PR의 CI
   설정을 다시 수정하거나 검증을 재실행하지 않는다.
3. 최신 `upstream/devel` 위 별도 branch에서 원 PR의 review·오늘할일·후속 증적만 반영한다.
   원 코드·test·workflow 변경을 다시 포함하지 않는다. 원 PR 번호, 검증한 code SHA·CI 결과와
   확정된 merge SHA를 기록한다.
4. [필수 실행 순서](#7-필수-실행-순서) 3단계와 기존 원격 승인 조건을 충족한 뒤 후속 기록을
   push하고 PR을 생성한다. [PR 전체 review-only 경로](review_only_fast_pass.md#b-pr-전체가-review-only)의
   실제 preflight·required check와 mergeability를 확인한 뒤 승인된 절차로 병합한다. 문서-only라는
   이유로 fast-pass나 CI 성공을 미리 단정하지 않는다.
5. 이 절의 나머지 devel 동기화·issue/comment·정리를 완료한다. 이미 끝난 원 PR의 원격 조치를
   후속 기록 PR에서 중복 실행하지 않는다.

trusted controller의 재사용 기능이 있더라도 위 조건의 후속 기록은 옵션 2로 처리한다. 그 기능의
활성화를 기다리거나 full 재실행을 피하려고 CI 정책을 바꾸는 것으로 대신하지 않는다. PR에 CI를
설명하는 문서만 바뀌고 실행 정의·판정 정책은 바뀌지 않았다면 이 조건에 해당하지 않는다.

## 7.6 review 문서 archive 이동

maintainer 일반 경로의 active review 문서는 후속 기록을 반영하기 전에 archive로 이동한다.

~~~bash
mv mydocs/pr/pr_N_review.md mydocs/pr/archives/
mv mydocs/pr/pr_N_review_impl.md mydocs/pr/archives/
~~~

실제로 존재하는 파일만 이동한다. collaborator self-merge와 collaborator 매개 외부 PR은 처음부터 archive
경로를 쓰므로 이동하지 않는다. 후속 기록 PR에서도 archive 이동만을 위한 또 다른 PR을 만들지 않는다.

## 7.8 오늘할일 갱신

maintainer 일반 경로는 원 코드 PR merge 뒤 운영 기록을 준비할 때 오늘할일에 다음을 적는다.

- PR 번호·제목·작성자
- merge SHA
- 관련 issue close 여부
- 남은 후속 작업

maintainer 직접 반영이면 archive review·asset과 같은 commit에 포함한다. collaborator self-merge와
collaborator 매개 외부 PR의 오늘할일은 merge 전에 원 PR head에 이미 포함되어야 하므로 이 단계에서 새로
만들거나 갱신하지 않는다. 이미 완료된 원 PR의 별도 fast-pass 기록 PR도 오늘할일을 반복 갱신하지 않는다.

### 운영 기록 반영 완료

옵션 M을 쓰는 메인테이너는 작업지시자의 push 승인과 [필수 실행 순서](#7-필수-실행-순서)
3단계의 게시 확인을 모두 마친 뒤 운영 기록만 반영한다. 아래 `checked_sha`에는 게시 결과를
확인할 때 기록한 `devel` SHA를 사용한다. 원격이 전진했으면 새 SHA의 게시 상태와 문서 변경을 다시 확인한다.

~~~bash
git fetch upstream devel
git switch devel
git merge --ff-only upstream/devel
git diff --check
git status --short
git add mydocs/pr/archives/pr_N_review.md \
  mydocs/pr/assets/pr_N_visual_review.png \
  mydocs/orders/YYYYMMDD.md
git diff --cached --name-status
git commit -m "docs: PR #N 검토 기록 보존"
~~~

운영 기록 커밋을 확인한 뒤 아래 조건이 모두 맞을 때만 push한다. 2단계에서 미리 커밋했다면
같은 변경을 다시 커밋하지 않고 이 확인부터 진행한다.

~~~bash
test -n "$checked_sha" &&
  test "$(git rev-parse HEAD^)" = "$checked_sha" &&
  test "$(git ls-remote upstream refs/heads/devel | cut -f1)" = "$checked_sha" &&
  git push upstream devel
~~~

존재하고 실제 변경된 경로만 git add에 넣는다. source, test, workflow, golden/baseline, 기존 sample,
신규 LFS 자료가 staged되면 commit하지 않고 후속 PR 경로로 전환한다.

후속 기록 PR을 쓰면 code·기존 sample·workflow를 섞지 않고 git diff --check, preflight, fast-pass 사유,
merge 가능 상태를 확인해 merge한다. 후속 기록 PR 자체가 완료 산출물이므로 다시 후속 기록 PR을 만들지 않는다.

## 7.2 devel sync

~~~bash
git fetch upstream devel
git switch devel
git merge --ff-only upstream/devel
~~~

devel이 diverge했으면 임의 rebase하지 않는다. current branch, uncommitted change, local-only commit을 확인해
보고하고 작업지시자 판단을 기다린다.

## 7.3 issue close와 후속 comment

default branch가 main이라 closes #N auto-close가 실패할 수 있다. 운영 기록 반영과 최종 devel sync 뒤에
issue 상태를 확인한다. closing keyword가 있으면 처리 지연을 고려해 2–3회 재조회한다.

~~~bash
for i in 1 2 3; do
  gh issue view N --repo edwardkim/rhwp --json state,closedAt,comments
  sleep 10
done
~~~

OPEN이면 작업지시자 승인 뒤 수동 close와 후속 comment를 남긴다.

여러 단락의 후속 기록은 [공통 본문 전송 규칙](../pr_review_workflow.md#34-github-markdown-본문-전송)에 따라
close와 comment를 분리하고 실제 줄바꿈을 담은 `--body-file`을 쓴다.

~~~bash
gh issue close N --repo edwardkim/rhwp
gh issue comment N --repo edwardkim/rhwp --body-file <issue-comment.md>
~~~

CLOSED여도 같은 merge commit·같은 검증 증적의 maintainer comment가 아직 없으면 다음을 담은 comment를 남긴다.
issue comment도 한국어 존댓말로 작성하고, 원 기여·메인터너 보정·남은 차이를 사실에 맞게 구분한다.

- merge PR과 merge commit
- GitHub Actions와 local 검증 요약
- 기준 자료·시각 asset link
- 남은 후속 작업 유무
- auto-close 상태 확인 사실

GitHub bot auto-close comment만으로 후속 기록이 완료된 것은 아니다. 같은 commit·같은 증적의 maintainer
comment가 있으면 중복 게시하지 않고 permalink를 상태 보고에 남긴다.

### 7.3.1 sub-issue 연동 부모 issue의 close

추적 성격의 부모 issue(discussion 발견 여러 건을 부모로 묶고 실작업을 sub-issue로 분리한 경우 등)는
마지막 sub-issue close 시점에 함께 close하는 것을 기본으로 한다. 단 다음을 모두 지킨다.

- 부모 귀속 산출물(가드 테스트 PR 등)이 모두 merge된 뒤에만 close한다. sub-issue close를 단일
  트리거로 삼지 않는다.
- sub-issue 연동은 close 시점 규칙일 뿐 절차 단축이 아니다. devel 반영 검증(`git branch --contains`)과
  작업지시자 승인 게이트는 동일하게 거친다. GitHub는 sub-issue 완료 시 부모를 자동 close하지 않으므로
  항상 수동 close다.
- close comment에 판정 경위를 명시한다. "버그 수정으로 닫힘"이 아닌 경우(오등록 판정, 이미 닫힌 축
  귀속, 가드 보강)는 그 성격과 귀속 커밋을 남겨 사후 검색이 성격을 오독하지 않게 한다.

첫 적용 사례: #3552(부모 — 재현 불가 판정, 가드 테스트 PR 귀속) / #3576(sub-issue — 실작업).
close 체크리스트: ① sub-issue close ② 가드 테스트 PR merge ③ 판정 경위 close comment
④ 작업지시자 승인.

## 7.4 contributor PR comment

원 PR에는 한국어 존댓말로 감사, merge 사실, 실제 검증 결과, 필요하면 후속 issue를 남긴다. 보정이 있었다면
원 기여의 성과를 먼저 인정하고 **왜 메인터너 보정이 필요했는지**를 PDF 비교·회귀 근거와 함께 설명한다.
반말·기여자 책임 전가 표현은 쓰지 않는다. issue·PR·comment는 평문 번호
대신 Markdown direct link로 쓴다.

시각 검증을 merge 판단 근거로 썼다면 [Visual Sweep의 GitHub merge comment 정본](../verification/visual_sweep_guide.md#github-merge-comment)을
direct link로 남기고, merge commit에 포함된 실제 asset을 보이게 포함한다. raw URL은 이미지 표시용 증적이며,
문서 비교 방법의 정본은 Visual Sweep 가이드다.

첫 comment부터 해당 원 PR이 주장한 각 문서·페이지와 일치하는 review·overlay를 넣는다. 원 PR
본문·첨부와 이미지의 입력·페이지·출력 경로를 대조하고, 다른 PR의 대표 이미지로 대체하지 않는다.
게시 전에 merge SHA로 고정한 raw 응답의 이미지 형식·해시를 원본과 비교하고, 게시 후 API 본문과
화면 표시를 확인한다. 대응 증적이 준비되지 않았으면 먼저 보완하고 comment는 보류한다.

게시 전에 해당 개별 review 문서의 `Merge 후 contributor PR comment 계획`을 읽고, 실제 merge SHA, devel에
존재하는 asset, 확인한 페이지·후보 수·수치·사람의 결론이 계획과 일치하는지 대조한다. 계획이 없거나 불완전하면
임시 output이나 기억에 의존해 comment를 작성하지 않는다. review 기록을 먼저 보완하고, 필요한 asset을 devel에
반영한 뒤 작업지시자 승인 범위에서 게시한다.

~~~markdown
검토 및 머지 완료했습니다. 감사합니다.

- CI: Build & Test, CodeQL, Render Diff의 최신 head 결과를 확인했습니다.
- 로컬 검증: 아래에 적은 focused/release-test/Native Skia 검증을 실제로 실행했습니다.
- 문서 비교: [PDF/SVG visual sweep 가이드](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)를 따랐습니다.
- visual sweep: pN에서 flagged=0/N, pixel match NN.NNNNN%를 확인했습니다.

코멘트: 내용 픽셀 중심 자동 일치율 보조값 = 약 NN.NN%.
값이 높을수록 기준 PDF와 rhwp PNG가 더 비슷합니다.
값이 낮으면 잉크 위치나 형태 차이가 커서 직접 검토가 필요합니다.
이 값은 사람의 판정 정확도가 아니라 내용 픽셀 중심 자동 일치율 보조값입니다.

![PR N pN visual review](https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/<review>.png)
~~~

이미지 link만 쓰거나 output 임시 경로만 남기지 않는다. review 문서에 기록된 실제 수치·페이지·결론만
사용한다. 다음 visual PR의 재현 자료 요청은 원본 HWP/HWPX와 기대 출력 의도를 중심으로 적는다.

원 코드 PR의 최종 diff가 review-only fast-pass여도 merge commit, 허용된 파일 범위, preflight 성공과
heavy worker skip, final aggregate, issue 상태를 PR comment에 남긴다. 반면 완료된 원 PR의 기록만 담는
별도 fast-pass PR은 추가 contributor comment·issue close·오늘할일을 반복하지 않는다.

### 통합 PR로 반영한 원 PR 종료

통합 PR의 병합과 원 기여의 반영 범위를 확인한 뒤, 종료할 각 원 PR에서 다음 순서로 처리한다.

1. 원 PR을 실제로 검토한 지정 리뷰어가 위 7.4의 종료 요약을 GitHub의 `Comment` 리뷰로 제출한다
   (`gh pr review "$pr_number" --repo edwardkim/rhwp --comment --body-file "$review_file"`).
   검토한 원 head SHA와 판정, 통합에 반영된 범위, 메인터너 보정이 있었다면 이유와 보정 SHA를 적고
   병합된 통합 PR을 연결한다. 이 리뷰가 기여자에게 보내는 종료 댓글을 겸한다.
2. 종료 담당자는 아래 명령으로 대기 중인 개인·팀 요청을 조회한다. 추가 검토가 필요한 요청은
   해당 검토를 마친다. 통합으로 역할이 끝난 미응답 개인·팀의 요청만 철회한다. 기존 리뷰 기록은 보존한다.
3. 같은 명령을 다시 실행해 두 목록이 모두 비었음을 확인한 뒤 원 PR을 닫는다. 조회 실패는 빈 목록으로 세지 않는다.

~~~bash
gh api "repos/edwardkim/rhwp/pulls/$pr_number/requested_reviewers" \
  --jq '{users: [.users[].login], teams: [.teams[].slug]}'
~~~

지정 리뷰어 본인이 정식 리뷰를 제출하면 해당 요청이 해소된다. 일반 대화 댓글과 다른 계정의 리뷰는
그 요청을 해소하지 않는다. `Approve`는 실제 병합할 head에 대한 승인에 사용한다.
[GitHub 리뷰 요청](https://docs.github.com/en/rest/pulls/review-requests) · [리뷰 유형](https://docs.github.com/en/pull-requests/get-started/reviewing-pull-requests-quickstart)

## 7.7 branch, worktree, 검토 전용 target 정리

성공 merge뿐 아니라 reject/close, supersede, review 중단, 후속 기록 fast-pass 완료도 최종 종료 gate다.
정리 또는 유지 사유를 확인하기 전에는 후속 처리 완료라고 보고하지 않는다.

검토와 필수 후속 처리가 끝나면 **저장소 루트의 `output/` 디렉터리 전체를 통째로 제거한다.**
`output/pr-review/<review-id>/` 또는 `output/pr-review/`만 지우는 것으로 끝내지 않는다.
이전에 완료·종료한 다른 검토의 로그·중간 출력·중복 산출물과 `output/`의 다른 하위 디렉터리도
포함한다. 검토별 하위 경로는 실행 결과의 저장·귀속 단위이며 정리 범위를 제한하지 않는다.

`output/`은 임시 작업공간이다. **검토와 필수 후속 처리가 끝나면 별도 정리 지시나 재승인 없이
`output/` 전체를 자동 삭제한다. 삭제 전에 임시 내용을 다른 디렉터리에 복사·압축·이관하지 않는다.**
“보존하지 말고 제거”라는 추가 지시를 기다리거나 보존 여부를 다시 묻지 않는다.
필요한 정식 검증 증거는 작업 중 정식 경로와 검토 문서에 반영한다. 이미 정식 경로에 있는
원본·기준 자료·커밋된 증거는 output 삭제 범위에 포함하지 않는다. 명시적인 보존 지시 또는
실제로 진행 중인 다른 작업의 사용이 확인된 경우만 예외로 기록하며, 사용 종료 후 정리를 완료한다.

**유휴 셸이 `output/`이나 `target/pr-review/debug`를 현재 작업 디렉터리(cwd)로 가리키는
것만으로 삭제를 보류하지 않는다.**
실행 중인 빌드·테스트·변환 작업, 자식 프로세스와 실제 파일 접근을 확인해 사용 여부를 판정한다.
파일 작업 없이 대기 중인 셸의 cwd 참조만 있으면 셸을 강제 종료하거나 명령을 주입하지 않고
삭제를 진행한다. 실제로 진행 중인 다른 작업이 파일을 사용하거나 새로 생성하는 경우에는
구체적인 프로세스·경로·사용 근거를 기록하고 충돌을 조율한다.

1. `output/` 전체의 용량·용도·소유 작업과 관련 이슈·PR의 상태를 확인한다. 실행 중인 프로세스의
   경로·열린 파일 참조도 확인하며, 진행 중인 다른 작업의 자료를 임의로 이동·삭제하지 않는다.
2. 원본 HWP/HWPX·독립 Print PDF·글꼴·후속 재현 자료와 최종 TSV·대표 review/overlay PNG,
   입력/기준 SHA·렌더 명령 중 정식 보존이 필요한 자료의 반영 여부를 확인한다. 누락된 필수 자료만
   작업의 자료 반영 단계에서 보완하고 해시·접근 가능 여부·검토 문서의 참조를 확인한다.
   종료 정리 단계에서는 임시 로그·중간 출력·중복 산출물의 보존용 복사·압축·이관을 만들지 않는다.
3. 필요한 증거 보존과 모든 사용 종료를 확인한 뒤 **정확한 저장소 루트의 `output/` 경로를 지정해
   디렉터리 자체를 재귀 삭제한다.** 하위 산출물 일부만 지우거나 압축본을 그 안에 남기는 것으로
   대체하지 않는다. `output/` 밖의 원본·PDF·글꼴·사용자 자료는 보존한다.
   `target/pr-review/debug`의 종료 후 정리는 아래 7.7.1을 따른다.
4. 다른 작업이 사용 중이거나 소유·필요 여부가 불명확해 전체 삭제를 완료할 수 없으면 해당 경로와
   사유를 기록하고 **output 정리는 미완료**로 보고한다. 전체를 점검했다는 이유만으로 완료 처리하지 않는다.
5. 삭제 경로·삭제 전후 용량과 여유 공간·완료 여부를 `output/` 밖의 정리 로그에 남기고
   그 로그 위치를 사용자에게 보여준다. 로그에는 삭제 대상 파일 내용을 복사하지 않는다.
   마지막에는 `output/` 디렉터리 자체가 존재하지 않는지 확인한 뒤에만 정리 완료로 보고한다.

이번 PR 또는 검토만을 위해 만든 별도 local worktree는 merge와 필수 후속 처리가 끝난 뒤 **제거가 기본**이다.
여기에는 commit·push를 만들지 않고 PR diff 열람, CI 로그 조사, 재현, 검증, cherry-pick 누적 또는 merge
simulation만 수행한 local 검토 worktree도 포함한다. 다음 작업의 편의를 위한 보존은 유지 사유가 아니다. 제거
전에는 clean 상태와 사용자·다른 도구의 소유 여부를 확인하며, 활성 작업 또는 작업지시자의 명시 보존 지시 때문에
제거하지 못하면 정확한 경로와 사유를 최종 상태에 기록한다. 기본 작업공간, 사용자·다른 도구가 만든
worktree는 이 규칙의 삭제 대상이 아니다. 공유 target의 정리 범위는 아래 7.7.1을 따른다.

대상 worktree는 자기 자신을 제거할 수 없으므로, 정리 명령은 반드시 보존할 기본 작업공간 또는 다른 clean
worktree에서 실행한다. merge가 성공한 것만 확인하고 대상 worktree에 그대로 남아 "후속 처리 완료"로
보고해서는 안 된다.

먼저 정확한 대상 이름과 worktree를 확인한다.

~~~bash
gh pr view N --repo edwardkim/rhwp --json headRefName,headRepositoryOwner,headRepository
git branch --show-current
git worktree list --porcelain
~~~

PR fetch branch, merge simulation branch, review branch, docs-only/follow-up branch, 그리고 코드 변경 없이
검토만 수행한 local worktree가 대상이다. collaborator가 원본 저장소에 만든 head branch도 정리 후보가 될 수
있다. 사용자·다른 도구가 만든 branch·worktree·remote branch는 이름이 비슷해도 삭제 대상으로 가정하지 않는다.

worktree를 먼저 제거하고 그 뒤 local branch를 삭제한다. squash merge로 graph상 not fully merged여도
PR MERGED, merge commit의 upstream/devel 포함, worktree clean, 문서·asset의 devel 존재를 모두 확인한
경우에만 정확한 local branch를 강제 삭제한다.

~~~bash
git fetch upstream devel
git switch devel
git merge --ff-only upstream/devel
git worktree list
git worktree remove /path/to/pr-worktree
git branch -D <local-review-branch>
git branch -D <local-docs-branch>
git fetch upstream --prune
~~~

해당 작업에서 만들지 않았거나 존재하지 않는 placeholder 명령은 실행하지 않는다. PR 병합과 후속 처리
승인은 이번 작업에서 만든 PR 전용 임시 upstream head branch의 삭제까지 포함한다. 아래 조건을 모두
충족하면 별도 승인 질문 없이 자동 삭제한다.

- PR이 실제 MERGED이고 관련 issue와 원 PR에 증적·댓글을 게시한 뒤 종료 확인을 모두 마쳐야 한다.
  후속 문서 반영이 필요 없는 경우에만 실행 시간 자료 갱신 중에도 아래 안전 조건을 충족하면 브랜치를 정리한다.
- PR head repository가 `edwardkim/rhwp`이며 이번 작업에서 만든 exact `headRefName`이어야 한다.
- merge SHA가 최신 `upstream/devel`에 포함되고 기본 작업공간이 clean이며 관련 활성 작업이 없어야 한다.
- `main`, `devel`, 저장소 기본 branch, 보호 branch, 다른 OPEN PR 또는 다른 작업이 사용하는 branch는 제외한다.
- 삭제 직전 remote SHA가 병합한 PR의 최종 `headRefOid`와 같은지 확인한다. 다른 SHA로 전진했으면 삭제하지
  않고 새 작업 가능성을 보고한다. 이미 삭제되었으면 재삭제하지 않고 부재를 기록한다.
- contributor fork, 사용자·다른 도구 소유 branch 및 명시적으로 보존하라는 branch는 자동 정리하지 않는다.

조회와 삭제 사이에 새 push가 생겨도 지워지지 않도록 exact ref와 예상 SHA를 지정한 lease로 삭제한다.
안전 조건을 충족하지 못하면 유지 사유를 보고하며, 단순히 별도 정리 승인을 기다리기 위해 남기지 않는다.

~~~bash
git push --force-with-lease=refs/heads/<headRefName>:<headRefOid> upstream :refs/heads/<headRefName>
~~~

삭제 뒤에는 다음을 모두 확인한다.

~~~bash
git worktree list --porcelain
git branch --list '<local-review-pattern>' '<docs-pattern>' '<headRefName>'
git branch -r | rg '<local-review-pattern>|<docs-pattern>|<headRefName>' || true
git branch -vv | rg ': gone\]' || true
# head repository가 edwardkim/rhwp인 경우에만 확인
git ls-remote --heads upstream <headRefName>
git status --short --branch
~~~

최종 보고에는 이번 작업에서 사용한 각 local worktree를 `제거 완료` 또는 `유지`로 구분해 경로와 사유를
기록한다. 이 확인 없이 PR 병합만으로 후속 처리가 완료된 것으로 보고하지 않는다.

contributor fork의 head는 위 `upstream` 조회 대상이 아니다. PR metadata의 `headRepository`와
`headRefName`을 기록하고, fork branch 삭제를 시도하지 않은 사실을 최종 상태에 남긴다.

### 7.7.1 검토 전용 target

PR review Cargo 검증은 macOS·Linux·Windows 모두 각 host의 기본 rhwp 작업공간 아래 `target/pr-review`
한 곳을 절대 경로로 공유한다. 검증 중에는 이 경로를 이동하거나 초기화하지 않는다. 빌드 뒤
이동하면 통합 테스트에 박힌 절대 실행 경로가 깨질 수 있다.

**검증과 필수 후속 처리가 끝나면 기본 작업공간의 `target/pr-review/debug` 디렉터리 전체를
정리한다.** Ubuntu 기본 경로는 `/home/tsjang/rhwp/target/pr-review/debug`이며 worktree 안의
동명 경로로 바꿔 잡지 않는다. 다음 조건을 모두 확인한 뒤 추가 승인 질문 없이 삭제한다.

1. 공유 target을 사용하는 Cargo·rustc·wasm-pack·wasm-opt와 해당 debug 실행 파일·통합 테스트가
   모두 종료됐고, 확인된 다른 실행·예약 작업도 그 경로를 사용하지 않는다.
2. 필요한 검증 결과는 이미 정식 경로에 반영했다. 종료된 debug 빌드 산출물은 별도 백업·압축하지 않는다.
3. 정확한 `target/pr-review/debug`만 재귀 삭제하고 디렉터리 부재·확보 공간을 정리 로그에 기록한다.
   사용 중이라면 프로세스·경로를 기록하고 종료 후 이 단계를 완료한다.

공유 target의 루트와 `release`, `release-test`, `wasm32-unknown-unknown` 등 다른 profile은
재사용한다. 저장소의 별도 `target/debug`와 `target/release` 등도 이 debug 정리 범위에 포함하지 않는다.

~~~bash
find target -mindepth 1 -maxdepth 1 -type d -exec du -sh {} \;
pgrep -alf '(^|/)(cargo|rustc|wasm-pack|wasm-opt)( |$)' || true
~~~

실행 중인 Cargo/Rust나 debug 실행 파일이 있으면 정리를 보류하고 사용 종료 후 위 debug 정리를
완료한다. 종료된 과거 `target/review-*` 같은 별도 legacy review directory도 소유·미사용을 확인한
뒤 정리할 수 있다. 최종 상태에는 debug 삭제 여부, 남은 target profile과 유지 사유를 구분해 기록한다.

이 legacy 정리는 새 PR별 target을 만들라는 지시가 아니다. `target/<issue>`, `target/pr-<번호>`,
`target/pr-review/<issue>`나 worktree별 target을 새로 만들고 merge 뒤 지우는 방식은 사용하지 않는다.
