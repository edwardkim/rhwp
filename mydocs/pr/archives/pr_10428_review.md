# PR #10428 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10428)의 head `18e4ba60d315b04b090f9b11d5ade4930abece48`를 고정했습니다.
통합 순서는 25번째입니다.

## 제출 변경과 검증 범위

새 표 칸에서 입력한 문단의 저장 줄 정보가 HWPX에 유지된다.

- 확인 대상은 수정 전·후 HWPX 기준 인쇄, 두 번 저장과 불변 셀 대조입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `2256b8c9d993` → `ffd1f78423ca`
- `f0793c81c57e` → `2bb6c0b01a3c`
- `41524efefff2` → `f697d2915ab6`
- `12b49e292d72` → `fdfc799b3ed4`
- `762213c16e14` → `fbbd58e5a5ad`
- `18e4ba60d315` → `406442ae7e28`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `edited-cell-base` | Native | 1 | 100.00% | 0 |
| `edited-cell-fixed` | Native | 1 | 100.00% | 0 |

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10348_edited_cell_linesegs.rs`의 5건이 통과했다.

## 페이지별 증적

- `edited-cell-base` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10428/native/edited-cell-base/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10428/native/edited-cell-base/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10428/native/edited-cell-base/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10428/native/edited-cell-base/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10428/native/edited-cell-base/overlay_001.png)
- `edited-cell-base` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-base/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-base/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-base/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-base/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-base/overlay_001.png)
- `edited-cell-fixed` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10428/native/edited-cell-fixed/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10428/native/edited-cell-fixed/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10428/native/edited-cell-fixed/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10428/native/edited-cell-fixed/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10428/native/edited-cell-fixed/overlay_001.png)
- `edited-cell-fixed` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-fixed/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-fixed/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-fixed/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-fixed/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10428/wasm/edited-cell-fixed/overlay_001.png)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `18e4ba60d315b04b090f9b11d5ade4930abece48`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
