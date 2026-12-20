# PR #10414 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10414)의 head `063414a77be94e0d975c2e0f9ec707c2170458fa`를 고정했습니다.
통합 순서는 16번째입니다.

## 제출 변경과 검증 범위

그림이 있는 표의 첫 분할 조각이 들어가지 않을 때 행을 통째로 다음 쪽에 둔다.

- 확인 대상은 행 높이 경계 7쌍, 두 번 재저장 입력과 기존 그림 분할 대조군입니다.
- 충돌을 해소한 파일은 `.gitattributes`입니다.

## 적용 커밋

- `19b40685bd02` → `fb6970be8220`
- `76f8fbe3f733` → `e3c0aecbcde4`
- `936e95ca6dd8` → `9dcc185e423f`
- `063414a77be9` → `f0e712ca1a73`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `picture-row0` | Native | 2 | 100.00% | 0 |
| `picture-row461` | Native | 2 | 100.00% | 0 |
| `picture-row462` | Native | 2 | 100.00% | 0 |
| `picture-row2660` | Native | 2 | 100.00% | 0 |
| `picture-two-save` | Native | 2 | 100.00% | 0 |
| `picture-gap-save` | Native | 2 | 100.00% | 0 |
| `picture-control8472` | Native | 2 | 100.00% | 0 |

## 판정

**메인터너 보정 후 승인**

첫 조각이 들어갈 때와 밀어야 할 때를 다룬 7종 14쪽을 두 출력에서 모두 100.00%로 확인했습니다. 파일 속성 충돌에서 선행 형식 규칙을 보존하고 신규 기준 파일 속성만 합쳤습니다.

### 확인한 Rust 검사

- `tests/cases/issue_8627_picture_row_frame.rs`의 5건이 통과했다.

## 페이지별 증적

- `picture-row0` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row0/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row0/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row0/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row0/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row0/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row0/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row0/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row0/overlay_002.png)
- `picture-row0` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row0/overlay_002.png)
- `picture-row461` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row461/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row461/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row461/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row461/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row461/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row461/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row461/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row461/overlay_002.png)
- `picture-row461` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row461/overlay_002.png)
- `picture-row462` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row462/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row462/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row462/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row462/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row462/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row462/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row462/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row462/overlay_002.png)
- `picture-row462` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row462/overlay_002.png)
- `picture-row2660` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row2660/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/native/picture-row2660/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row2660/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row2660/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row2660/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-row2660/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-row2660/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-row2660/overlay_002.png)
- `picture-row2660` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-row2660/overlay_002.png)
- `picture-two-save` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/native/picture-two-save/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/native/picture-two-save/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-two-save/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-two-save/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-two-save/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-two-save/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-two-save/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-two-save/overlay_002.png)
- `picture-two-save` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-two-save/overlay_002.png)
- `picture-gap-save` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-gap-save/overlay_002.png)
- `picture-gap-save` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-gap-save/overlay_002.png)
- `picture-control8472` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/native/picture-control8472/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/native/picture-control8472/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-control8472/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-control8472/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-control8472/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/native/picture-control8472/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/native/picture-control8472/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/native/picture-control8472/overlay_002.png)
- `picture-control8472` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10414/wasm/picture-control8472/overlay_002.png)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `063414a77be94e0d975c2e0f9ec707c2170458fa`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
