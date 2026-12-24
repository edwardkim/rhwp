# PR #10766 검토 — fix(layout): 새 줄을 여는 글자처럼 취급한 표를 그 줄의 처음에 배치 (#10765)

## 최종 판정

**승인.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

줄을 여는 표가 앞 문장 끝에 붙지 않고 다음 줄에서 시작한다.


검토한 원 head `101129fa23cfa1a3da8fd0cbee54bb6c3c1b4297` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10766](https://github.com/edwardkim/rhwp/pull/10766) · turbobit · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `101129fa23cfa1a3da8fd0cbee54bb6c3c1b4297`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `1be035cba080469857c40fa59499a6e7ffcf0f2a` | `855a45264c3f40b2b915e20aa8ba5815acfd7585` |
| `101129fa23cfa1a3da8fd0cbee54bb6c3c1b4297` | `51a1b4b23183a4ef8e3ccb81d84a2c2e0f46564d` |


통합 순서 2번째로 고유 커밋 26개 중 5~6번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 5건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51557241201)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

글 끝과 글 중간에서 표가 다음 줄을 열 때 첫 글자의 위치를 확인한다. 편집 직후와 HWP·HWPX 재열기를 비교한다.

## 검증 결과

재현용 HWPX의 표 이동 후 조판과 재열기를 확인했다. 통합 후보 Native·WASM 1쪽은 모두 100.00%였다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

## 시각 대조

96dpi, 인쇄 프로필, 2px 이웃 raw 실루엣을 소수 둘째 자리까지 비교했다. 기준판에 추가 쪽이 있으면 PDF에 대응하는 쪽을 비교하고 추가 쪽 수를 별도 기록했다.

| 문서 | 경로 | 기준 → 후보 쪽수 | 기준 → 후보 최저 | 제출본 | 원 head 재실행 | 기준 TSV | 후보 TSV | 대표 이미지 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tail-inline-table | native | 1 → 1 | 59.03 → 100.00% | [tail-inline-table-native-silhouette.tsv](../../../mydocs/pr/assets/tail-inline-table/tail-inline-table-native-silhouette.tsv) | — | [base](../assets/oldest-batch34-20261225/10766/native/tail-inline-table/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10766/native/tail-inline-table/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10766/native/tail-inline-table/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10766/native/tail-inline-table/review_001.png) |
| tail-inline-table | wasm | 1 → 1 | 59.03 → 100.00% | [tail-inline-table-wasm-silhouette.tsv](../../../mydocs/pr/assets/tail-inline-table/tail-inline-table-wasm-silhouette.tsv) | — | [base](../assets/oldest-batch34-20261225/10766/wasm/tail-inline-table/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10766/wasm/tail-inline-table/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10766/wasm/tail-inline-table/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10766/wasm/tail-inline-table/review_001.png) |

입력 및 인쇄본의 경로·SHA-256·출력 도구와 검토 커밋은 [입력 확인](../assets/oldest-batch34-20261225/inputs.json)에, 경로별 글꼴 공급 목록의 해시와 쪽별 PNG 해시는 [전쪽 비교](../assets/oldest-batch34-20261225/page-comparison.json)에 기록했다.
- [tail-inline-table.hwpx](../../../samples/tail-inline-table/tail-inline-table.hwpx) · [tail-inline-table-2024.pdf](../../../pdf/tail-inline-table/tail-inline-table-2024.pdf) · Hwp 2024 13.0.0.4225 · Hancom PDF 1.3.0.550 · 조판 2024


## 조판 원칙 준수 검토

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증 | 충족 | 통합 후보에서 전체 회귀, Native Skia와 호스트 WASM 빌드를 확인했다. 일반 Open PR을 사용한다. |
| 선행 분석 | 충족 | 기존 #9177의 저장 줄 위치와 #4370의 용지 경계 보호를 확인했다. 글 끝 표의 원래 입력을 한컴 2024와 비교했다. |
| 구현 근거와 일반성 | 충족 | 저장 줄의 첫 개체가 표일 때만 앞 줄의 가로 진행을 끊고 들여쓰기와 표 여백을 적용한다. |
| 측정과 배치 | 충족 | 저장 줄의 소유자를 읽고 같은 줄의 뒤 표와 후속 글자는 진행을 이어간다. |
| 리베이스로 들어온 PR | 비해당 | 최신 devel에서 원 커밋을 순서대로 적용했다. 별도 리베이스는 없었다. |
| 최종 출력 | 충족 | 위 전쪽 비교는 Native와 fresh WASM을 개별 실행했다. 글꼴 공급 해시와 PNG를 확인했다. |
| 분할과 이어받기 | 비해당 | 해당 변경은 한 문단 안의 가로 배치다. |
| 줄 소속과 점유 높이 | 충족 | 저장 줄의 소유자를 읽고 같은 줄의 뒤 표와 후속 글자는 진행을 이어간다. |
| 사례와 독립성 | 충족 | 줄 시작, 여백, 다음 표, 한 줄에 함께 맞는 글과 표를 편집·저장·재열기로 확인했다. |
| 기준값 변경 | 비해당 | 이 원 PR의 대상 문서에서 기존 허용치를 수정하지 않았다. |
| 회귀 선행 조건 | 충족 | 한컴 인쇄와 두 경로에서 대상 쪽은 모두 98% 이상이다. [관계와 경계 검사](../../../tests/cases/issue_10765_tail_inline_table_starts_its_row.rs) 6건을 실행했다. |
| 확대 판독 | 충족 | 표의 시작과 마지막 줄, 글자 획과 바깥 경계를 양쪽 출력에서 확인했다. 아래 대표 쪽별 판독에 차이를 기록했다. |
| 주장과 검증 범위 | 충족 | 실제 문서와 합성 입력, 원 head와 보정 결과는 위 표와 검증 기록에 분리해 표시했다. |

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 아래의 대표 쪽을 원 PR의 검토 결과와 함께 게시한다. 통합 후보 1개를 두 경로에서 비교했다. 위치와 남은 차이는 [대표 쪽별 판독](../assets/oldest-batch34-20261225/representative-pages.json)에서 확인했다. 수치는 자동 비교의 보조값이다.

| 입력 | 쪽 | 출력 | raw | pixel match | visual accuracy proxy | 검토 | 오버레이 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tail-inline-table | 1 | native | 100.00% | 95.65% | 13.45% | [review](../assets/oldest-batch34-20261225/10766/native/tail-inline-table/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10766/native/tail-inline-table/overlay_001.png) |
| tail-inline-table | 1 | wasm | 100.00% | 95.66% | 13.45% | [review](../assets/oldest-batch34-20261225/10766/wasm/tail-inline-table/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10766/wasm/tail-inline-table/overlay_001.png) |

각 이미지의 경로를 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch34-20261225/<상대경로>`에 연결한다. 응답과 SHA-256을 대조한 뒤 원 PR에 전쪽 TSV와 함께 게시한다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
