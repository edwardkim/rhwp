# PR #10375 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10375)의 head `e759875cbac55a5851e6b7ae91244a4818892b26`를 고정했습니다.
통합 순서는 1번째입니다.

## 제출 변경과 검증 범위

정적 SVG·메타파일은 확대 시 벡터로 재생하고, Print 경로의 원본 그림 마스크와 양축 잘림을 보정한다.

- 확인 대상은 WMF 1·2·3·12쪽과 SVG·OLE 대조군, 벡터 재생 및 폴백 검사입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `c1b267fb26f1` → `24e3df53032e`
- `977a896dc64d` → `363f024642fc`
- `945aae374969` → `c6c7723d7a35`
- `91f118bb62f5` → `c4f9f9ee459c`
- `39e007d5443f` → `7f85646683ab`
- `df46a5affcd6` → `aa575619c25b`
- `608ccf549e97` → `a299c4dcc9c4`
- `300d4c2348a0` → `872525921806`
- `1978dae5a575` → `5ceed148361d`
- `4a52e805149c` → `484e65ad2097`
- `d33a439a0c20` → `e132a21494eb`
- `e759875cbac5` → `2a919e5d7a5b`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `kmcc` | Native | 2 | 99.96% | 0 |
| `kmcc` | fresh WASM | 2 | 99.85% | 0 |
| `nifs` | Native | 4 | 99.97% | 0 |
| `nifs` | fresh WASM | 4 | 99.97% | 0 |
| `south` | Native | 3 | 99.99% | 0 |
| `south` | fresh WASM | 3 | 99.99% | 0 |
| `west` | Native | 6 | 99.86% | 0 |
| `west` | fresh WASM | 6 | 99.86% | 0 |
| `svg` | Native | 3 | 100.00% | 0 |
| `wmf` | Native | 15 | 91.51% | 2 |
| `ole` | Native | 1 | 92.15% | 0 |

## 판정

**승인**

실제 Native Skia 확대·벡터·래스터 폴백 검사와 네 공개 문서 15쪽을 확인했습니다. WMF에서 제출값과 차이가 난 쪽은 같은 글꼴과 같은 인쇄본으로 원 PR을 재출력했습니다. WMF Native와 fresh WASM 모두 15쪽 전부의 PNG가 일치했습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10350_vector_replay.rs`의 2건이 통과했다.

## 페이지별 증적

- `kmcc` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/native/kmcc/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/native/kmcc/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/kmcc/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/kmcc/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/kmcc/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/kmcc/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/kmcc/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/kmcc/overlay_002.png)
- `kmcc` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/wasm/kmcc/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/wasm/kmcc/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/kmcc/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/kmcc/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/kmcc/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/kmcc/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/kmcc/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/kmcc/overlay_002.png)
- `nifs` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/native/nifs/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/native/nifs/original.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/nifs/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/nifs/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/nifs/overlay_002.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/nifs/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/nifs/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/nifs/overlay_004.png)
- `nifs` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/wasm/nifs/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/wasm/nifs/original.tsv) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/nifs/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/nifs/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/nifs/overlay_002.png) · 4쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/nifs/rhwp_004.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/nifs/review_004.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/nifs/overlay_004.png)
- `south` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/native/south/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/native/south/original.tsv) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/south/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/south/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/south/overlay_003.png)
- `south` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/wasm/south/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/wasm/south/original.tsv) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/south/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/south/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/south/overlay_003.png)
- `west` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/native/west/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/native/west/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/west/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/west/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/west/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/west/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/west/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/west/overlay_002.png)
- `west` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/wasm/west/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/wasm/west/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/west/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/west/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/west/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/west/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/west/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/west/overlay_002.png)
- `svg` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/native/svg/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/native/svg/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/svg/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/svg/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/svg/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/svg/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/svg/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/svg/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/svg/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/svg/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/svg/overlay_003.png)
- `svg` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/wasm/svg/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/wasm/svg/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/svg/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/svg/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/svg/overlay_001.png) · 2쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/svg/rhwp_002.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/svg/review_002.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/svg/overlay_002.png) · 3쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/svg/rhwp_003.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/svg/review_003.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/svg/overlay_003.png)
- `wmf` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/native/wmf/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/native/wmf/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/wmf/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/wmf/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/wmf/overlay_001.png) · 15쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/wmf/rhwp_015.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/wmf/review_015.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/wmf/overlay_015.png)
- `wmf` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/wasm/wmf/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/wasm/wmf/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/wmf/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/wmf/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/wmf/overlay_001.png) · 15쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/wmf/rhwp_015.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/wmf/review_015.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/wmf/overlay_015.png)
- `ole` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/native/ole/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/native/ole/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/native/ole/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/native/ole/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/native/ole/overlay_001.png)
- `ole` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10375/wasm/ole/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10375/wasm/ole/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10375/wasm/ole/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10375/wasm/ole/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10375/wasm/ole/overlay_001.png)

[동일 조건의 원 PR·후보 Native 대조](../assets/integration_20261217_unassigned/10375/same-environment-native.json) · [fresh WASM 대조](../assets/integration_20261217_unassigned/10375/same-environment-wasm.json)

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `e759875cbac55a5851e6b7ae91244a4818892b26`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
