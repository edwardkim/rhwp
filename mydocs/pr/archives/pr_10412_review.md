# PR #10412 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10412)의 head `0327124442e334cebecea644eae9a34daca660d2`를 고정했습니다.
통합 순서는 15번째입니다.

## 제출 변경과 검증 범위

머리말·꼬리말의 인라인 도형과 뒤따르는 빈 문단에 각각 높이와 위치를 준다.

- 확인 대상은 소방청 원본 2쪽과 일반 기여자용 보호 대조군 4종입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `6d22459b1506` → `50364923a324`
- `65f2114de1ca` → `6b6b52956627`
- `0327124442e3` → `d613a7e60282`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `firefighter` | Native | 2 | 100.00% | 0 |

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10406_footer_inline_shape.rs`의 1건이 통과했다.

## 페이지별 증적

- `firefighter` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10412/native/firefighter/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10412/native/firefighter/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10412/native/firefighter/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10412/native/firefighter/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10412/native/firefighter/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10412/native/firefighter/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10412/native/firefighter/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10412/native/firefighter/overlay_002.png)
- `firefighter` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10412/wasm/firefighter/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10412/wasm/firefighter/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10412/wasm/firefighter/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10412/wasm/firefighter/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10412/wasm/firefighter/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10412/wasm/firefighter/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10412/wasm/firefighter/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10412/wasm/firefighter/overlay_002.png)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `0327124442e334cebecea644eae9a34daca660d2`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
