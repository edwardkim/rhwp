# PR #10420 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10420)의 head `c5fc3be2628506f0dc8aa3ae8c88359c49422cb9`를 고정했습니다.
통합 순서는 21번째입니다.

## 제출 변경과 검증 범위

범위를 넘는 편집 숫자와 지수 표기를 저장 형식에 맞게 검증한다.

- 확인 대상은 음수·지수 표기·초과값과 편집 후 HWP/HWPX 다시 저장입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `79c2e49df19b` → `16867536fede`
- `c5fc3be26285` → `372f59c33871`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/edit_number_bounds.rs`의 7건이 통과했다.

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `c5fc3be2628506f0dc8aa3ae8c88359c49422cb9`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
