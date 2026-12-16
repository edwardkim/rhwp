# PR #10436 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10436)의 head `6ae0e06c91c9b6b1f63f7ab8d03f669731adec4a`를
통합 후보의 30번째 변경 `3654adda31b446bc8dde8b1ec1f63ff2f18f79a1`로 적용했습니다. 체리픽 충돌은 없었습니다.

첫 줄 들여쓰기를 왼쪽 여백으로 옮겨 Shift+Tab 이후 첫 줄 좌표를 유지합니다.
커서가 첫 줄 시작보다 왼쪽에 있으면 문단 속성을 바꾸지 않습니다.

예비 통합 트리에서 집중 검사 9건과 실제 브라우저의 Shift+Tab, 기존 문단 길이 단위,
실행 취소 E2E를 통과했습니다. Shift+Tab 검사는 HWP·HWPX를 각각 두 번 저장·재열기해
들여쓰기, 왼쪽 여백과 본문을 대조했습니다. 최종 head는 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 같은 검사로 최종 산출물에서도 통과를 확인했습니다.
## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

### 실제 Chrome 실행

- `node-hanging-indent` 통과
- `shift-tab-hanging-indent-issue10435.test.mjs` 통과
- `paragraph-length-units-issue8860.test.mjs` 통과
- `undo-contracts.test.mjs` 통과

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `6ae0e06c91c9b6b1f63f7ab8d03f669731adec4a`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
