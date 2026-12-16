# PR #10429 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10429)의 head `568c9f75bd8e30abd9fde9dce9a4df8d8ef8faf6`를 고정했습니다.
통합 순서는 26번째입니다.

## 제출 변경과 검증 범위

Studio의 CanvasKit과 Canvas2D 재생에서 반복 해시·그림 조회·경로 호출을 줄인다.

- 확인 대상은 두 실제 화면 경로의 RGBA, 확대·스크롤 안정화, 표면 캐시입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `cffc9ad59656` → `c6ed76718b0f`
- `6774193b7197` → `7ec5c13ccc7e`
- `83a3dd188619` → `09b6fa570429`
- `bff0c5e2481a` → `7acf7bed0cda`
- `71a5803f3ab0` → `2e4e490b89dc`
- `49913e221229` → `c5130340ddf4`
- `d8bc9df3c487` → `828fa251924c`
- `556d467303f9` → `6f9de54052a0`
- `568c9f75bd8e` → `3598028dfb46`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다.

### 실제 Chrome 실행

- `replay-issue10360.test.mjs` 통과
- `scroll-zoom-issue10360.test.mjs --backend=canvas2d` 통과
- `scroll-zoom-issue10360.test.mjs --backend=canvaskit` 통과

## 판정

**메인터너 보정 후 승인**

CanvasKit·Canvas2D에서 실제 화면 재생과 1,000쪽 스크롤·확대를 통과했습니다. 새 스크립트 두 개를 Studio 검사의 권위 목록에 등록했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10269_cache_pressure.rs`의 2건이 통과했다.
- `tests/cases/issue_10269_page_cache.rs`의 4건이 통과했다.
- `tests/cases/issue_10269_page_generations.rs`의 5건이 통과했다.
- `tests/cases/issue_10269_section_cell_units.rs`의 2건이 통과했다.
- `tests/cases/issue_10356_page_changes.rs`의 5건이 통과했다.
- `tests/cases/issue_10360_canvas_cache.rs`의 7건이 통과했다.
- `tests/cases/issue_10360_svg.rs`의 3건이 통과했다.

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `568c9f75bd8e30abd9fde9dce9a4df8d8ef8faf6`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
