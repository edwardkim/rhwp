# PR #10431 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10431)의 head `3e29f3680d5db058d44c0209e208056996b25bbb`를 고정했습니다.
통합 순서는 28번째입니다.

## 제출 변경과 검증 범위

중첩 표의 동일한 자식 높이만 재사용하고 다음 쪽으로 가는 셀 끝 줄을 보존한다.

- 확인 대상은 73498·82846의 76쪽 및 대조군 103쪽, 환경 지정, 셀 경계와 실측 처리시간입니다.
- 충돌을 해소한 파일은 `src/renderer/layout/table_layout.rs`, `src/renderer/layout/text_measurement.rs`입니다.

## 적용 커밋

- `b176e8b106b9` → `a0ac793a0499`
- `57b5b75d617d` → `052cbfa9750c`
- `eac5ca351f0f` → `6948682850d9`
- `e262b2ecd378` → `70943f8ca129`
- `527ba86c4a56` → `c421689a3ab6`
- `b4dab92ca2f6` → `4d0686743528`
- `d1422a444a25` → `62f683ee7e29`
- `2745b40eeaea` → `53327732c139`
- `219b321d6a7a` → `8f3131595ea4`
- `999ea37912f9` → `efd0aa9d3878`
- `30cddf0e1ce7` → `23b82a65cde8`
- `5dbfe0ce51ff` → `184be784ee5f`
- `5676415deade` → `047f44044c31`
- `3e29f3680d5d` → `95e22bb20723`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `73498` | Native | 56 | 99.13% | 18 |
| `82846` | Native | 20 | 98.79% | 7 |
| `56345` | Native | 21 | 99.92% | 2 |
| `76076` | Native | 82 | 99.98% | 0 |
| `76076` | fresh WASM | 82 | 99.98% | 0 |

## 판정

**메인터너 보정 후 승인**

중첩 표 첫 쪽과 이어받기 컷을 보존하며 선행 표 측정 최적화와 충돌을 해소했습니다. Linux Native에서 원 PR과 첫 통합판의 네 문서 179쪽 PNG가 모두 일치했습니다. Mac Chrome에서 재측정한 73498·82846·56345 97쪽의 원 PR과 최종 통합판 WASM PNG도 모두 일치했습니다. 76076은 기준 PDF의 원래 글꼴을 공급한 Native와 WASM에서 각각 82쪽의 최저값이 99.98%로 제출표보다 낮은 쪽이 없습니다.

### 확인한 Rust 검사

- `tests/cases/docs_1094_reflowed_table_cuts.rs`의 2건이 통과했다.

## 페이지별 증적

- `73498` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/native/73498/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/native/73498/original.tsv) · 7쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/73498/rhwp_007.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/73498/review_007.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/73498/overlay_007.png) · 32쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/73498/rhwp_032.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/73498/review_032.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/73498/overlay_032.png) · 33쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/73498/rhwp_033.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/73498/review_033.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/73498/overlay_033.png) · 37쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/73498/rhwp_037.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/73498/review_037.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/73498/overlay_037.png) · 38쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/73498/rhwp_038.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/73498/review_038.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/73498/overlay_038.png)
- `73498` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/wasm/73498/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/wasm/73498/original.tsv) · 7쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/73498/rhwp_007.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/73498/review_007.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/73498/overlay_007.png) · 32쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/73498/rhwp_032.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/73498/review_032.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/73498/overlay_032.png) · 33쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/73498/rhwp_033.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/73498/review_033.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/73498/overlay_033.png) · 37쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/73498/rhwp_037.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/73498/review_037.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/73498/overlay_037.png) · 38쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/73498/rhwp_038.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/73498/review_038.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/73498/overlay_038.png)
- `82846` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/native/82846/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/native/82846/original.tsv) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/82846/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/82846/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/82846/overlay_004.png) · 5쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/82846/rhwp_005.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/82846/review_005.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/82846/overlay_005.png) · 8쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/82846/rhwp_008.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/82846/review_008.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/82846/overlay_008.png) · 9쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/82846/rhwp_009.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/82846/review_009.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/82846/overlay_009.png) · 10쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/82846/rhwp_010.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/82846/review_010.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/82846/overlay_010.png) · 11쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/82846/rhwp_011.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/82846/review_011.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/82846/overlay_011.png) · 13쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/82846/rhwp_013.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/82846/review_013.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/82846/overlay_013.png)
- `82846` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/wasm/82846/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/wasm/82846/original.tsv) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/82846/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/82846/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/82846/overlay_004.png) · 5쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/82846/rhwp_005.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/82846/review_005.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/82846/overlay_005.png) · 8쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/82846/rhwp_008.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/82846/review_008.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/82846/overlay_008.png) · 9쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/82846/rhwp_009.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/82846/review_009.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/82846/overlay_009.png) · 10쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/82846/rhwp_010.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/82846/review_010.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/82846/overlay_010.png) · 11쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/82846/rhwp_011.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/82846/review_011.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/82846/overlay_011.png) · 13쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/82846/rhwp_013.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/82846/review_013.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/82846/overlay_013.png)
- `56345` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/native/56345/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/native/56345/original.tsv) · 7쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/56345/rhwp_007.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/56345/review_007.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/56345/overlay_007.png) · 16쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/56345/rhwp_016.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/56345/review_016.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/56345/overlay_016.png)
- `56345` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/wasm/56345/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/wasm/56345/original.tsv) · 7쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/56345/rhwp_007.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/56345/review_007.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/56345/overlay_007.png) · 16쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/56345/rhwp_016.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/56345/review_016.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/56345/overlay_016.png)
- `76076` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/native/76076/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/native/76076/original.tsv) · 19쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/76076/rhwp_019.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/76076/review_019.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/76076/overlay_019.png) · 25쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/native/76076/rhwp_025.png) · [리뷰](../assets/integration_20261217_unassigned/10431/native/76076/review_025.png) · [오버레이](../assets/integration_20261217_unassigned/10431/native/76076/overlay_025.png)
- `76076` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10431/wasm/76076/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10431/wasm/76076/original.tsv) · 19쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/76076/rhwp_019.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/76076/review_019.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/76076/overlay_019.png) · 25쪽 [raw PNG](../assets/integration_20261217_unassigned/10431/wasm/76076/rhwp_025.png) · [리뷰](../assets/integration_20261217_unassigned/10431/wasm/76076/review_025.png) · [오버레이](../assets/integration_20261217_unassigned/10431/wasm/76076/overlay_025.png)

[원 PR·통합판의 중첩 표 fresh WASM 대조](../assets/integration_20261217_unassigned/10431/same-environment-wasm.json)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `3e29f3680d5db058d44c0209e208056996b25bbb`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
