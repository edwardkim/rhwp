# PR #10405 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10405)의 head `d2b4d2bed6c248bcc8486e366129490a0d567b65`를 고정했습니다.
통합 순서는 10번째입니다.

## 제출 변경과 검증 범위

이어받은 표가 실제 남은 높이를 지키며 다음 표, 표제와 각주를 적절한 쪽에 둔다.

- 확인 대상은 공공 연구 문서 5종 989쪽과 캡션·각주·표 분할 경계입니다.
- 충돌을 해소한 파일은 `src/renderer/font_metrics_overlays.rs`입니다.

## 적용 커밋

- `fb1c48240a21` → `1df6c644e986`
- `73a7b078efa7` → `9a1b711d8c3d`
- `8c4aba1830ad` → `a486d730e8ca`
- `9861bf9dc884` → `e6ce0921db11`
- `a4fdf1371cd1` → `80513f3438d3`
- `886c057d2bea` → `5367d85f384f`
- `7d4ec43140f7` → `5b3666da67f7`
- `b99b1dc41d9c` → `78b56617513a`
- `ec9664de4ce7` → `4835b892bee0`
- `a1c01ad7d880` → `aab44d0ac4c5`
- `04f7b3a72828` → `1b35d7e731c9`
- `c91be53f59c9` → `a9c8d43e43b6`
- `596039a0601a` → `2453a787dd57`
- `35e2be86d331` → `39a5285de581`
- `6638f106ddd5` → `c023d59503ea`
- `a1640734b42a` → `bdd80d69defc`
- `82ea3a52de88` → `a990359e2b43`
- `33522b9aa204` → `4c2c22905d55`
- `2d0fc84c6524` → `a9463b202ad1`
- `5dc72525f57d` → `4aded9b0b8a5`
- `11782bbdf7e8` → `21bb8a757eb2`
- `90156a1161be` → `3575026cb3cf`
- `3058759f963c` → `ea77dbcb284c`
- `e49bb483d6d2` → `d3897a7767ee`
- `d345beef026f` → `d92381a00db7`
- `438585c03505` → `41a41e86d6b1`
- `50c8c71687a3` → `fdef822dae15`
- `c2268e27e187` → `45452314c498`
- `817318c01bdb` → `cc68d1ed2aca`
- `86c923d5ef88` → `27b0cecc1d75`
- `d2b4d2bed6c2` → `5d1ed16d4c4a`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `row-748` | Native | 123 | 90.69% | 49 |
| `row-748` | fresh WASM | 123 | 90.66% | 52 |
| `row-631` | Native | 159 | 98.35% | 92 |
| `row-631` | fresh WASM | 159 | 98.26% | 103 |
| `row-138` | Native | 274 | 98.07% | 16 |
| `row-138` | fresh WASM | 274 | 98.30% | 11 |
| `row-581` | Native | 214 | 99.20% | 120 |
| `row-581` | fresh WASM | 214 | 98.96% | 87 |
| `row-834` | Native | 219 | 95.78% | 31 |

## 판정

**메인터너 보정 후 승인**

글꼴 메트릭 충돌에서 선행 기호 전진 규칙과 이어받기 표의 높이 보정을 함께 보존했습니다. 같은 Windows에서 원 PR과 처음 통합한 후보의 Native 5종 989쪽 PNG가 모두 일치했습니다. 최종 보정 뒤 다시 확인한 Mac Native의 변화는 row-138 134쪽으로, 글꼴 공급을 맞춘 뒤 91.22%에서 99.66%로 올랐습니다. 같은 Mac Chrome과 글꼴 공급에서 fresh WASM 5종 989쪽 PNG도 모두 일치했습니다. 119쪽 Native는 한컴바탕을 맞춘 대조에서 100.00%, 178쪽은 원 PR의 HCI Poppy 기울임 설정으로 Native 99.44%, WASM 99.99%였습니다. 같은 조건에서의 원 PR 비교와 제출표를 `페이지별 증적` 아래에 연결했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_8480_table_page_break.rs`의 6건이 통과했다.

## 페이지별 증적

- `row-748` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/native/row-748/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/native/row-748/original.tsv) · 119쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/native/row-748/rhwp_119.png) · [리뷰](../assets/integration_20261217_unassigned/10405/native/row-748/review_119.png) · [오버레이](../assets/integration_20261217_unassigned/10405/native/row-748/overlay_119.png)
- `row-748` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-748/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-748/original.tsv) · 50쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/wasm/row-748/rhwp_050.png) · [리뷰](../assets/integration_20261217_unassigned/10405/wasm/row-748/review_050.png) · [오버레이](../assets/integration_20261217_unassigned/10405/wasm/row-748/overlay_050.png)
- `row-631` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/native/row-631/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/native/row-631/original.tsv) · 148쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/native/row-631/rhwp_148.png) · [리뷰](../assets/integration_20261217_unassigned/10405/native/row-631/review_148.png) · [오버레이](../assets/integration_20261217_unassigned/10405/native/row-631/overlay_148.png)
- `row-631` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-631/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-631/original.tsv) · 148쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/wasm/row-631/rhwp_148.png) · [리뷰](../assets/integration_20261217_unassigned/10405/wasm/row-631/review_148.png) · [오버레이](../assets/integration_20261217_unassigned/10405/wasm/row-631/overlay_148.png)
- `row-138` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/native/row-138/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/native/row-138/original.tsv) · 197쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/native/row-138/rhwp_197.png) · [리뷰](../assets/integration_20261217_unassigned/10405/native/row-138/review_197.png) · [오버레이](../assets/integration_20261217_unassigned/10405/native/row-138/overlay_197.png)
- `row-138` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-138/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-138/original.tsv) · 197쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/wasm/row-138/rhwp_197.png) · [리뷰](../assets/integration_20261217_unassigned/10405/wasm/row-138/review_197.png) · [오버레이](../assets/integration_20261217_unassigned/10405/wasm/row-138/overlay_197.png)
- `row-581` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/native/row-581/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/native/row-581/original.tsv) · 182쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/native/row-581/rhwp_182.png) · [리뷰](../assets/integration_20261217_unassigned/10405/native/row-581/review_182.png) · [오버레이](../assets/integration_20261217_unassigned/10405/native/row-581/overlay_182.png)
- `row-581` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-581/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-581/original.tsv) · 182쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/wasm/row-581/rhwp_182.png) · [리뷰](../assets/integration_20261217_unassigned/10405/wasm/row-581/review_182.png) · [오버레이](../assets/integration_20261217_unassigned/10405/wasm/row-581/overlay_182.png)
- `row-834` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/native/row-834/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/native/row-834/original.tsv) · 191쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/native/row-834/rhwp_191.png) · [리뷰](../assets/integration_20261217_unassigned/10405/native/row-834/review_191.png) · [오버레이](../assets/integration_20261217_unassigned/10405/native/row-834/overlay_191.png)
- `row-834` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-834/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10405/wasm/row-834/original.tsv) · 191쪽 [raw PNG](../assets/integration_20261217_unassigned/10405/wasm/row-834/rhwp_191.png) · [리뷰](../assets/integration_20261217_unassigned/10405/wasm/row-834/review_191.png) · [오버레이](../assets/integration_20261217_unassigned/10405/wasm/row-834/overlay_191.png)

[같은 조건의 원 PR·후보 fresh WASM 대조](../assets/integration_20261217_unassigned/10405/same-environment-wasm.json)

[Windows Native 989쪽 대조](../assets/integration_20261217_unassigned/10405/same-environment-native.json)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `d2b4d2bed6c248bcc8486e366129490a0d567b65`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
