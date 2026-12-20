# PR #10427 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10427)의 head `a03beb6dd82eb9dc94194c92eff0a87693f4f512`를 고정했습니다.
통합 순서는 24번째입니다.

## 제출 변경과 검증 범위

셀 간격이 0인 CellBreak 표의 첫 조각에서도 100 HU를 남긴다.

- 확인 대상은 16쪽 합성 문서, 첫 행 및 이어지는 행 분할의 양쪽 경계입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `a03beb6dd82e` → `51498c2153d6`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `reserve` | Native | 16 | 100.00% | 0 |

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10413_first_fragment_bottom_reserve.rs`의 1건이 통과했다.

## 페이지별 증적

- `reserve` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10427/native/reserve/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10427/native/reserve/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10427/native/reserve/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10427/native/reserve/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10427/native/reserve/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10427/native/reserve/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10427/native/reserve/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10427/native/reserve/overlay_002.png)
- `reserve` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10427/wasm/reserve/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10427/wasm/reserve/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10427/wasm/reserve/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10427/wasm/reserve/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10427/wasm/reserve/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10427/wasm/reserve/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10427/wasm/reserve/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10427/wasm/reserve/overlay_002.png)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `a03beb6dd82eb9dc94194c92eff0a87693f4f512`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
