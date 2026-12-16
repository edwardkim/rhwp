# PR #10421 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10421)의 head `70a94ce74985e50d1d86f29b38fd7f7117431208`를 고정했습니다.
통합 순서는 22번째입니다.

## 제출 변경과 검증 범위

문서 텍스트 추출에 저장된 글머리표와 문단 번호를 포함한다.

- 확인 대상은 첫 번호·Wingdings 기호·개요 번호와 훑기 결과 유지입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `70a94ce74985` → `22d0fea1d89d`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/text_file_para_head.rs`의 4건이 통과했다.

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `70a94ce74985e50d1d86f29b38fd7f7117431208`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
