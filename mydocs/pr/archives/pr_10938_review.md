# PR #10938 검토 — 표 뒤 마지막 빈 문단의 독립된 쪽 보존

## 최종 판정

**승인** — [통합 PR #10981](https://github.com/edwardkim/rhwp/pull/10981)에 반영한 범위다.

[8건 통합 검토](../assets/layout8-20261227/README.md)의 8번째 변경이다. [코드 후보 검사와 병합 조건](pr_10981_review.md)을 적용한다.

## 원본과 적용 순서

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/10938)에서 검토한 head는 `01334b7ea46c3be1ad7a5913d0641acfe5a87d52`이다. 기여자 변경을 충돌 없이 반영했다. 별도 선행 PR에 의존하지 않는다. [변경 비교](../assets/layout8-20261227/patches.tsv)와 누적 후보 `99e960f6ee2ebf8d3b2fd3f713925b3a9d2241c2`에서 적용 결과를 확인했다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 13 | `822ee5aac0514df362e8ec2c8ab5ed2939911bc6` | `41a69f828e9ce456b829a5dd70b1a5ec63a8edfe` |
| 14 | `01334b7ea46c3be1ad7a5913d0641acfe5a87d52` | `92978e74c862d496c90d5c4b9420998fc0c45f5b` |

## 동작과 반례

[문서 이슈 #329](https://github.com/planet6897/rhwp-issue-docs/issues/329)의 한컴 2024 인쇄본과 비교했다. 표 뒤 구역 마지막 빈 문단이 새 쪽의 첫 줄이라는 저장 정보를 쪽 마무리 단계에서 보존한다. 표시할 텍스트가 비어 있어도 유효한 저장 줄은 본문에 속한다.

회귀 검사에서 8쪽의 마지막 표 조각 한 개, 9쪽에 표가 없고 문단 52만 남는다는 점을 확인했다. 인쇄본과 같이 총 9쪽이고 마지막 쪽 번호가 보인다. 8쪽의 표 외곽과 다음 쪽에서 같은 표가 반복되지 않는지도 대조했다. 이 변경은 표 내부의 분할 단위나 병합 셀의 높이를 다시 계산하지 않는다.

[회귀 검사 코드](../../../tests/cases/table_final_blank_paragraph_page.rs) · [통합 검사 결과](../assets/layout8-20261227/README.md#코드-검사)

## 한컴 인쇄본과 대조

[입력과 원 제출 TSV](../assets/layout8-20261227/inputs.tsv) · [쪽별 수치와 PNG 해시](../assets/layout8-20261227/source-pages.tsv) · [공급 조건](../assets/layout8-20261227/tools.tsv) · [측정 기록](../assets/layout8-20261227/manifests.tsv)

| 문서 | 경로 | 대조 쪽 수 | 제출 최저 | 원 head 최저 | 후보 최저 | 제출값 미달 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| blank | native | 9 | 99.87% | [99.87%](../assets/layout8-20261227/raw/blank-native-head.tsv) | [99.87%](../assets/layout8-20261227/raw/blank-native-candidate.tsv) | 0 |
| blank | wasm | 9 | 99.87% | [99.87%](../assets/layout8-20261227/raw/blank-wasm-head.tsv) | [99.87%](../assets/layout8-20261227/raw/blank-wasm-candidate.tsv) | 1 |

두 경로 합계 18행에서 원 head와 후보를 같은 글꼴·인쇄 조건으로 다시 측정했다. PNG가 같은 행은 18개이고 원 head보다 점수가 낮아진 쪽은 없었다. 누락, 쪽수 불일치와 90% 미만은 없었다. 제출 수치보다 낮은 1행은 [쪽별 차이](../assets/layout8-20261227/drops.tsv)에서 제출값과 두 재측정값을 비교할 수 있다. [편람 HWPX Native 383쪽](../assets/layout8-20261227/handbook.tsv)에서도 제출값보다 낮은 쪽은 없었다.

[검토 이미지 7건의 픽셀 수치와 위치](../assets/layout8-20261227/panels.tsv) 중 대표 자료를 연결했다. 각 이미지는 왼쪽부터 후보, 한컴 인쇄본, 겹침 비교 순서다.

[blank native 8쪽](../assets/layout8-20261227/closing/blank-native-008.png) · [blank native 9쪽](../assets/layout8-20261227/closing/blank-native-009.png)

## 후속 확인

통합 PR 병합 뒤 원 PR에 반영 범위와 검증 결과를 알리고 종료 여부를 확인한다.
