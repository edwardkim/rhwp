# PR #10410 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10410)의 head `420bf8c5fe68107b6a6301da970d9cbfca76f064`를 고정했습니다.
통합 순서는 13번째입니다.

## 제출 변경과 검증 범위

Studio 화면 레이어의 원본 그림 대신 리소스 키를 전달하고 같은 원본의 중복 조회를 줄인다.

- 확인 대상은 실제 CanvasKit 화면의 문서 세대·캐시 키·RGBA 및 큰 그림입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `11072f95cf97` → `afefc4ee4c0a`
- `4a6fd2161b67` → `de77e9ff1c3f`
- `71e2a2d957b6` → `3156b3dd7266`
- `e3d954e073b8` → `423cf6592dca`
- `a28449ea2d0d` → `5321acc4aa8f`
- `7bfd7048ec94` → `c8c942c94a84`
- `0c2e947fc433` → `0130e934fda2`
- `6e50eee8eaae` → `d9a9bb062e4c`
- `420bf8c5fe68` → `09f95e7ca7d0`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

### 실제 Chrome 실행

- `screen-tree-issue10356.test.mjs` 통과
- `screen-tree-issue10356.test.mjs --large-image` 통과

## 판정

**메인터너 보정 후 승인**

실제 Chrome에서 문서 교체 후 그림 키의 소속, 같은 그림의 재조회 수, 큰 그림의 출력을 확인했습니다. 신규 화면 테스트를 Studio 검사의 권위 목록에 등록했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10269_cache_pressure.rs`의 2건이 통과했다.
- `tests/cases/issue_10269_page_cache.rs`의 4건이 통과했다.
- `tests/cases/issue_10269_page_generations.rs`의 5건이 통과했다.
- `tests/cases/issue_10269_section_cell_units.rs`의 2건이 통과했다.
- `tests/cases/issue_10356_page_changes.rs`의 5건이 통과했다.

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `420bf8c5fe68107b6a6301da970d9cbfca76f064`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
