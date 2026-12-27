# PR #10937 검토 — 표만 있는 줄의 저장 높이와 병합 셀

## 최종 판정

**승인** — [통합 PR #10981](https://github.com/edwardkim/rhwp/pull/10981)에 반영한 범위다.

[8건 통합 검토](../assets/layout8-20261227/README.md)의 7번째 변경이다. [코드 후보 검사와 병합 조건](pr_10981_review.md)을 적용한다.

## 원본과 적용 순서

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/10937)에서 검토한 head는 `1e74e2a6985b5ec28fcece9ffba7d85e1a04a6ab`이다. 겹친 `tests/fixtures/text_overlap_baseline.tsv`에서 #10921의 중첩 2건과 이 PR의 중첩 3건을 함께 보존했다. 별도 선행 PR에 의존하지 않는다. [변경 비교](../assets/layout8-20261227/patches.tsv)와 누적 후보 `99e960f6ee2ebf8d3b2fd3f713925b3a9d2241c2`에서 적용 결과를 확인했다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 11 | `1cb032fba0f8df65fd072986f2d76a169ca19675` | `1aeb48e1a74a5292bd782f13741ba5f16f811c83` |
| 12 | `1e74e2a6985b5ec28fcece9ffba7d85e1a04a6ab` | `a913feacebad0d39d39286837f8be51b3fe359f3` |

## 동작과 반례

[#10886](https://github.com/edwardkim/rhwp/issues/10886)의 물품검사 조서 2쪽에서 선언 높이는 25,080 HU다. 한글이 저장한 줄 높이 26,214 HU에서 바깥 여백 282 HU를 빼면 25,932 HU다. 96 DPI에서 약 345.8px이고 인쇄본은 345px이다.

`refresh_tac_heights_from_host_line`은 줄의 표 소속, 보이는 본문과 크기 보호 여부, 저장 줄의 유효성을 확인한다. 선언 높이를 제외하고 내용에서 독립적으로 계산한 행 합과 저장 줄의 높이가 1px 이내에서 일치할 때만 표 높이를 갱신한다. 이후 높이 측정과 배치가 같은 표의 행 높이를 소비한다. 2쪽 문단 7의 표·병합 셀과 내용의 포함 관계를 확인했다. 표의 분할 컷이나 이어받기 소유 규칙을 바꾸지 않는다.

휴먼명조가 한컴바탕으로 대체된 진단에서 2쪽이 Native 97.68%, WASM 97.60%였다. 인쇄본에 쓰인 휴먼명조 TTF를 양쪽에 공급해 가림 기호의 높이까지 맞췄다. 최종 결과는 두 경로 모두 1쪽 99.98%, 2쪽 100.00%다. 1쪽 제목의 줄 간격은 원본과 인쇄본에도 좁게 설정돼 있다.

[회귀 검사 코드](../../../tests/cases/issue_10886_tac_host_line_table_height.rs) · [통합 검사 결과](../assets/layout8-20261227/README.md#코드-검사)

## 한컴 인쇄본과 대조

[입력과 원 제출 TSV](../assets/layout8-20261227/inputs.tsv) · [쪽별 수치와 PNG 해시](../assets/layout8-20261227/source-pages.tsv) · [공급 조건](../assets/layout8-20261227/tools.tsv) · [측정 기록](../assets/layout8-20261227/manifests.tsv)

| 문서 | 경로 | 대조 쪽 수 | 제출 최저 | 원 head 최저 | 후보 최저 | 제출값 미달 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| tac | native | 2 | 99.98% | [99.98%](../assets/layout8-20261227/raw/tac-native-head.tsv) | [99.98%](../assets/layout8-20261227/raw/tac-native-candidate.tsv) | 0 |
| tac | wasm | 2 | 99.98% | [99.98%](../assets/layout8-20261227/raw/tac-wasm-head.tsv) | [99.98%](../assets/layout8-20261227/raw/tac-wasm-candidate.tsv) | 0 |

두 경로 합계 4행에서 원 head와 후보를 같은 글꼴·인쇄 조건으로 다시 측정했다. PNG가 같은 행은 4개이고 원 head보다 점수가 낮아진 쪽은 없었다. 누락, 쪽수 불일치와 90% 미만은 없었다.

[검토 이미지 4건의 픽셀 수치와 위치](../assets/layout8-20261227/panels.tsv) 중 대표 자료를 연결했다. 각 이미지는 왼쪽부터 후보, 한컴 인쇄본, 겹침 비교 순서다.

[tac native 1쪽](../assets/layout8-20261227/closing/tac-native-001.png) · [tac native 2쪽](../assets/layout8-20261227/closing/tac-native-002.png) · [tac wasm 2쪽](../assets/layout8-20261227/closing/tac-wasm-002.png)

## 후속 확인

통합 PR 병합 뒤 원 PR에 반영 범위와 검증 결과를 알리고 종료 여부를 확인한다.
