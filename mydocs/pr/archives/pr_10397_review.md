# PR #10397 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10397)의 head `9623f028afe502748f8d2d32d5dedbc7bb4b5a6f`를 고정했습니다.
통합 순서는 6번째입니다.

## 제출 변경과 검증 범위

본문과 셀의 입력·IME 조합을 처리할 때 이력과 좌표 캐시로 불필요한 문서 복사를 줄인다.

- 확인 대상은 본문·셀 IME 확정과 실행 취소, 대형 문서 및 공통 인쇄 대조군입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `36c8507847be` → `a902c90157ed`
- `9cd8963a1b96` → `2a546abd32a1`
- `4dd8cf539006` → `f7bb4dc37d38`
- `d77ff0346600` → `0b339ef7e6a8`
- `595893da084d` → `2f7cadfdbaad`
- `6b5727660fb0` → `478eb18b78c6`
- `c391c3848ea9` → `119effa40c1e`
- `7608b7185f2e` → `a25a837906a5`
- `9623f028afe5` → `f785c0d6f865`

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
- `tests/cases/issue_10272_local_text.rs`의 2건이 통과했다.
- `tests/cases/issue_10272_native_geometry.rs`의 2건이 통과했다.
- `tests/cases/issue_10272_range_history.rs`의 9건이 통과했다.

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `9623f028afe502748f8d2d32d5dedbc7bb4b5a6f`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
