# PR #10763 검토 — 글자처럼 취급한 표 옆의 글이 본문 폭을 넘는 문제

## 최종 판정

**승인**

[통합 PR #10777](pr_10777_review.md)의 [코드 CI](../assets/issues-oldest-batch33-20261224/code-ci.json)가 통과했다. 병합 전에 후행 커밋의 검사와 원 head를 다시 확인한다.

## 접수와 적용

[원 PR #10763](https://github.com/edwardkim/rhwp/pull/10763) · turbobit · devel · 검토자 jangster77. 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`에 원 head `2a1f0a57afa3193b6a17b674d6488f98ff1893b7`의 커밋 2개를 순서대로 적용했다. 충돌은 없었고 각 트리는 사전 병합 시뮬레이션과 일치했다. [적용 SHA](../assets/issues-oldest-batch33-20261224/cherry-picks.json) · [입력 해시](../assets/issues-oldest-batch33-20261224/input-commit-manifest.json).

통합 검증 코드 `57f210ab5e83915fae3a3f1d4dd5198eded6a355`.

## 편집과 재열기

[이슈 #10754](https://github.com/edwardkim/rhwp/issues/10754)의 재현 코드로 기준판과 배포판 0.9.3 모두 표 옆 글의 끝이 1123.1px까지 나가는 것을 확인했다. 후보는 표와 글이 함께 줄 폭을 넘는 편집 문단만 표 폭을 포함해 다시 나눈다. 영문·숫자 낱말이 표 옆에 다 들어가지 않으면 다음 줄에서 시작한다.

편집 직후와 HWP·HWPX 재열기 결과 모두 678.4·680.3·680.3·518.9px였다. 본문 폭의 93%, 80%, 50%인 표의 첫 줄은 공백을 제외하고 2·7·19자를 담았다. 8개 문단과 7개 저장 순서의 56개 조합에서 글의 위치와 내용이 유지됐다. 0.9.3 저장본은 열기만 하면 기존 배치를 유지했고 글자를 덧붙이자 줄이 다시 나뉘었다. 두 저장 형식을 서로 바꿔 열어도 배치가 같았다.

[반복 저장](../assets/issues-oldest-batch33-20261224/table-roundtrips.json) · [이전 버전](../assets/issues-oldest-batch33-20261224/table-legacy.json) · [회귀 검사](../../../tests/cases/issue_10754_inline_table_shares_row_width.rs)

한컴 인쇄본과 비교하면 표 중앙에 놓인 줄과 영문 줄의 글자 간격에 차이가 남는다. 수정 전 문서의 저장된 줄을 열 때나 표가 문단 맨 끝에 놓일 때의 별도 배치 문제는 이번 수정 범위 밖이다. [배치 검사](../assets/issues-oldest-batch33-20261224/inline-table-row-width-layout-anomaly.json).

## 시각 검증

[samples/inline-table-row-width/inline-table-row-width.hwpx](../../../samples/inline-table-row-width/inline-table-row-width.hwpx)와 [한컴 2024 Print](../../../pdf/inline-table-row-width/inline-table-row-width-2024.pdf)의 전체 1쪽을 96 DPI에서 비교했다. Native Skia와 fresh WASM Canvas2D의 raw 실루엣은 2px 이웃 기준이다. 각 경로의 직접 판독과 자동 검출을 확인했다.

| 경로 | 제출값 | 동일 조건 원 head | 후보 | 픽셀 일치율 | 진단 지표 | 증적 |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| native | 98.96% | 98.88% | 98.88% | 96.63% | 37.40% | [Review](../assets/issues-oldest-batch33-20261224/10763/native/review-001.png) · [Overlay](../assets/issues-oldest-batch33-20261224/10763/native/overlay-001.png) · [원 TSV](../assets/issues-oldest-batch33-20261224/10763/native/original.tsv) · [후보 TSV](../assets/issues-oldest-batch33-20261224/10763/native/silhouette.tsv) |
| wasm | 98.99% | 98.88% | 98.88% | 96.63% | 37.38% | [Review](../assets/issues-oldest-batch33-20261224/10763/wasm/review-001.png) · [Overlay](../assets/issues-oldest-batch33-20261224/10763/wasm/overlay-001.png) · [원 TSV](../assets/issues-oldest-batch33-20261224/10763/wasm/original.tsv) · [후보 TSV](../assets/issues-oldest-batch33-20261224/10763/wasm/silhouette.tsv) |

[글꼴·출력 대조](../assets/issues-oldest-batch33-20261224/source-comparison.json) · [측정 정보](../assets/issues-oldest-batch33-20261224/visual-receipts.json) · [보호문서](../assets/issues-oldest-batch33-20261224/protected-validation.json) · [로컬 검사](../assets/issues-oldest-batch33-20261224/local-validation.json).

원 제출값보다 낮은 두 경로를 같은 Mac에서 원 head와 후보로 다시 측정했다. 같은 입력·PDF·글꼴 해시·출력 경로에서 PNG와 TSV가 각각 동일했다. 제출 환경의 파일별 글꼴 선택 기록이 없어 환경 간 수치 차이를 특정 글꼴에 귀속하지 않았다. 직접 판독에서 새 배치 결함은 없었다.

보호문서 48회 5,264쪽은 기준판과 후보의 TSV가 모두 동일했다. 전체 회귀 16,003건, Skia 통합 검사 220건, 새 샘플 보안 검사 6건이 통과했다.

## Merge 후 contributor PR comment 계획

병합 SHA와 원 head를 확인하고, inline-table-row-width.hwpx 1쪽의 Native·fresh WASM review와 overlay 및 전쪽 TSV를 첫 Comment 리뷰에 게시한다. 검토한 동작과 남은 차이는 위 결과를 따른다. 리뷰 요청 해소와 원 PR 종료를 확인한다.
