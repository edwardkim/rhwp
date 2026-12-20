# PR #10408 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10408)의 head `0a096165da1852915d4a53f7eb467ff9358a2e00`를 고정했습니다.
통합 순서는 12번째입니다.

## 제출 변경과 검증 범위

저장 줄 위치가 없는 문단의 다음 문단과 함께 속성을 다음 단위와 한 쪽에 배치한다.

- 확인 대상은 합성 문서 5쪽과 저장 줄이 있는 문단 대조군입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `0a096165da18` → `e78036c277f6`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `keep-with-next` | Native | 5 | 100.00% | 0 |

## 판정

**승인**

통합판에서 제출 변경과 위에 기록한 대조군의 동작을 확인했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_8521_keep_with_next_unstored.rs`의 3건이 통과했다.

## 페이지별 증적

- `keep-with-next` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10408/native/keep-with-next/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10408/native/keep-with-next/original.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10408/native/keep-with-next/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10408/native/keep-with-next/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10408/native/keep-with-next/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10408/native/keep-with-next/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10408/native/keep-with-next/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10408/native/keep-with-next/overlay_003.png)
- `keep-with-next` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/original.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10408/wasm/keep-with-next/overlay_003.png)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `0a096165da1852915d4a53f7eb467ff9358a2e00`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
