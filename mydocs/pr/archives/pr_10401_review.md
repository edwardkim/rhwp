# PR #10401 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10401)의 head `f032edc6f5fae46cd3747cbbd40e5a2781c852fe`를 고정했습니다.
통합 순서는 8번째입니다.

## 제출 변경과 검증 범위

쪽·단 나누기 이후 자리차지 표에 원래 세로 오프셋을 적용한다.

- 확인 대상은 수성문화재단 편람 30쪽과 코로나19 17쪽, 도로교통 규칙 18쪽 대조입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `726e0b603634` → `ddb461808b96`
- `f032edc6f5fa` → `362e57680f33`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `10394` | Native | 4 | 99.87% | 0 |
| `10394` | fresh WASM | 4 | 100.00% | 0 |
| `road-46551` | Native | 30 | 99.84% | 4 |
| `suseong-full` | Native | 78 | 45.70% | — |
| `covid19-0307` | Native | 25 | 92.59% | 6 |

## 판정

**승인**

같은 환경의 원 PR 헤드와 통합판을 Native와 fresh WASM에서 각각 133쪽 대조해 하락 0쪽을 확인했습니다. 코로나19 17쪽의 표와 수성 편람 30쪽의 표 위치, 다음 쪽에 이어진 문장을 독립 Print와 대조했습니다. 코로나19 16쪽 92.59%와 수성 편람 52쪽 45%대는 원 PR부터 있던 차이이며 두 출력에서 해당 문서의 전쪽 PNG가 일치했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10389_empty_tail_stored_rewind.rs`의 1건이 통과했다.
- `tests/cases/issue_10394_page_break_anchor_offset.rs`의 1건이 통과했다.

## 페이지별 증적

- `10394` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/native/10394/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10401/native/10394/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/10394/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/10394/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/10394/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/10394/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/10394/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/10394/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/10394/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/10394/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/10394/overlay_003.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/10394/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/10394/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/10394/overlay_004.png)
- `10394` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/wasm/10394/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10401/wasm/10394/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/10394/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/10394/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/10394/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/10394/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/10394/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/10394/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/10394/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/10394/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/10394/overlay_003.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/10394/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/10394/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/10394/overlay_004.png)
- `road-46551` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/native/road-46551/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10401/native/road-46551/original.tsv) · 18쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/road-46551/rhwp_018.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/road-46551/review_018.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/road-46551/overlay_018.png)
- `road-46551` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/wasm/road-46551/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10401/wasm/road-46551/original.tsv) · 18쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/road-46551/rhwp_018.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/road-46551/review_018.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/road-46551/overlay_018.png)
- `suseong-full` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/native/suseong-full/silhouette.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_003.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_004.png) · 29쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_029.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_029.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_029.png) · 30쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_030.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_030.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_030.png) · 31쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_031.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_031.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_031.png) · 42쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_042.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_042.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_042.png) · 52쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_052.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_052.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_052.png) · 78쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/suseong-full/rhwp_078.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/suseong-full/review_078.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/suseong-full/overlay_078.png)
- `suseong-full` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/silhouette.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_003.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_004.png) · 29쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_029.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_029.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_029.png) · 30쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_030.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_030.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_030.png) · 31쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_031.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_031.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_031.png) · 42쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_042.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_042.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_042.png) · 52쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_052.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_052.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_052.png) · 78쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/rhwp_078.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/review_078.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/suseong-full/overlay_078.png)
- `covid19-0307` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/native/covid19-0307/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10401/native/covid19-0307/original.tsv) · 16쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/covid19-0307/rhwp_016.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/covid19-0307/review_016.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/covid19-0307/overlay_016.png) · 17쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/native/covid19-0307/rhwp_017.png) · [리뷰](../assets/integration_20261217_unassigned/10401/native/covid19-0307/review_017.png) · [오버레이](../assets/integration_20261217_unassigned/10401/native/covid19-0307/overlay_017.png)
- `covid19-0307` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/original.tsv) · 16쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/rhwp_016.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/review_016.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/overlay_016.png) · 17쪽 [raw PNG](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/rhwp_017.png) · [리뷰](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/review_017.png) · [오버레이](../assets/integration_20261217_unassigned/10401/wasm/covid19-0307/overlay_017.png)

[동일 조건의 원 PR·후보 Native 대조](../assets/integration_20261217_unassigned/10401/same-environment-native.json) · [fresh WASM 대조](../assets/integration_20261217_unassigned/10401/same-environment-wasm.json)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `f032edc6f5fae46cd3747cbbd40e5a2781c852fe`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
