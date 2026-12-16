# PR #10387 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10387)의 head `c600a54b08c45e83baf23c04456d235309a427c3`를 고정했습니다.
통합 순서는 3번째입니다.

## 제출 변경과 검증 범위

과학기술정책 보고서의 저장 행 경계와 병합 띠, 수정자·원 기호의 글꼴과 전진 폭을 보존한다.

- 확인 대상은 과학기술정책 391쪽, 목차, 수정자 합성 문서와 SO-SUEOP, 세대별 기호 전진 검사입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `81e613ba859f` → `385e0491068a`
- `0908cc8e809f` → `0c23131615bd`
- `55136d1655b3` → `3741b8f35c29`
- `e7bbbb1af858` → `8881a9460b68`
- `37e0d9127ae9` → `3bb8332c782b`
- `ffb66484d308` → `0f0fd75bba32`
- `14cd58bbcf5a` → `ad8ddb1dea3a`
- `02095bdf19b6` → `89507fed8276`
- `0fa4df5add69` → `3509f745a14f`
- `60dce2498987` → `0e6606896830`
- `797b87d1a7bd` → `1dd54247ffc8`
- `f9d72c452403` → `8e63957ed583`
- `d4760adf7477` → `5c9a493716e3`
- `2bedee06de2e` → `29e80ecf9a0e`
- `c600a54b08c4` → `465824c10a24`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `science` | Native | 391 | 96.66% | 172 |
| `science` | fresh WASM | 391 | 96.68% | 234 |
| `toc` | Native | 14 | 97.60% | 4 |
| `toc` | fresh WASM | 14 | 97.66% | 7 |
| `modifier` | Native | 1 | 97.94% | 1 |
| `modifier` | fresh WASM | 1 | 99.97% | 0 |
| `so-sueop` | Native | 46 | 94.94% | 7 |
| `so-sueop` | fresh WASM | 46 | 95.31% | 4 |

## 판정

**메인터너 보정 후 승인**

한/글 2007의 좁은 기호 반례에서 원형 기호의 전각 전진을 보존했습니다. 과학기술정책 391쪽, SO-SUEOP 46쪽 및 수정자 1쪽의 원 PR·후보 Native PNG가 같은 Linux에서 일치했습니다. 목차 14쪽 중 13쪽은 PNG가 같았고, 다른 1쪽도 독립 Print 기준 양쪽 99.99%였습니다. fresh WASM 452쪽의 동일 조건 대조에서 하락이 없었습니다. 목차는 작은 글꼴 파일에 없던 말줄임표를 같은 글꼴 전체판으로 공급하고 표지의 HY울릉도B를 공급해 1·2쪽을 제출값 99.99%·99.87%로 복원했습니다. 나머지 목차 쪽은 같은 공급에서 원 PR과 재대조한 14쪽 전부가 유지됐습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10345_rowbreak_inline_reset_row.rs`의 1건이 통과했다.
- `tests/cases/issue_10349_rowspan_block_offset_band.rs`의 1건이 통과했다.
- `tests/cases/issue_10359_halfwidth_square_symbol_slot.rs`의 2건이 통과했다.
- `tests/cases/issue_10365_spacing_modifier_symbol_slot.rs`의 2건이 통과했다.
- `tests/cases/issue_10370_wingdings_black_circle_bullet.rs`의 1건이 통과했다.
- `tests/cases/issue_10371_hft_round_marker_generation.rs`의 3건이 통과했다.

## 페이지별 증적

- `science` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/native/science/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/native/science/original.tsv) · 122쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_122.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_122.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_122.png) · 123쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_123.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_123.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_123.png) · 142쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_142.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_142.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_142.png) · 143쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_143.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_143.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_143.png) · 255쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_255.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_255.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_255.png) · 256쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_256.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_256.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_256.png) · 293쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_293.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_293.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_293.png) · 340쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_340.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_340.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_340.png) · 344쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/science/rhwp_344.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/science/review_344.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/science/overlay_344.png)
- `science` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/wasm/science/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/wasm/science/original.tsv) · 122쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_122.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_122.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_122.png) · 123쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_123.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_123.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_123.png) · 142쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_142.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_142.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_142.png) · 143쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_143.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_143.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_143.png) · 255쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_255.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_255.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_255.png) · 256쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_256.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_256.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_256.png) · 293쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_293.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_293.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_293.png) · 340쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_340.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_340.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_340.png) · 344쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/science/rhwp_344.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/science/review_344.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/science/overlay_344.png)
- `toc` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/native/toc/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/native/toc/original.tsv) · 7쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/toc/rhwp_007.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/toc/review_007.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/toc/overlay_007.png) · 10쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/toc/rhwp_010.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/toc/review_010.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/toc/overlay_010.png) · 14쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/toc/rhwp_014.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/toc/review_014.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/toc/overlay_014.png)
- `toc` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/wasm/toc/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/wasm/toc/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/toc/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/toc/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/toc/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/toc/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/toc/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/toc/overlay_002.png) · 7쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/toc/rhwp_007.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/toc/review_007.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/toc/overlay_007.png)
- `modifier` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/native/modifier/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/native/modifier/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/modifier/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/modifier/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/modifier/overlay_001.png)
- `modifier` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/wasm/modifier/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/wasm/modifier/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/modifier/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/modifier/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/modifier/overlay_001.png)
- `so-sueop` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/native/so-sueop/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/native/so-sueop/original.tsv) · 17쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/so-sueop/rhwp_017.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/so-sueop/review_017.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/so-sueop/overlay_017.png) · 26쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/so-sueop/rhwp_026.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/so-sueop/review_026.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/so-sueop/overlay_026.png) · 31쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/so-sueop/rhwp_031.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/so-sueop/review_031.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/so-sueop/overlay_031.png) · 43쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/so-sueop/rhwp_043.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/so-sueop/review_043.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/so-sueop/overlay_043.png) · 46쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/native/so-sueop/rhwp_046.png) · [리뷰](../assets/integration_20261217_unassigned/10387/native/so-sueop/review_046.png) · [오버레이](../assets/integration_20261217_unassigned/10387/native/so-sueop/overlay_046.png)
- `so-sueop` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/original.tsv) · 17쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/rhwp_017.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/review_017.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/overlay_017.png) · 26쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/rhwp_026.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/review_026.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/overlay_026.png) · 31쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/rhwp_031.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/review_031.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/overlay_031.png) · 43쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/rhwp_043.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/review_043.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/overlay_043.png) · 46쪽 [raw PNG](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/rhwp_046.png) · [리뷰](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/review_046.png) · [오버레이](../assets/integration_20261217_unassigned/10387/wasm/so-sueop/overlay_046.png)

[같은 조건의 원 PR·후보 fresh WASM 대조](../assets/integration_20261217_unassigned/10387/same-environment-wasm.json)

[목차 글꼴 보완 후 전쪽 대조](../assets/integration_20261217_unassigned/10387/toc-matched-fonts.json)

[목차의 글꼴 공급과 점선 위치](../assets/integration_20261217_unassigned/10387/toc-fonts.md)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `c600a54b08c45e83baf23c04456d235309a427c3`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
