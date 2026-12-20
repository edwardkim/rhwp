---
kind: guide
status: active
canonical: mydocs/manual/pr_review_workflow.md
last_verified: 2026-11-15
---

# Review-only fast-pass

이 가이드는 contributor code PR 뒤에 review 기록을 추가하거나, 별도 문서·기준 자료 PR 전체가
review-only인 경우에 적용하는 공용 modifier다. maintainer·collaborator 기본 경로와 함께 읽는다.

검토 기록에는 변경 파일과 상태, 원 코드 검증 SHA, **현재 기록 head**의 CI preflight·Build & Test·
적용된 required check의 결과와 링크를 함께 둔다. 각 workflow의 reuse·skip 근거는 해당 run에서
확인한다. Skill router의 trailing 재사용 조건은 [GitHub 운영 매뉴얼](../github_operations.md)을 따른다.

[CI workflow](../../../.github/workflows/ci.yml)의 preflight는 다음 허용 범위를 사용한다.

- mydocs 아래 파일 — 파일 상태와 확장자를 제한하지 않는다. 따라서 `mydocs/pr/assets` 등에
  올리는 PDF, HWP/HWPX, PNG 등 검토 증적도 문서-only PR과 같은 허용 범위다. 단,
  `mydocs/tech/text-ir-v2.md`와 `mydocs/tech/canvaskit-parity-implementation.md`는 렌더 검증이
  직접 소비하는 계약이므로 review-only에서 제외한다.
- 루트 `AGENTS.md`·`CLAUDE.md`·`README.md`·`README_EN.md`의 added 또는 modified 변경.
  rename·삭제와 하위 디렉터리의 동명 파일은 이 허용 항목에 포함하지 않는다.
  코드와 함께 바뀌면 문서 전체 fast-pass가 아니다.
  현재 base 병합의 충돌 해결 허용은 `AGENTS.md`·`CLAUDE.md` 두 루트 문서로 유지한다.
- added 상태의 samples 아래 pdf, png
- added 상태의 samples 아래 hwp, hwpx, hml은 review-only가 아니다. 새 문서 샘플은 Build & Test가
  실행되며, CI preflight가 PR에서 새로 추가된 문서 경로만 `RHWP_SECURITY_SWEEP_SAMPLES_JSON`으로
  전달한다. `security_corpus_regression`과 `injection_scan_contract`의 정상 샘플 오탐 검사는 이 env가
  가리키는 신규 샘플만 대상으로 하며, 대표 샘플이나 기존 samples 전체를 fallback으로 돌리지 않는다.
- added 또는 modified 상태의 `pdf/**` PDF

기존 samples 파일의 수정·삭제·rename, 신규 문서 샘플(hwp/hwpx/hml), `pdf/**` 파일의
삭제·rename, source, test, workflow, Cargo.lock, golden, baseline은 허용 범위가 아니다. 기준 PDF를
재산출해 같은 경로에 갱신하는 경우만 세 PDF 디렉터리에서 modified 상태를 허용한다.

Proptest roundtrip과 Adapter inter-diff도 같은 허용 경로 정책을 사용한다. 이 두 required check가 code
candidate의 결과를 재사용할 때는 PR 번호 배열 유무가 아니라 candidate SHA, 현재 PR head branch, source
repository id와 PR 생성 이후 실행 여부를 함께 확인한다. 따라서 fork PR의 `listWorkflowRuns` 응답에
`pull_requests` 배열이 비어 있어도, 다른 PR·다른 fork·PR 생성 전 실행 결과는 재사용하지 않는다.

두 workflow에서 `scripts/rust-test-suite-manifest.mjs` 변경은 문서가 아닌 테스트 목록 입력으로
취급한다. 목록을 변경한 코드 후보는 본 검증을 실행한다. 그 뒤 review-only tail만 추가되면
같은 후보 run의 최신 attempt에서 실제 `prop roundtrip` 또는 `adapter inter-diff` worker가
completed/success인지 확인해 재사용한다. job의 run ID·attempt·head SHA도 일치해야 한다.
문서 후보의 worker가 skipped이면 앞선 실제 성공 후보를 계속 찾으며, skip 자체를 성공 증거로
삼지 않는다. 실패·누락·중복·API 오류는 full fallback이다. 후보 이후 목록이 다시 바뀌면 새
코드 후보의 검증이 필요하다. workflow·runner·harness 실행 정의 변경과 실행 경로를 문서로
rename하는 변경의 PR 전체 차단은 유지한다. CI 정책을 수정하는 PR의 후속 기록은 계속
[옵션 2](post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)로 처리한다.

## A. code PR 뒤의 trailing review-only commit

