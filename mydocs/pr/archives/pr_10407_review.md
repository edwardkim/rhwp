# PR #10407 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10407)의 head `2f41d334ff063399e66dc5694925c563078e3642`를 고정했습니다.
통합 순서는 11번째입니다.

## 제출 변경과 검증 범위

네이티브 세션이 필요한 쪽을 먼저 배치하고 전체 페이지 수나 저장 결과를 동일하게 확정한다.

- 확인 대상은 편람 지연 페이지네이션, 세션 취소·실행 취소, 공통 인쇄 대조군입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `22959ddbde9e` → `6652debbf647`
- `b2507de22d5c` → `4caa7265828c`
- `151081b38955` → `3a093ab5019a`
- `ece6d6054cff` → `80783dd6c765`
- `ac96dd9a2a5e` → `d9c47dc30fbe`
- `9e680696e6c8` → `2a97194b5956`
- `415ee26d5a59` → `88e2ff7c5199`
- `2f41d334ff06` → `accce89aafab`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10269_cache_pressure.rs`의 2건이 통과했다.
- `tests/cases/issue_10269_page_cache.rs`의 4건이 통과했다.
- `tests/cases/issue_10269_page_generations.rs`의 5건이 통과했다.
- `tests/cases/issue_10269_section_cell_units.rs`의 2건이 통과했다.
- `tests/cases/issue_10279_region_cancellation.rs`의 1건이 통과했다.
- `tests/cases/issue_10279_visible_regions.rs`의 3건이 통과했다.
- `tests/cases/issue_10346_native_viewport.rs`의 2건이 통과했다.
- `tests/cases/issue_10346_runtime_layout.rs`의 4건이 통과했다.

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `2f41d334ff063399e66dc5694925c563078e3642`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
