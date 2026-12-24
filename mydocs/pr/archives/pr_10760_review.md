# PR #10760 검토 — 누름틀 값을 다시 채울 때 글자 모양과 끝 표지 보존

## 최종 판정

**승인**

[통합 PR #10777](pr_10777_review.md)의 [코드 CI](../assets/issues-oldest-batch33-20261224/code-ci.json)가 통과했다. 병합 전에 후행 커밋의 검사와 원 head를 다시 확인한다.

## 접수와 적용

[원 PR #10760](https://github.com/edwardkim/rhwp/pull/10760) · planet6897 · devel · 검토자 jangster77. 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`에 원 head `4889717f6f52cb5bb365f73de9898806382e8b33`의 커밋 4개를 순서대로 적용했다. 충돌은 없었고 각 트리는 사전 병합 시뮬레이션과 일치했다. [적용 SHA](../assets/issues-oldest-batch33-20261224/cherry-picks.json) · [입력 해시](../assets/issues-oldest-batch33-20261224/input-commit-manifest.json).

통합 검증 코드 `57f210ab5e83915fae3a3f1d4dd5198eded6a355`.

## 편집과 재열기

[문서 이슈 #1287](https://github.com/planet6897/rhwp-issue-docs/issues/1287)의 석방 통지서에서 같은 이름의 첫 날짜만 바꿨다. 기존 값을 그대로 넣거나 `검8`, `2026.12.24.`를 입력해도 기준판은 앞 공백을 값에 넣고 글자 모양을 12·5에서 6·12로 바꿨다. CLI `--verify`는 세 경우 모두 차이 1건, 종료 코드 3이었다.

후보는 지우기 전 첫 글자의 UTF-16 위치와 끝 표지의 글자 모양을 보존한다. 세 입력 모두 차이 0건, 종료 코드 0이고 두 번째 날짜의 값·글자 모양도 같았다. Native와 fresh WASM의 저장 내용이 일치했다. 재열기 후 SVG에서 날짜 11자 모두 빨간색을 확인했다. 실루엣은 색을 구분하지 않아 저장 XML의 `charPrIDRef`와 SVG를 함께 확인했다.

[저장 검사](../assets/issues-oldest-batch33-20261224/field-actual.json) · [회귀 검사](../../../tests/cases/field_value_slot_styles.rs) · [원문](../../../samples/docs1287/3066831.hwpx)

표 오른쪽이 본문을 1.83px 넘는 항목은 원본과 채운 문서 모두에서 기준판과 동일했다. [원본 검사](../assets/issues-oldest-batch33-20261224/3066831-layout-anomaly.json) · [저장본 검사](../assets/issues-oldest-batch33-20261224/3066831-filled-layout-anomaly.json). 편람 HWPX Native 383쪽은 제출 TSV와 바이트까지 일치했다. 최저값은 130쪽 99.97%다.

## 시각 검증

[samples/docs1287/3066831-filled.hwpx](../../../samples/docs1287/3066831-filled.hwpx)와 [한컴 2020 Print](../../../pdf/docs1287/3066831-filled-2020.pdf)의 전체 1쪽을 96 DPI에서 비교했다. Native Skia와 fresh WASM Canvas2D의 raw 실루엣은 2px 이웃 기준이다. 각 경로의 직접 판독과 자동 검출을 확인했다.

| 경로 | 제출값 | 동일 조건 원 head | 후보 | 픽셀 일치율 | 진단 지표 | 증적 |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| native | 99.93% | 99.87% | 99.87% | 97.78% | 38.29% | [Review](../assets/issues-oldest-batch33-20261224/10760/native/review-001.png) · [Overlay](../assets/issues-oldest-batch33-20261224/10760/native/overlay-001.png) · [원 TSV](../assets/issues-oldest-batch33-20261224/10760/native/original.tsv) · [후보 TSV](../assets/issues-oldest-batch33-20261224/10760/native/silhouette.tsv) |
| wasm | 100.00% | 99.88% | 99.88% | 97.73% | 39.50% | [Review](../assets/issues-oldest-batch33-20261224/10760/wasm/review-001.png) · [Overlay](../assets/issues-oldest-batch33-20261224/10760/wasm/overlay-001.png) · [원 TSV](../assets/issues-oldest-batch33-20261224/10760/wasm/original.tsv) · [후보 TSV](../assets/issues-oldest-batch33-20261224/10760/wasm/silhouette.tsv) |

[글꼴·출력 대조](../assets/issues-oldest-batch33-20261224/source-comparison.json) · [측정 정보](../assets/issues-oldest-batch33-20261224/visual-receipts.json) · [보호문서](../assets/issues-oldest-batch33-20261224/protected-validation.json) · [로컬 검사](../assets/issues-oldest-batch33-20261224/local-validation.json).

원 제출값보다 낮은 두 경로를 같은 Mac에서 원 head와 후보로 다시 측정했다. 같은 입력·PDF·글꼴 해시·출력 경로에서 PNG와 TSV가 각각 동일했다. 제출 환경의 파일별 글꼴 선택 기록이 없어 환경 간 수치 차이를 특정 글꼴에 귀속하지 않았다. 직접 판독에서 새 배치 결함은 없었다.

보호문서 48회 5,264쪽은 기준판과 후보의 TSV가 모두 동일했다. 전체 회귀 16,003건, Skia 통합 검사 220건, 새 샘플 보안 검사 6건이 통과했다.

## Merge 후 contributor PR comment 계획

병합 SHA와 원 head를 확인하고, 3066831-filled.hwpx 1쪽의 Native·fresh WASM review와 overlay 및 전쪽 TSV를 첫 Comment 리뷰에 게시한다. 검토한 동작과 남은 차이는 위 결과를 따른다. 리뷰 요청 해소와 원 PR 종료를 확인한다.
