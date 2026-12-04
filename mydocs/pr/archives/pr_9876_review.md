# PR #9876 리뷰 — 바탕쪽 필드 반복 저장과 재열기 표시

## 최종 판정

**메인터너 보정 후 승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9876](https://github.com/edwardkim/rhwp/pull/9876) · `ArcSolver` |
| 원 head | `16e14b7a2179aeea59f473ffa8a0266aea9aca29` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9873 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `b092da51acb0a55b829d3a4d9feb501046982298` | `c3d21d960e436d12ea68802738658778fece53a4` |
| `16e14b7a2179aeea59f473ffa8a0266aea9aca29` | `85886fbfd9aa5f3c5a120035f0339097e7a89269` |

## 변경과 검토 범위

- 기본·마지막 쪽 바탕쪽의 두 모델 사본, 현재 쪽·전체 쪽 수와 파일 이름을 확인합니다.
- 원 PR에서 남은 재열기 뒤 번호 누락은 바탕쪽 레이아웃이 저장된 자동 번호 컨트롤을 치환하도록 보정했습니다.
## 메인터너 보정과 재검증

원 PR은 저장 사본에 자동 번호 컨트롤을 생성했습니다. 저장 직후에는 컨트롤이 남았지만,
바탕쪽 조판이 편집 중에 쓰는 마커만 치환하여 재열기 그림에서 현재 쪽과 전체 쪽 수가 누락됐습니다.
같은 시험이 보정 전 HWP 첫 쪽에서 `바탕쪽  /  보고서.hwp`를 관측했습니다.
보정 커밋 `ab77244498`은 바탕쪽의 일반 글을 조판할 때 기존 자동 번호 치환 함수를 적용합니다.

Native의 바탕쪽 필드 집중 시험은 6개가 통과했습니다. fresh WASM에서는 HWP·HWPX를 두 번
저장하고 다시 열어 `1/2`와 `2/2`, 파일 필드 텍스트를 확인했습니다. 공식 v0.9.0으로 저장한
HWP와 변환한 HWPX도 새 WASM에서 본문을 편집한 뒤 다시 저장해 같은 번호가 그려졌습니다.

본문과 겹치지 않게 만든 번호용 합성 견본은 각각 2쪽입니다. 데스크톱 한컴 2020
`11.0.0.9172`의 `Hancom PDF 1.3.0.550`로 인쇄했습니다. HWP·HWPX의
Native·fresh WASM 전체 8행을 비교해 모두 100.00%였습니다. 두 번째 쪽의
`바탕쪽 2/2`를 review와 overlay에서 직접 확인했습니다.

## 독립 Print 증적 · 바탕쪽의 현재 쪽과 전체 쪽 수

[HWP 입력](../../../samples/issue9873/master-number-hwp.hwp) · [HWP Print](../../../pdf/issue9873/master-number-hwp-2020.pdf) · [HWPX 입력](../../../samples/issue9873/master-number-hwpx.hwpx) · [HWPX Print](../../../pdf/issue9873/master-number-hwpx-2020.pdf)

[HWP Native TSV](../assets/integration_9146_20261205/9876/native/hwp/silhouette.tsv) · [HWP WASM TSV](../assets/integration_9146_20261205/9876/wasm/hwp/silhouette.tsv) · [HWPX Native TSV](../assets/integration_9146_20261205/9876/native/hwpx/silhouette.tsv) · [HWPX WASM TSV](../assets/integration_9146_20261205/9876/wasm/hwpx/silhouette.tsv)

[파일 이름까지 포함한 재열기 결과](../assets/integration_9146_20261205/9876/reopened-fields.json) · [독립 출력 영수증](../assets/integration_9146_20261205/additional-print-receipts.json)

### HWPX 2쪽

| 출력 | review | overlay |
| --- | --- | --- |
| Native Skia | ![Native review](../assets/integration_9146_20261205/9876/native/hwpx/review.png) | ![Native overlay](../assets/integration_9146_20261205/9876/native/hwpx/overlay.png) |
| fresh WASM | ![WASM review](../assets/integration_9146_20261205/9876/wasm/hwpx/review.png) | ![WASM overlay](../assets/integration_9146_20261205/9876/wasm/hwpx/overlay.png) |

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

[같은 쪽의 두 출력 review·overlay 목록](../assets/integration_9146_20261205/original-review-image-index.json)

| 검증 입력 및 쪽 | Native | fresh WASM |
| --- | ---: | ---: |
| 바탕쪽 번호 HWP · p1 | 100.00% | 100.00% |
| 바탕쪽 번호 HWP · p2 | 100.00% | 100.00% |
| 바탕쪽 번호 HWPX · p1 | 100.00% | 100.00% |
| 바탕쪽 번호 HWPX · p2 | 100.00% | 100.00% |
