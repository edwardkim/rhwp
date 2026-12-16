# PR #10398 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10398)의 head `b22db8f2e6a51be67646bd6f709cbc7ee962ca3a`를 고정했습니다.
통합 순서는 7번째입니다.

## 제출 변경과 검증 범위

한글 음절 조합과 브라우저가 발견한 글꼴을 보존하고 셀과 글꼴 목록의 갱신을 줄인다.

- 확인 대상은 조합 확정·삭제·붙여넣기, CustomEvent와 실제 브라우저 IME 탐색입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `318e78015b43` → `2e2224399ea2`
- `b22db8f2e6a5` → `900e5da9f059`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

### 실제 Chrome 실행

- `ime-navigation.test.mjs` 통과

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)
