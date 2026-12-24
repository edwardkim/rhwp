# PR #10769 검토 — fix(layout): 글자처럼 취급한 표가 있는 문단의 모든 줄에 문단 정렬 적용 (#10768)

## 최종 판정

**승인.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

표 앞뒤의 정렬과 시작 줄이 한컴 인쇄와 일치했다.


검토한 원 head `f78a4a878313cb0a94db9fda66630b3aed957be4` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10769](https://github.com/edwardkim/rhwp/pull/10769) · turbobit · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `f78a4a878313cb0a94db9fda66630b3aed957be4`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `ca64e5459c17f1879c52c3e52e05f94faff4d318` | `ef8856e989f4469c5a75e5c37941c9735eee8d23` |
| `f78a4a878313cb0a94db9fda66630b3aed957be4` | `70f07a45c484163ca35852c3e80dc5ca3a51482b` |

선행 #10766의 두 커밋은 앞서 적용한 뒤 #10769에서 중복 적용을 생략했다.


선행 #10766을 먼저 적용했다. 통합 순서 4번째로 고유 커밋 26개 중 10~11번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 5건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51567740857)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

표 앞과 뒤의 각 줄에 문단 정렬이 반영되는지 확인한다. #10766의 줄 시작 위치를 같이 확인한다.

## 검증 결과

정렬 적용 후 표와 글을 다시 열고 표 시작 위치를 확인했다. 통합 후보 Native·WASM 1쪽은 모두 100.00%였다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

## 시각 대조

96dpi, 인쇄 프로필, 2px 이웃 raw 실루엣을 소수 둘째 자리까지 비교했다. 기준판에 추가 쪽이 있으면 PDF에 대응하는 쪽을 비교하고 추가 쪽 수를 별도 기록했다.

| 문서 | 경로 | 기준 → 후보 쪽수 | 기준 → 후보 최저 | 제출본 | 원 head 재실행 | 기준 TSV | 후보 TSV | 대표 이미지 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| aligned-inline-table | native | 1 → 1 | 67.79 → 100.00% | [aligned-inline-table-native-silhouette.tsv](../../../mydocs/pr/assets/aligned-inline-table/aligned-inline-table-native-silhouette.tsv) | — | [base](../assets/oldest-batch34-20261225/10769/native/aligned-inline-table/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10769/native/aligned-inline-table/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10769/native/aligned-inline-table/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10769/native/aligned-inline-table/review_001.png) |
| aligned-inline-table | wasm | 1 → 1 | 67.78 → 100.00% | [aligned-inline-table-wasm-silhouette.tsv](../../../mydocs/pr/assets/aligned-inline-table/aligned-inline-table-wasm-silhouette.tsv) | — | [base](../assets/oldest-batch34-20261225/10769/wasm/aligned-inline-table/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10769/wasm/aligned-inline-table/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10769/wasm/aligned-inline-table/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10769/wasm/aligned-inline-table/review_001.png) |

입력 및 인쇄본의 경로·SHA-256·출력 도구와 검토 커밋은 [입력 확인](../assets/oldest-batch34-20261225/inputs.json)에, 경로별 글꼴 공급 목록의 해시와 쪽별 PNG 해시는 [전쪽 비교](../assets/oldest-batch34-20261225/page-comparison.json)에 기록했다.
- [aligned-inline-table.hwpx](../../../samples/aligned-inline-table/aligned-inline-table.hwpx) · [aligned-inline-table-2024.pdf](../../../pdf/aligned-inline-table/aligned-inline-table-2024.pdf) · Hwp 2024 13.0.0.4225 · Hancom PDF 1.3.0.550 · 조판 2024


## 조판 원칙 준수 검토

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증 | 충족 | 통합 후보에서 전체 회귀, Native Skia와 호스트 WASM 빌드를 확인했다. 일반 Open PR을 사용한다. |
| 선행 분석 | 충족 | 선행 #10766을 한 번만 적용했다. 한컴 2024 인쇄본의 본문 폭과 표 앞뒤 정렬을 확인했다. |
| 구현 근거와 일반성 | 충족 | 표와 글자가 함께 놓인 줄에서 글자·표·바깥 여백의 폭을 함께 써서 정렬을 구한다. |
| 측정과 배치 | 충족 | 같은 저장 줄의 합산 폭을 쓰며 행마다 별도의 여백을 계산한다. 왼쪽 정렬과 양쪽 정렬은 기존 줄 시작을 유지한다. |
| 리베이스로 들어온 PR | 비해당 | 최신 devel에서 원 커밋을 순서대로 적용했다. 별도 리베이스는 없었다. |
| 최종 출력 | 충족 | 위 전쪽 비교는 Native와 fresh WASM을 개별 실행했다. 글꼴 공급 해시와 PNG를 확인했다. |
| 분할과 이어받기 | 비해당 | 쪽 분할이나 이월을 바꾸지 않았다. |
| 줄 소속과 점유 높이 | 충족 | 같은 저장 줄의 합산 폭을 쓰며 행마다 별도의 여백을 계산한다. 왼쪽 정렬과 양쪽 정렬은 기존 줄 시작을 유지한다. |
| 사례와 독립성 | 충족 | 문단 첫 줄, 다음 줄, 글과 표가 섞인 줄, 내어쓰기와 각주 번호를 합성 입력에서 점검했다. |
| 기준값 변경 | 비해당 | 이 원 PR의 대상 문서에서 기존 허용치를 수정하지 않았다. |
| 회귀 선행 조건 | 충족 | 한컴 인쇄와 두 경로에서 대상 쪽은 모두 98% 이상이다. [관계와 경계 검사](../../../tests/cases/issue_10768_aligned_inline_table_rows.rs) 6건을 실행했다. |
| 확대 판독 | 충족 | 표의 시작과 마지막 줄, 글자 획과 바깥 경계를 양쪽 출력에서 확인했다. 아래 대표 쪽별 판독에 차이를 기록했다. |
| 주장과 검증 범위 | 충족 | 실제 문서와 합성 입력, 원 head와 보정 결과는 위 표와 검증 기록에 분리해 표시했다. |

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 아래의 대표 쪽을 원 PR의 검토 결과와 함께 게시한다. 통합 후보 1개를 두 경로에서 비교했다. 위치와 남은 차이는 [대표 쪽별 판독](../assets/oldest-batch34-20261225/representative-pages.json)에서 확인했다. 수치는 자동 비교의 보조값이다.

| 입력 | 쪽 | 출력 | raw | pixel match | visual accuracy proxy | 검토 | 오버레이 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| aligned-inline-table | 1 | native | 100.00% | 95.28% | 15.39% | [review](../assets/oldest-batch34-20261225/10769/native/aligned-inline-table/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10769/native/aligned-inline-table/overlay_001.png) |
| aligned-inline-table | 1 | wasm | 100.00% | 95.28% | 15.43% | [review](../assets/oldest-batch34-20261225/10769/wasm/aligned-inline-table/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10769/wasm/aligned-inline-table/overlay_001.png) |

각 이미지의 경로를 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch34-20261225/<상대경로>`에 연결한다. 응답과 SHA-256을 대조한 뒤 원 PR에 전쪽 TSV와 함께 게시한다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
