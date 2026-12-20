# PR #10392 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10392)의 head `e7e7e16ab6527939199fc48841086819b00ffab6`를 고정했습니다.
통합 순서는 4번째입니다.

## 제출 변경과 검증 범위

편집으로 바뀐 쪽만 다시 만들고 그림 캐시의 바이트 상한을 적용한다.

- 확인 대상은 페이지 국소 무효화, 캐시 바이트·스냅샷, 화면 재그리기 및 공통 인쇄 대조군입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `e8c34c77ebbd` → `90e3968fed2f`
- `b073a0e4b32b` → `d1410fe70ef3`
- `1ed06bb3c3ff` → `9d29cf6b549f`
- `f256e0b68fff` → `5b49e5f5fef7`
- `157da07d3bb9` → `27af82612dff`
- `e771ceeb9189` → `e9d3d417010b`
- `75065f2fe75d` → `fe2b823d76b2`
- `db98bad82a4b` → `03ef860cbf4e`
- `e7e7e16ab652` → `ed9740845b37`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

### 실제 Chrome 실행

- `frontend-canvas` 통과
- `replay-issue10360.test.mjs` 통과
- `issue-2214-page-local-repaint.test.mjs` 고정 devel과 후보 모두 938.2px로 실패했습니다. 두 실행의 기대값은 945.9px ±0.2였습니다.

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10269_cache_pressure.rs`의 2건이 통과했다.
- `tests/cases/issue_10269_page_cache.rs`의 4건이 통과했다.
- `tests/cases/issue_10269_page_generations.rs`의 5건이 통과했다.
- `tests/cases/issue_10269_section_cell_units.rs`의 2건이 통과했다.

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `e7e7e16ab6527939199fc48841086819b00ffab6`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
