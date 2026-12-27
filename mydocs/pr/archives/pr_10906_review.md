# PR #10906 검토 — 한 쪽을 채운 그림과 뒤 문단의 쪽 소속

## 최종 판정

**승인** — [통합 PR #10981](https://github.com/edwardkim/rhwp/pull/10981)에 반영한 범위다.

[8건 통합 검토](../assets/layout8-20261227/README.md)의 3번째 변경이다. [코드 후보 검사와 병합 조건](pr_10981_review.md)을 적용한다.

## 원본과 적용 순서

[planet6897의 원 PR](https://github.com/edwardkim/rhwp/pull/10906)에서 검토한 head는 `f2e101c3b3622b4dd702b68b650cbad743fece19`이다. 기여자 변경을 충돌 없이 반영했다. 별도 선행 PR에 의존하지 않는다. [변경 비교](../assets/layout8-20261227/patches.tsv)와 누적 후보 `99e960f6ee2ebf8d3b2fd3f713925b3a9d2241c2`에서 적용 결과를 확인했다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 4 | `a64937870af52fd58e08d25e02e2d15410f81c6d` | `46c65b2ba0120a4616580f88a506429118e60069` |
| 5 | `f2e101c3b3622b4dd702b68b650cbad743fece19` | `9d5a9fc2c698ba01ad3f6c3d7de220487c4d971a` |

## 동작과 반례

[문서 이슈 #1168](https://github.com/planet6897/rhwp-issue-docs/issues/1168)의 고용 동향 원본을 확인했다. 한 쪽을 차지한 그림 뒤의 저장 줄이 쪽 위에서 다시 시작한다. 5쪽은 그림 전용이고 6쪽에는 제목과 첫 본문이 순서대로 놓인다. 7쪽 첫 내용, 8쪽 그래프 제목과 쪽 번호의 연속성도 검사했다. 저장 줄이 그림을 담은 줄 아래에 있으면 같은 근거로 쪽을 나누지 않는다.

두 회귀가 통과했다. 33쪽 전체를 독립 한컴 인쇄본에 대조했다. HFT 변환 글꼴을 함께 공급해 26쪽 차례의 제목과 쪽 번호를 확인했다. 그래프 속 작은 글자와 눈금에는 글꼴 차이가 남는다.

19쪽의 차이는 오른쪽 정렬 칸의 가로선 기호 네 곳이다. 원 head보다 새 기준판에 먼저 들어간 [#10832](pr_10832_review.md)의 끝 전각 공백 처리와 일치한다. 두 행에서 기호의 가로 위치가 각각 456.6에서 471.3px, 673.9에서 688.6px로 옮겨 인쇄본과 맞는다. 양쪽의 원 head 99.85%가 후보에서 99.99%로 올랐다. [출력 차이의 위치](../assets/layout8-20261227/output-changes.tsv)

[회귀 검사 코드](../../../tests/cases/docs1168_page_after_fullpage_topbottom_picture.rs) · [통합 검사 결과](../assets/layout8-20261227/README.md#코드-검사)

## 한컴 인쇄본과 대조

[입력과 원 제출 TSV](../assets/layout8-20261227/inputs.tsv) · [쪽별 수치와 PNG 해시](../assets/layout8-20261227/source-pages.tsv) · [공급 조건](../assets/layout8-20261227/tools.tsv) · [측정 기록](../assets/layout8-20261227/manifests.tsv)

| 문서 | 경로 | 대조 쪽 수 | 제출 최저 | 원 head 최저 | 후보 최저 | 제출값 미달 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| float | native | 33 | 98.32% | [99.27%](../assets/layout8-20261227/raw/float-native-head.tsv) | [99.27%](../assets/layout8-20261227/raw/float-native-candidate.tsv) | 2 |
| float | wasm | 33 | 99.28% | [99.28%](../assets/layout8-20261227/raw/float-wasm-head.tsv) | [99.28%](../assets/layout8-20261227/raw/float-wasm-candidate.tsv) | 2 |

두 경로 합계 66행에서 원 head와 후보를 같은 글꼴·인쇄 조건으로 다시 측정했다. PNG가 같은 행은 64개이고 원 head보다 점수가 낮아진 쪽은 없었다. 누락, 쪽수 불일치와 90% 미만은 없었다. 제출 수치보다 낮은 4행은 [쪽별 차이](../assets/layout8-20261227/drops.tsv)에서 제출값과 두 재측정값을 비교할 수 있다. [편람 HWPX Native 383쪽](../assets/layout8-20261227/handbook.tsv)에서도 제출값보다 낮은 쪽은 없었다.

[검토 이미지 22건의 픽셀 수치와 위치](../assets/layout8-20261227/panels.tsv) 중 대표 자료를 연결했다. 각 이미지는 왼쪽부터 후보, 한컴 인쇄본, 겹침 비교 순서다.

[float native 5쪽](../assets/layout8-20261227/closing/float-native-005.png) · [float native 6쪽](../assets/layout8-20261227/closing/float-native-006.png) · [float native 7쪽](../assets/layout8-20261227/closing/float-native-007.png) · [float native 19쪽](../assets/layout8-20261227/closing/float-native-019.png)

## 후속 확인

통합 PR 병합 뒤 원 PR에 반영 범위와 검증 결과를 알리고 종료 여부를 확인한다.
