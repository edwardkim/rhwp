# PR #10778 검토 — fix(layout): 저장 줄 없는 칸의 TAC 그림·도형 높이, 줄바꿈 leading 및 분할 표 배치 정합 (#10774)

## 최종 판정

**메인터너 보정 후 수용 가능.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

저장 줄이 없는 칸의 인라인 그림과 뒤 문장을 한컴 2024 인쇄본과 대조했다.


검토한 원 head `6cc55e5521fce827d763176ca2f716eccc6fc3b4` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10778](https://github.com/edwardkim/rhwp/pull/10778) · taemmini · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `6cc55e5521fce827d763176ca2f716eccc6fc3b4`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `90f5504e4c7dc882f87aa9ec551ad1f903229c8a` | `ddbe5f41c44fe2e5c642cd1fc13ccdbf2b3b74f4` |
| `6cc55e5521fce827d763176ca2f716eccc6fc3b4` | `64b8a95918bbbee3605a1a29e3478db07351bd17` |

GitHub의 작성자 분류는 FIRST_TIME_CONTRIBUTOR지만 [#10655 검토 기록](pr_10655_review.md)에서 이전 기여를 확인했다. 원 head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51607752713)는 실행 승인 요청 상태였다. 통합 후보의 로컬 검사와 통합 CI에서 확인한다.


통합 순서 10번째로 고유 커밋 26개 중 25~26번을 충돌 없이 적용했다. 원 head의 워크플로 5건은 실행 승인 대기 상태였다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51607752438)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

저장 줄이 없는 칸에서 그림·도형의 높이와 다음 줄의 간격, 분할된 표의 배치를 재검증한다.

## 검증 결과

제출한 2022 인쇄본과 별도로 원본 HWPX를 한컴 2024로 다시 인쇄해 `a4fca1a19a`에서 기준 자료를 보완했다. 통합 후보 Native·WASM 1쪽은 모두 100.00%였다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

## 시각 대조

96dpi, 인쇄 프로필, 2px 이웃 raw 실루엣을 소수 둘째 자리까지 비교했다. 기준판에 추가 쪽이 있으면 PDF에 대응하는 쪽을 비교하고 추가 쪽 수를 별도 기록했다.

| 문서 | 경로 | 기준 → 후보 쪽수 | 기준 → 후보 최저 | 제출본 | 원 head 재실행 | 기준 TSV | 후보 TSV | 대표 이미지 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| nested_tac_picture_followed_by_text | native | 1 → 1 | 50.94 → 100.00% | [issue10774_silhouette.tsv](../../../mydocs/pr/assets/issue_10774/native/issue10774_silhouette.tsv) | — | [base](../assets/oldest-batch34-20261225/10778/native/nested_tac_picture_followed_by_text/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10778/native/nested_tac_picture_followed_by_text/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10778/native/nested_tac_picture_followed_by_text/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10778/native/nested_tac_picture_followed_by_text/review_001.png) |
| nested_tac_picture_followed_by_text | wasm | 1 → 1 | 50.91 → 100.00% | [issue10774_silhouette.tsv](../../../mydocs/pr/assets/issue_10774/wasm/issue10774_silhouette.tsv) | — | [base](../assets/oldest-batch34-20261225/10778/wasm/nested_tac_picture_followed_by_text/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10778/wasm/nested_tac_picture_followed_by_text/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10778/wasm/nested_tac_picture_followed_by_text/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10778/wasm/nested_tac_picture_followed_by_text/review_001.png) |

입력 및 인쇄본의 경로·SHA-256·출력 도구와 검토 커밋은 [입력 확인](../assets/oldest-batch34-20261225/inputs.json)에, 경로별 글꼴 공급 목록의 해시와 쪽별 PNG 해시는 [전쪽 비교](../assets/oldest-batch34-20261225/page-comparison.json)에 기록했다.
- [nested_tac_picture_followed_by_text.hwpx](../../../samples/issue10774/nested_tac_picture_followed_by_text.hwpx) · [nested_tac_picture_followed_by_text-hwpx-2024.pdf](../../../pdf/issue10774/nested_tac_picture_followed_by_text-hwpx-2024.pdf) · Hwp 2024 13.0.0.4225 · Hancom PDF 1.3.0.550 · 조판 2024

편람 Native 383쪽을 보호문서의 HWP·HWPX 결과와 대조했다. 258쪽은 제출 99.99%에서 100.00%로 올라갔고 나머지 382쪽은 같았다. 기여자 공통 견본 4건의 양쪽 경로도 대조했다.

원 제출의 2022 인쇄본은 참고로 남겼다. `a4fca1a19a`에 새 인쇄 기준과 원본·PDF 해시를 기록했다. 같은 원본을 한컴 2024에서 인쇄해 Native와 fresh WASM에 같은 PDF를 적용했다.

[한컴 2024 인쇄 요청과 기준 확인](../../working/task_m100_10737_stage1.md#10778-대조-자료)


## 조판 원칙 준수 검토

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증 | 충족 | 통합 후보에서 전체 회귀, Native Skia와 호스트 WASM 빌드를 확인했다. 일반 Open PR을 사용한다. |
| 선행 분석 | 충족 | 저장 줄이 없는 중첩 표에서 그림 높이와 후속 문단의 겹침을 원본 HWPX의 한컴 2024 인쇄와 비교했다. |
| 구현 근거와 일반성 | 충족 | 칸별 개체 높이와 줄간격은 공통 계산을 사용한다. 마지막 줄과 개체 사이의 간격을 분리한다. |
| 측정과 배치 | 충족 | 같은 줄의 그림은 최대 높이로, 감긴 그림은 줄별 높이와 간격으로 계산한다. 저장 줄이 없는 경우와 저장·재열기 경로를 비교했다. |
| 리베이스로 들어온 PR | 비해당 | 최신 devel에서 원 커밋을 순서대로 적용했다. 별도 리베이스는 없었다. |
| 최종 출력 | 충족 | 위 전쪽 비교는 Native와 fresh WASM을 개별 실행했다. 글꼴 공급 해시와 PNG를 확인했다. |
| 분할과 이어받기 | 충족 | 합성 분할 표에서 쪽별 내용과 다음 문단의 소유, 높이와 순서를 확인했다. 원본은 한 쪽이다. |
| 줄 소속과 점유 높이 | 충족 | 같은 줄의 그림은 최대 높이로, 감긴 그림은 줄별 높이와 간격으로 계산한다. 저장 줄이 없는 경우와 저장·재열기 경로를 비교했다. |
| 사례와 독립성 | 충족 | 원본의 세 표와 합성 변형을 분리했다. HWPX·HWP 두 번 저장과 같은 줄, 음수 간격, 혼합 도형, 분할을 확인했다. |
| 기준값 변경 | 비해당 | 이 원 PR의 대상 문서에서 기존 허용치를 수정하지 않았다. |
| 회귀 선행 조건 | 충족 | 한컴 인쇄와 두 경로에서 대상 쪽은 모두 98% 이상이다. [관계와 경계 검사](../../../tests/cases/issue_10774_nested_cell_tac_picture_height.rs) 2건을 실행했다. |
| 확대 판독 | 충족 | 표의 시작과 마지막 줄, 글자 획과 바깥 경계를 양쪽 출력에서 확인했다. 아래 대표 쪽별 판독에 차이를 기록했다. |
| 주장과 검증 범위 | 충족 | 실제 문서와 합성 입력, 원 head와 보정 결과는 위 표와 검증 기록에 분리해 표시했다. |

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 아래의 대표 쪽을 원 PR의 검토 결과와 함께 게시한다. 통합 후보 1개를 두 경로에서 비교했다. 위치와 남은 차이는 [대표 쪽별 판독](../assets/oldest-batch34-20261225/representative-pages.json)에서 확인했다. 수치는 자동 비교의 보조값이다.

| 입력 | 쪽 | 출력 | raw | pixel match | visual accuracy proxy | 검토 | 오버레이 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| nested_tac_picture_followed_by_text | 1 | native | 100.00% | 96.49% | 48.34% | [review](../assets/oldest-batch34-20261225/10778/native/nested_tac_picture_followed_by_text/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10778/native/nested_tac_picture_followed_by_text/overlay_001.png) |
| nested_tac_picture_followed_by_text | 1 | wasm | 100.00% | 96.45% | 47.66% | [review](../assets/oldest-batch34-20261225/10778/wasm/nested_tac_picture_followed_by_text/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10778/wasm/nested_tac_picture_followed_by_text/overlay_001.png) |

각 이미지의 경로를 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch34-20261225/<상대경로>`에 연결한다. 응답과 SHA-256을 대조한 뒤 원 PR에 전쪽 TSV와 함께 게시한다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
