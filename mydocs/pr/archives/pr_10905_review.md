# PR #10905 검토 — 표지 다음 제목과 글 뒤로 놓인 꼬리말 그림

## 최종 판정

**승인** — [통합 PR #10981](https://github.com/edwardkim/rhwp/pull/10981)에 반영한 범위다.

[8건 통합 검토](../assets/layout8-20261227/README.md)의 2번째 변경이다. [코드 후보 검사와 병합 조건](pr_10981_review.md)을 적용한다.

## 원본과 적용 순서

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/10905)에서 검토한 head는 `41589a91a482be61368aa400439148def5297256`이다. 기여자 변경을 충돌 없이 반영했다. 별도 선행 PR에 의존하지 않는다. [변경 비교](../assets/layout8-20261227/patches.tsv)와 누적 후보 `99e960f6ee2ebf8d3b2fd3f713925b3a9d2241c2`에서 적용 결과를 확인했다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 2 | `b3cd0a0f15d5a44d7d8905f514ac8f1006dcf377` | `e0f17afda98ac566538fb976cd1f2d84bc16be34` |
| 3 | `41589a91a482be61368aa400439148def5297256` | `caaa0bed10dceb117bb6f0ce3bd42275636ad5a9` |

## 동작과 반례

[#10877](https://github.com/edwardkim/rhwp/issues/10877)과 [#10878](https://github.com/edwardkim/rhwp/issues/10878)을 함께 확인했다. 저장 줄의 세로 위치가 제목의 앞 간격으로 되감긴 경우 둘째 쪽에서 제목이 시작한다. 앞 간격이나 흐름 위치가 다르거나 되감김이 없으면 이 조건으로 쪽을 나누지 않는다.

꼬리말에서 글 뒤로 놓인 그림은 보이되 줄의 높이를 밀지 않는다. 자리 차지 그림은 기존처럼 높이에 반영한다. 회귀 6건과 한컴 인쇄본 5쪽에서 표지, 둘째 쪽 첫 제목과 4쪽 꼬리말 로고의 위치를 확인했다. 잔차는 대체 글꼴의 획과 그림 경계에 남는다.

원 head와 후보의 PNG 차이는 4·5쪽 꼬리말의 쪽 번호에 한정된다. 원 head는 6·7, 후보와 인쇄본은 7·8이다. 양쪽에서 4쪽 실루엣은 99.85%가 유지되고 5쪽은 Native 99.71%, WASM 99.85%에서 각각 100.00%로 올랐다. [출력 차이의 위치](../assets/layout8-20261227/output-changes.tsv)에서 그림과 쪽 번호를 분리했다.

[회귀 검사 코드](../../../tests/cases/issue_10877_cover_reset_footer_logo.rs) · [통합 검사 결과](../assets/layout8-20261227/README.md#코드-검사)

## 한컴 인쇄본과 대조

[입력과 원 제출 TSV](../assets/layout8-20261227/inputs.tsv) · [쪽별 수치와 PNG 해시](../assets/layout8-20261227/source-pages.tsv) · [공급 조건](../assets/layout8-20261227/tools.tsv) · [측정 기록](../assets/layout8-20261227/manifests.tsv)

| 문서 | 경로 | 대조 쪽 수 | 제출 최저 | 원 head 최저 | 후보 최저 | 제출값 미달 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| cover | native | 5 | 99.00% | [99.00%](../assets/layout8-20261227/raw/cover-native-head.tsv) | [99.00%](../assets/layout8-20261227/raw/cover-native-candidate.tsv) | 1 |
| cover | wasm | 5 | 99.94% | [99.85%](../assets/layout8-20261227/raw/cover-wasm-head.tsv) | [99.85%](../assets/layout8-20261227/raw/cover-wasm-candidate.tsv) | 1 |

두 경로 합계 10행에서 원 head와 후보를 같은 글꼴·인쇄 조건으로 다시 측정했다. PNG가 같은 행은 6개이고 원 head보다 점수가 낮아진 쪽은 없었다. 누락, 쪽수 불일치와 90% 미만은 없었다. 제출 수치보다 낮은 2행은 [쪽별 차이](../assets/layout8-20261227/drops.tsv)에서 제출값과 두 재측정값을 비교할 수 있다. [편람 HWPX Native 383쪽](../assets/layout8-20261227/handbook.tsv)에서도 제출값보다 낮은 쪽은 없었다.

[검토 이미지 10건의 픽셀 수치와 위치](../assets/layout8-20261227/panels.tsv) 중 대표 자료를 연결했다. 각 이미지는 왼쪽부터 후보, 한컴 인쇄본, 겹침 비교 순서다.

[cover native 1쪽](../assets/layout8-20261227/closing/cover-native-001.png) · [cover native 2쪽](../assets/layout8-20261227/closing/cover-native-002.png) · [cover native 4쪽](../assets/layout8-20261227/closing/cover-native-004.png) · [cover native 5쪽](../assets/layout8-20261227/closing/cover-native-005.png)

## 후속 확인

통합 PR 병합 뒤 원 PR에 반영 범위와 검증 결과를 알리고 종료 여부를 확인한다.
