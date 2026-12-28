# PR #11119 self-review — nextest 시간 자료 갱신 job 타임아웃 20분 상향

## 최종 판정

**승인·병합 완료** — CI workflow 변경 PR이므로 옵션 2에 따라 원 PR은 기록 커밋 없이
병합하고, 이 검토서와 오늘할일을 별도 기록 PR로 반영한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, post_merge.md(옵션 2), review_only_fast_pass.md(본 기록 PR)
loaded documents: pr_review_workflow.md, pr_review/README.md, collaborator_self_merge.md,
  post_merge.md(7.11 옵션 2)
current head: 병합 완료 — merge SHA `916d1f5c361d5aedfe2b72bafcf30b65a9b2f340`
~~~

## 접수 정보와 변경 범위

- [PR #11119](https://github.com/edwardkim/rhwp/pull/11119), edwardkim, `devel` 대상.
  Refs #11118. 작업지시자 처리 지시: 2026-12-29 KST("2번부터 먼저 처리").
- 검증 code head `5b7cb178ae6ec4c9256a64a0dc67393d8b201a62`, base `3142bedbc2`.
- 변경: `.github/workflows/refresh-nextest-duration.yml`의 `timeout-minutes` 10→20과
  사유 주석 1줄(+2/−1). 트리거·권한·단계 로직·스크립트 무변경.
- 근거: 2026-12-28 하루에 두 병합 SHA의 run이 checkout 단계에서 10분 한도 초과로
  취소됐다(#11071 병합분 1회, #11072 병합분 attempt 1·2 —
  [run 52295187507](https://github.com/edwardkim/rhwp/actions/runs/52295187507)).
  정상 성공 run의 checkout도 7분대(`fetch-depth: 1`임에도 작업 트리 크기 때문)라
  한도 여유가 3분 미만이었다. 이 워크플로는 메타데이터 갱신 전용(#7070 계약)이라
  상향에 따른 자원 위험이 없다.

## 검증

- 로컬: YAML 파싱 통과. actionlint는 실행 환경 제약으로 미실행이며 CI의 workflow
  검사로 보완했다. 조판·렌더링 영향 없음(Visual Sweep 비해당).
- 정확한 code head의 GitHub Actions: check-run 성공 30·범위 외 skip 7·실패 0,
  mergeable=true·clean 확인 후 `--match-head-commit`으로 병합했다.
- **병합 후 실측 검증**: 병합 SHA `916d1f5c36`의
  [refresh run 52434238356](https://github.com/edwardkim/rhwp/actions/runs/52434238356)이
  1차 시도에 성공했고 checkout 7분 27초 — 종전 10분 한도였다면 여유 2분대로 재발
  위험이 그대로였을 측정치다. 게시 결과 객체 `published: true`,
  `sourceMergeSha: 916d1f5c36…` 일치 확인.

## 후속

- 후속 최적화 후보(sparse-checkout으로 checkout 수 초화)는 #11118 본문에 비범위로
  기록했다. 이슈 종료는 작업지시자 판단에 따른다.
