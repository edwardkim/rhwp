# PR #9584 자체 검토 — 보존된 한컴 Print 영수증의 색인

**승인.** postmelee가 검토한 제출 커밋은 `cee58be472681560cfa83e542ee3df61ff727a70`이다. 병합 전 [공개 자체 검토](https://github.com/edwardkim/rhwp/pull/9584#issuecomment-7251344309)를 남겼고, 필수 검사가 성공한 같은 커밋을 [`b0849be3`](https://github.com/edwardkim/rhwp/commit/b0849be3e3e2a9efcea62fdd427f27e715c1adec)로 squash 병합했다. [구현 이슈 #9583](https://github.com/edwardkim/rhwp/issues/9583)은 병합 후 종료됐다.

## 검토 범위

[영수증 색인](../../../tools/oracle_public/print_receipt_index.json)에서 원본 파일 세 개의 상대 경로·형식·SHA-256을 확인했다. 기존 `cases[]` 두 파일의 34·31행과 `records[]` 원장의 66행을 읽는다. 등록 건수를 특정 원본의 인쇄 성공이나 렌더링 충실도로 집계하지 않는다. 현재 원본·PDF 쌍의 실제 바이트와 전처리, 쪽 범위, 새 모드의 인쇄·다운로드 증거는 각 감사 절차에서 확인해야 한다. 기존 원장과 인쇄 영수증 판정 코드는 변경되지 않았다.

## 확인한 검사

- Python 3.14로 `python3 tools/oracle_public/verify_print_receipt_index.py`를 실행해 등록 원문 3개의 SHA-256과 각 파일의 행 수를 대조했다. 관련 테스트 55건과 이를 포함한 `python3 -m unittest discover -s tools/oracle_public` 전체 135건이 통과했다.
- 전용 sparse checkout에서 워크플로와 같은 셸 명령으로 색인 테스트 4건이 통과했다. 등록 파일 끝에 개행 한 바이트를 추가하면 원문 해시 검사가 실패했다. 경로 이탈, 중복, 형식 불일치, 쌍 식별 정보 및 기록 수 오류도 확인했다.
- [신규 PR 색인 검사](https://github.com/edwardkim/rhwp/actions/runs/46227528643/job/141235823465), [CI](https://github.com/edwardkim/rhwp/actions/runs/46227528648), [필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46227528648/job/141242509761)가 정확한 제출 커밋에서 성공했다. 병합 직전 GitHub 검사 33개가 성공했고 5개가 정책에 따라 생략됐다.

CI 실행 정의 변경에 해당해 저장소의 [옵션 2 후속 기록 절차](../../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 적용했다.
