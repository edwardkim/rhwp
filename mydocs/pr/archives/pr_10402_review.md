# PR #10402 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10402)의 head `22613507ca9fa1b358e90a37d76ef034b87071f2`를 고정했습니다.
통합 순서는 9번째입니다.

## 제출 변경과 검증 범위

쪽 picture를 재사용해 타일을 래스터화하고 전체 화면과 타일 경계의 픽셀을 보존한다.

- 확인 대상은 타일 분할·선 굵기·병렬 래스터와 굵은 글꼴, 공통 인쇄 대조군입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `d4a34912fe68` → `9f7c5e8788d7`
- `e29cf9f66a2f` → `1117c9ffd96e`
- `be9eca706b47` → `086ee722e1c7`
- `3f889c7546b4` → `1ffbf7f80238`
- `5086a7feb9cb` → `159cd502363f`
- `8b4aef1c6d4a` → `6edd4c37b498`
- `3bf13aa1a10f` → `d57a65e144a2`
- `051f4f7b13e1` → `a1e3a90102f6`
- `83caacaeeda1` → `59521c609d04`
- `22613507ca9f` → `f552d67a7f51`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `bold-faces` | Native | 1 | 99.90% | 0 |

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

## 페이지별 증적

- `bold-faces` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10402/native/bold-faces/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10402/native/bold-faces/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10402/native/bold-faces/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10402/native/bold-faces/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10402/native/bold-faces/overlay_001.png)
- `bold-faces` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10402/wasm/bold-faces/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10402/wasm/bold-faces/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10402/wasm/bold-faces/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10402/wasm/bold-faces/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10402/wasm/bold-faces/overlay_001.png)

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `22613507ca9fa1b358e90a37d76ef034b87071f2`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
