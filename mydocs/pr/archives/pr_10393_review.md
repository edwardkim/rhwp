# PR #10393 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10393)의 head `80360d3be804f45dd733b37084784b4b0373552e`를 고정했습니다.
통합 순서는 5번째입니다.

## 제출 변경과 검증 범위

쪽 나누기 앞의 빈 문단이 다음 쪽에 소속된 경우 해당 쪽을 유지한다.

- 확인 대상은 7쪽 발췌본과 수성문화재단 편람 원본 78쪽, 3·4쪽의 쪽 나누기입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `c1a9213c112c` → `15ddc4285b4e`
- `41292b318590` → `ab4b3c2b8fa4`
- `80360d3be804` → `be91d498b207`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `10389` | Native | 7 | 97.26% | 0 |
| `10389` | fresh WASM | 7 | 99.64% | 0 |

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10389_empty_tail_stored_rewind.rs`의 1건이 통과했다.

## 페이지별 증적

- `10389` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10393/native/10389/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10393/native/10389/original.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10393/native/10389/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10393/native/10389/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10393/native/10389/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10393/native/10389/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10393/native/10389/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10393/native/10389/overlay_003.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10393/native/10389/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10393/native/10389/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10393/native/10389/overlay_004.png)
- `10389` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10393/wasm/10389/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10393/wasm/10389/original.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10393/wasm/10389/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10393/wasm/10389/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10393/wasm/10389/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10393/wasm/10389/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10393/wasm/10389/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10393/wasm/10389/overlay_003.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10393/wasm/10389/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10393/wasm/10389/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10393/wasm/10389/overlay_004.png)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `80360d3be804f45dd733b37084784b4b0373552e`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
