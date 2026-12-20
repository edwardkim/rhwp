# PR #10261 셀프 리뷰 — nextest 실행 시간 자료 게시와 후속 문서 반영 순서

## 최종 판정

**승인**. 게시를 건너뛴 실행도 성공으로 끝날 수 있다. 후속 문서 반영 전에 병합 SHA와 게시 결과를 확인하도록 절차를 통일했다. 검토 기록을 포함한 최종 커밋에서 필수 검사와 병합 가능 여부를 다시 확인한 뒤 일반 병합한다.

## 접수 정보

- [PR #10261](https://github.com/edwardkim/rhwp/pull/10261) · 작성자 및 셀프 리뷰 담당 edwardkim · 별도 종료 대상 이슈 없음
- 기준 `devel` 커밋 `b7fffafd77aec8582985dc4bce5bd1e3a06ad335`, 검증한 제출 커밋 `5eca107dd15a6e2fc9dc8f62c3d9d1c8904b417a`
- 검토 시점에 일반 공개 PR로 열려 있었고 별도 리뷰어 요청과 병합 충돌은 없었다.
- [검토 절차](../../manual/pr_review_workflow.md)와 [역할 선택표](../../manual/pr_review/README.md)에 따라 [셀프 리뷰](../../manual/pr_review/collaborator_self_merge.md)를 적용했다. [접수](../../manual/pr_review/intake_and_review.md), [로컬 검증](../../manual/pr_review/local_validation.md), [문서 전용 검사](../../manual/pr_review/review_only_fast_pass.md), [후속 처리](../../manual/pr_review/post_merge.md)를 함께 확인했다.

## 변경과 검토 범위

[PR #10257의 실행](https://github.com/edwardkim/rhwp/actions/runs/49052857391/job/150885759359)은 후속 문서 반영으로 `devel`이 전진해 게시 단계가 생략됐다. [PR #10250의 게시 성공 사례](https://github.com/edwardkim/rhwp/actions/runs/49004007118/job/150727172197)와 비교했다.

- [게시 스크립트](../../../scripts/publish-nextest-duration-data.mjs)와 [갱신 작업](../../../.github/workflows/refresh-nextest-duration.yml)을 대조했다. 병합 SHA와 `sourceMergeSha`가 일치하는지 확인하고, 게시 완료와 동일 자료 재사용을 구별한다. 경로 필터로 실행이 제외된 경우에는 변경 경로를 근거로 남긴다.
- `devel`이 전진하면 새 커밋을 다시 확인한다. 측정 자료 브랜치가 전진했거나 원인을 모르는 생략·실패가 있으면 후속 반영을 보류한다. 직접 push와 별도 기록 PR 병합에 같은 원칙을 적용한다.
- HWP 사양 정오표에서 [PR #10241 검토 기록](pr_10241_review.md)으로 이어지는 링크가 보관 경로와 일치한다.

## 검증 입력과 결과

- 제출 트리와 기준 브랜치의 병합 시뮬레이션 결과가 같았다. `git diff --check`와 변경 파일 6개를 포함한 문서 671개의 내부 링크 검사를 통과했다.
- 셸 구문 검사와 모의 실행 5건을 통과했다. 확인한 SHA가 비어 있지 않고 로컬 부모와 원격 SHA 모두에 일치할 때만 push에 도달했다.
- 변경한 매뉴얼 3개의 메타데이터는 정상이다. 전체 검사에서 나온 기존 오류 24건의 목록은 변경 전후가 같다.
- 제출 커밋의 [CI](https://github.com/edwardkim/rhwp/actions/runs/49061014476)에서 `all-review-only-no-code-impact`로 판정했고 `Build & Test`가 성공했다. [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49061014206), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49061014090), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/49061014170), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/49061014085)도 문서 전용 경로로 성공했다.
- [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/49061014080)은 작업을 시작하지 못했다. 이후 [자동 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/49061047057)가 성공했고 제출 SHA의 `CI Impact Policy` 상태도 성공이었다.

## 시각 증적과 후속 처리

제품 코드·검사 코드·워크플로 정의를 변경하지 않아 Rust·WASM 빌드와 화면 대조는 생략했다. 별도 기여자 PR이나 종료할 이슈는 없다. 최종 커밋의 검사 결과를 원 PR에 셀프 리뷰로 남긴다.