collaborator self PR은 [역할별 기록 순서](collaborator_self_merge.md#821-pr-채번과-오늘할일-생성갱신-시점)에
따라 **현재 code head의 GitHub Actions CI 성공을 먼저 확인한 뒤** review·오늘할일 trailing
commit을 만든다. PR 번호 확보나 로컬 검증 완료만으로 기록을 먼저 push하지 않는다.
이후 새 trailing head의 required check를 별도로 확인한다.

contributor code PR의 뒤에 review 문서·오늘할일·허용된 신규 기준 자료를 추가하면 workflow는 현재 head에서
거꾸로 확인해, **같은 PR source branch에서 실행된 녹색 code candidate SHA와 이후 변경이 모두 review-only인
가장 최근 head**의 결과를 재사용한다. base가 전진했더라도 source·test가 바뀌지 않았다면 문서 기록만을 위해
Update branch, merge, rebase를 수행하지 않는다. 따라서 직전 green PR head 자체가 review-only commit이어도,
그 commit의 full CI가 성공했고 그 뒤에 허용된 기록만 추가됐다면 candidate가 될 수 있다.

증적이 300개를 넘는 커밋의 변경 파일은 [GitHub 커밋 API](https://docs.github.com/en/rest/commits/commits#get-a-commit)로
모든 페이지를 확인한다. 목록 누락·중복·조회 실패 또는 API 한도인 3,000개에 도달하면 전체 검사를
실행한다. WASM API 변경은 초기 코드 head에서 전체 검사를 요구하며, 이후 허용된 문서만 바뀌었을 때
같은 PR의 녹색 후보를 아래 조건대로 재사용할 수 있다.

다음 조건을 모두 만족해야 한다.

1. candidate 이후 current head까지의 review-only commit은 single-parent다. 단, current base 병합 bridge는
   한 번만 예외로 허용한다.
2. current base 병합 bridge는 정확히 2-parent이고 parent 하나만 현재 PR base SHA와 같아야 한다. preflight가
   `git merge-tree`로 계산한 자동 3-way merge tree가 실제 merge commit tree와 같으면 그대로 재사용한다.
   자동 병합이 충돌한 경우에는 `git show --remerge-diff`가 보고하는 **수동 충돌 해소 경로 전체가 허용된
   `mydocs/` 아래일 때만** 재사용한다. 위 두 렌더 계약 문서, source, test, workflow, sample, PDF 등이
   하나라도 포함되거나 경로를 확인할 수 없으면 full CI로 fallback한다. 이 확인은 current base에 있는
   검사기를 사용하며 PR source를 실행하지 않는다.
3. candidate SHA는 현재 PR commit history의 code 후보여야 하며, CI·CodeQL·Render Diff 결과는 같은 PR의
   head branch, source repository, event, candidate SHA와 정확히 일치해야 한다. 현재 base 전진은 단독으로
   재사용 거부 사유가 아니다.
4. 후보는 최신순으로 조회한다. workflow가 없거나 진행 중인 후보는 더 이전 후보를 계속 확인하되,
   가장 최근 완료 후보가 failed이면 full CI로 fallback한다.
5. 채택한 candidate SHA의 Build & Test check 또는 같은 SHA의 CI workflow 집계 job이 completed이고
   conclusion이 success, skipped, neutral 중 하나여야 한다.
6. push 뒤 최신 head의 preflight와 branch protection이 요구하는 Build & Test aggregate를 확인한다.
   heavy worker가 skipped인 것은 정상이나 aggregate가 pending 또는 failing이면 merge하지 않는다.

trailing range에 reviewer가 만든 일반 merge commit이 있으면 fast-pass는 이를 재사용하지 않는다. current base
병합만 위 조건을 만족하는 한 번의 bridge로 예외 허용한다. 따라서 마지막 commit이 오늘할일 충돌을 `mydocs/`
안에서만 해소한 current-base merge여도 같은 PR source의 녹색 candidate를 재사용할 수 있다. 이 호환 경로는 문서
기록을 위해 source에 `devel`을 병합하라는 절차가 아니다. 일반 절차는 여전히 Update branch, merge, rebase 없이
review-only commit만 code candidate 위에 잇는다. contributor가 review 도중 source를 갱신한 경우에는 새 source를
기존 reviewer 기록에 merge하지 말고 [2.6.1 외부 PR review 기록의 source head 정렬](multi_pr_update_branch.md#261-외부-pr-review-기록의-source-head-정렬)을
적용해 reviewer 기록만 새 source 위로 replay한다.

local Cargo 성공만으로 candidate의 GitHub Actions를 대체하지 않는다. candidate workflow의 PR identity 불일치,
가장 최근 완료 candidate check의 failed, 허용되지 않은 merge 형태, 허용 경로 밖 변경은 full CI fallback이다.
후보가 전부 missing 또는 진행 중이면 green 검증을 찾지 못한 것이므로 역시 full CI를 실행한다.

collaborator가 contributor code를 local에서 검증한 뒤 review·오늘할일만 같은 source head에 추가하는 경우도
이 A 경로다. local 검증 결과와 candidate SHA, 재사용한 Build & Test URL을 review 문서에 기록한다.

### A.0 검토 중 base 전진과 오늘할일 갱신

다른 PR이 `devel`에 병합될 때마다 검토 중인 source branch에 `upstream/devel`을
반복 merge하거나 rebase하지 않는다. 이미 CI를 통과한 code head는 유지한다.
불필요한 동기화는 새 head와 병합 계보를 만들어 full CI 재실행 또는 재사용 실패를
유발할 수 있다. current-base bridge 지원은 예외 처리이지 반복 동기화의 권장이 아니다.

PR review와 오늘할일만 추가하는 경우에는 다음 순서를 따른다.

1. 최신 `upstream/devel`을 fetch하거나 API로 조회한다. remote-tracking ref를 갱신하는
   fetch와 source branch에 변경을 적용하는 merge/rebase를 구분한다.
2. [공통 절차 3.2.1](../pr_review_workflow.md#321-최신-devel-오늘할일을-보존하는-trailing-기록)에 따라
   source와 최신 `upstream/devel`의 오늘할일 변경 구간을 비교한다. 최신 파일 전체나 다른 PR의 항목을
   source에 복사하지 않는다. source 고유 기록을 유지하고 양쪽에서 변경되지 않은 section 경계에
   이번 PR의 실제 검증 결과만 추가한다. 기존 base 기록의 보존은 최종 merge tree에서 확인한다.
3. 검증된 code head 위에 PR review·오늘할일 등 허용된 기록만 single-parent trailing
   commit으로 추가한다. 최신 devel의 source/test/workflow 변경은 함께 가져오지 않는다.
4. diff가 의도한 문서·기록 범위뿐인지 확인하고 **push 전에** 고정한 base/head의 `git merge-tree
   --write-tree` 종료 코드 0, merge tree의 공백·변경 문서 링크·오늘할일 기록 보존 검사를 통과시킨다.
   동일 EOF append나 add/add 충돌이면 이번 항목의 위치를 문서 범위에서 보정하고 다시 검사한다.
   실패·미검증 상태에서는 push하지 않는다.
5. push 직전 원격 base/head의 변경 여부를 재조회한다. 변경됐으면 공통 절차 3.2.1에 따라 재검증한다.
   push 뒤 새 head의 mergeability, required check와 실제 fast-pass 판정을 확인한다.
   문서-only라는 이유만으로 충돌 없음·CI 통과·재사용을 가정하지 않는다.

실제 병합 충돌, branch protection의 필수 최신화 조건 또는 명시적인 코드 통합 지시가 있을
때만 동기화 필요성을 별도로 판단한다. 문서 충돌이면 문서 범위에서 해결하고, 코드 동기화가
필요하면 변경 범위와 검증 영향을 먼저 보고한 뒤 필요한 검증을 적용한다. 오래된 기록에 적힌
`devel 동기화`를 매번 source branch merge를 수행하라는 상시 지시로 해석하지 않는다.

### A.1 CI 실행 정책을 바꾼 PR의 trusted 재사용

**후속 기록의 작업 절차는 [옵션 2](post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 적용한다.**
CI workflow·action·실행/재사용 판정 정책 변경 PR에는 review·오늘할일 trailing commit을 추가하지
않고, 원 PR의 Full CI·검토·승인·병합 뒤 별도 기록 PR로 처리한다. 아래는 기존 trusted controller의
기술적 수용 계약이며, 같은 PR에 시험 push하거나 Full CI를 생략하라는 운영 지시가 아니다.

이 경로는 devel 대상 same-repository PR 전용이다. main 대상 PR은 Controller를 기다리거나
해당 status로 검증을 생략하지 않는다. 발행 v6과 CI·CodeQL·Render Diff 소비 계약은 실제 발행
출력을 소비하는 연결 테스트로 검증하며, 구버전·중복/누락 필드를 허용하여 우회하지 않는다.
Controller의 운영 배선 반영 여부와 비대상 이벤트 경계는
[GitHub 운영 매뉴얼](../github_operations.md#75-workflow-pr의-후행-review-기록)을 따른다.

PR 전체 변경에 `.github/workflows/**`, `.github/actions/**`, CI impact classifier·policy 또는
review-only merge 검사기가 포함되면 PR head의 preflight만으로 A 경로를 허용하지 않는다. 해당 PR이 자신이
바꾼 workflow로 검증을 생략할 수 있기 때문이다. 기본값은 `ci-execution-surface-change` Full 실행이다.

예외는 기본 브랜치에 등록된 `CI Impact Policy Controller`가 current head에 `CI Impact Policy` status를
발행한 same-repository PR뿐이다. controller는 PR head나 artifact를 실행하지 않고 live base의 정책 코드로
다음을 독립 확인한다.

1. exact code candidate의 CI·CodeQL과 변경 범위상 필요한 Render Diff가 같은 repository·branch·PR·SHA에서
   **fast-pass가 아닌 Full 실행**으로 성공했다. CodeQL은 언어별 Analyze job과 같은 run 이후 GHAS CodeQL
   check까지 성공 또는 neutral이어야 한다.
2. candidate 뒤 current head까지는 허용된 single-parent review-only commit뿐이다. current-base bridge는
   trusted controller가 commit object만 fetch해 자동 merge tree 일치 또는 `mydocs/` 한정 충돌 해소를 다시
   검증한 경우에만 허용한다.
3. status는 exact current head에 묶이고 policy version, `rfp=1`, current base SHA, trusted controller
   `pull_request_target` run identity가 모두 일치한다.

CI·CodeQL·Render Diff preflight는 이 status를 짧게 기다린 뒤에만 기존 candidate 탐색을 계속한다. status가
누락·pending·failed·stale이거나 candidate 실행·GHAS check·commit/file 목록·merge tree 중 하나라도 불완전하면
재사용하지 않고 Full 실행한다. 외부 fork의 실행 정책 변경은 이 예외 대상이 아니다.

`pull_request_target`과 `workflow_run`은 기본 브랜치에 있는 workflow만 등록한다. 따라서 controller 변경을
`devel`에 병합한 것만으로 이 예외가 활성화되지 않으며, 정상 release 절차로 `main`에 반영된 뒤부터 적용한다.

## B. PR 전체가 review-only

PR 전체 파일이 허용 범위에만 있으면 preflight는 base SHA를 candidate로 기록하고
all-review-only-no-code-impact fast-pass를 즉시 선택한다. candidate의 과거 Build & Test를 별도로 조회하지
않으며 heavy worker는 skipped된다. 최신 head의 preflight와 최종 Build & Test aggregate가 success인지
확인한다.

따라서 순수 문서·review 기준 자료 PR에 A 경로의 candidate-check 조회 조건을 잘못 적용하지 않는다.

### B.1 병합 후에는 검증 workflow를 시작하지 않는다

#7070부터 CI·CodeQL·Adapter inter-diff·Proptest roundtrip은 main/devel branch push를 구독하지
않는다. Oracle advisory도 devel push에서 실행하지 않는다. review-only 여부나 재사용 증거에
따라 병합 후 Full CI로 돌아가는 경로는 없다. 검증은 병합 전 PR에서 완료한다.

`Refresh nextest target duration data`만 devel push에서 duration 메타데이터를 갱신한다.
PR의 성공 B/C/D worker와 그 worker의 실제 attempt에 묶인 artifact를 검증하며, 자료가 없거나
불일치하면 갱신을 보류한다. 이전 Full candidate는 최종 head까지 linear review-only 변경으로
이어질 때만 시간 추정 자료로 사용한다. 이는 PR 승인이나 병합 tree 검증을 대신하지 않는다.
자세한 실행 경계는 [GitHub 운영 정책](../github_operations.md#병합-후-자동-실행-정책-7070)을 따른다.

## PR 검증의 Full CI fallback

다음 중 하나면 fast-pass로 단정하지 않고 workflow의 full CI 결과를 기다린다.

- code, test, CI workflow, Cargo.lock 변경. 단, CI workflow 변경 뒤 review-only 기록만 추가된 경우에는
  A.1의 trusted controller 증명이 전부 성립할 때만 예외로 한다.
- 기존 sample, golden, baseline, fixture의 수정·삭제·rename. 단, `pdf/**` 아래
  기존 PDF의 modified 상태는 기준 PDF 재산출 증적 갱신으로 보아 허용한다.
- `pdf/**` 아래 기존 PDF의 삭제·rename
- 허용 목록 밖의 신규 파일
- A 경로의 candidate workflow 누락·실패·미완료·PR identity 불일치, current-base merge tree 불일치,
  `mydocs/` 밖 충돌 해소·해소 경로 조회 실패·복수 base merge 또는 허용되지 않은 merge 형태
- preflight가 fast_pass=false를 반환

fast-pass는 merge 조건을 없애지 않는다. 최신 head, mergeable 상태, required aggregate, 메인테이너 승인을
확인한다. 완료된 원 PR의 기록만 담는 별도 B 경로 PR은 merge 뒤 issue/PR comment와 오늘할일을 반복하지 않고
devel sync와 branch/worktree/target cleanup만 수행한다.
