# PR #10411 검토

[원 PR](https://github.com/edwardkim/rhwp/pull/10411)의 head `70448b3204df4a81154a4148799c620500008672`를 고정했습니다.
통합 순서는 14번째입니다.

## 제출 변경과 검증 범위

확대 해치 패턴, 원뿔 채움과 수식 윗장식 방향을 독립 Print에 맞춘다.

- 확인 대상은 해치 2종, 원뿔 2종, 양방향 화살표와 Check·Acute·Grave·Arch입니다.
- 누적 체리픽 충돌은 0건입니다.

## 적용 커밋

- `d34d25c61bcc` → `64f34596dd6e`
- `c2ca36e73ab8` → `c15aa1edaa56`
- `9d539572eb27` → `097e6bea7e2d`
- `60c8bed93aeb` → `b41539a68225`
- `ee7365a3806e` → `60c0cb8e644e`
- `c678d2e614f5` → `c47c10b68bfd`
- `a52ccd11535b` → `d2d6f445b248`
- `e4980b42eef3` → `ea95822d4b0b`
- `70448b3204df` → `93a2db954911`

## 확인한 통합판 산출물

기준 `devel`은 `5f84083f1ebb7e243411576c63543c8a8c3460e6`이고 검증한 통합판은 `a7c5e280b5ee2b39eddd06d05e5f277b3446a270`입니다. 독립 한컴 Print와 96 DPI raw 실루엣의 소수 둘째 자리 표시값을 대조했습니다.

| 문서 | 출력 | 쪽수 | 최저 | 제출 TSV 대비 미달 |
| --- | --- | ---: | ---: | ---: |
| `hatch` | Native | 1 | 100.00% | 0 |
| `hatch-x` | Native | 1 | 100.00% | 0 |
| `angle0` | Native | 6 | 99.98% | 0 |
| `angle90` | Native | 6 | 99.95% | 0 |
| `dyad` | Native | 1 | 98.82% | 0 |
| `check` | Native | 1 | 100.00% | 0 |
| `acute` | Native | 1 | 100.00% | 0 |
| `grave` | Native | 1 | 100.00% | 0 |
| `arch` | Native | 1 | 99.98% | 0 |

## 판정

**승인**

Native Skia의 확대 무늬·복합선과 원뿔 채움을 확인했습니다. 실제 Chrome에서 Check·Acute·Grave·Arch 윗장식 네 종류를 통과했습니다. Dyad 1쪽의 99.24% 제출값과 99.18% Mac 값은 원 PR의 fresh WASM을 같은 Chrome과 글꼴에서 다시 측정해 비교했습니다. 원 PR과 후보 모두 99.18%이며 PNG가 같습니다.

### 확인한 Rust 검사

- `tests/cases/issue_10357_equation_accents.rs`의 3건이 통과했다.

## 페이지별 증적

- `hatch` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/hatch/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/hatch/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/hatch/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/hatch/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/hatch/overlay_001.png)
- `hatch` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/hatch/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/hatch/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/hatch/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/hatch/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/hatch/overlay_001.png)
- `hatch-x` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/hatch-x/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/hatch-x/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/hatch-x/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/hatch-x/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/hatch-x/overlay_001.png)
- `hatch-x` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/hatch-x/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/hatch-x/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/hatch-x/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/hatch-x/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/hatch-x/overlay_001.png)
- `angle0` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/angle0/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/angle0/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/angle0/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/angle0/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/angle0/overlay_001.png) · 6쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/angle0/rhwp_006.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/angle0/review_006.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/angle0/overlay_006.png)
- `angle0` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/angle0/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/angle0/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/angle0/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/angle0/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/angle0/overlay_001.png) · 6쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/angle0/rhwp_006.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/angle0/review_006.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/angle0/overlay_006.png)
- `angle90` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/angle90/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/angle90/original.tsv) · 5쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/angle90/rhwp_005.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/angle90/review_005.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/angle90/overlay_005.png)
- `angle90` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/angle90/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/angle90/original.tsv) · 5쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/angle90/rhwp_005.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/angle90/review_005.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/angle90/overlay_005.png)
- `dyad` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/dyad/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/dyad/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/dyad/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/dyad/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/dyad/overlay_001.png)
- `dyad` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/dyad/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/dyad/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/dyad/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/dyad/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/dyad/overlay_001.png)
- `check` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/check/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/check/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/check/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/check/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/check/overlay_001.png)
- `check` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/check/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/check/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/check/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/check/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/check/overlay_001.png)
- `acute` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/acute/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/acute/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/acute/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/acute/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/acute/overlay_001.png)
- `acute` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/acute/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/acute/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/acute/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/acute/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/acute/overlay_001.png)
- `grave` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/grave/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/grave/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/grave/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/grave/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/grave/overlay_001.png)
- `grave` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/grave/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/grave/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/grave/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/grave/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/grave/overlay_001.png)
- `arch` Native [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/native/arch/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/native/arch/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/native/arch/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/native/arch/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/native/arch/overlay_001.png)
- `arch` fresh WASM [통합판 전쪽 TSV](../assets/integration_20261217_unassigned/10411/wasm/arch/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_unassigned/10411/wasm/arch/original.tsv) · 1쪽 [raw PNG](../assets/integration_20261217_unassigned/10411/wasm/arch/rhwp_001.png) · [리뷰](../assets/integration_20261217_unassigned/10411/wasm/arch/review_001.png) · [오버레이](../assets/integration_20261217_unassigned/10411/wasm/arch/overlay_001.png)

[같은 환경의 원 PR과 후보 수식 1쪽 PNG 대조](../assets/integration_20261217_unassigned/10411/same-environment-wasm.json)

[공개 공통 인쇄 대조군의 제출 TSV 대조](../assets/integration_20261217_unassigned/shared-original-tsv-identity.json) · [4종 15쪽 통합판 증적](pr_10375_review.md#페이지별-증적)

[공통 검증 기록](../assets/integration_20261217_unassigned/README.md)

## Merge 후 contributor PR comment 계획

- 원 head `70448b3204df4a81154a4148799c620500008672`의 판정과 실제 확인 범위를 남깁니다.
- 병합한 [통합 PR #10440](https://github.com/edwardkim/rhwp/pull/10440)와 [제출 head CI](https://github.com/edwardkim/rhwp/actions/runs/49896522631)를 연결합니다.
- 위 대조에 사용한 같은 입력·쪽·출력의 비교와 오버레이를 병합 커밋의 고정 URL로 표시합니다.
- 지정 리뷰어의 Comment 리뷰가 남고 리뷰 요청이 해소됐는지 확인한 뒤 원 PR을 종료합니다.
