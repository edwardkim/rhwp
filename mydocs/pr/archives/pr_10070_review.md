# PR #10070 검토 — 수준 코드가 아닌 ^ 앞의 번호 형식 출력

[원 PR #10070](https://github.com/edwardkim/rhwp/pull/10070) · planet6897

- 원 head `d5a497d5d818800538816a5794a5d1291cc3bdc1`
- 통합 기준 `f84501f32706473f7cdf9535fe9783792d3d1039`
- 체리픽 `295005ff2c296e99041d47472afd502a5e188bf3`, `5cca79612aba432d53f8910f907c1f00e153ebce`, `e0b3d2ca3fc1c7b410dfde7ca38fd34d7dd8f872`, `736b36f7c98666da86e87d4217bdc914ba3dbab4`

## 최종 판정

**승인**

## 주장과 검증

- 번호 형식에서 제어 표지 ^는 소비하고, 수준 코드가 아닌 다음 글자는 그대로 그린다.
- 성북구 자원순환집행계획 발췌 HWP 전 2쪽을 한글 2020 11.0.0.9172의 Hancom PDF Print와 대조한다.
- 2쪽의 □ 공간적 범위와 □ 내용적 범위 앞에 불필요한 ^ 없이 정상 기호가 출력됐다.
- 원 PR의 #10045 선행 2개 커밋은 #10082로 이미 devel에 반영되어 취합 결과의 트리가 동일했다.

[Native 전쪽 TSV](../assets/integration_20261208_numbering_studio_desk/10070/native/silhouette.tsv) · [fresh WASM 전쪽 TSV](../assets/integration_20261208_numbering_studio_desk/10070/wasm/silhouette.tsv)

원 PR이 제출한 전쪽 TSV 두 파일과 통합 후보의 TSV 두 파일이 바이트 단위로 일치했다.

| 경로 | 1쪽 원본 → 후보 | 2쪽 원본 → 후보 |
| --- | ---: | ---: |
| Native | 100.00% → 100.00% | 100.00% → 100.00% |
| fresh WASM | 100.00% → 100.00% | 100.00% → 100.00% |

발췌 전 원 문서의 Native SVG 175쪽 중 텍스트가 있는 165쪽에서 92,218개 텍스트 요소를 검사했다. 리터럴 `^`는 0개였다.
[원 문서 SVG 검사](../assets/integration_20261208_numbering_studio_desk/10070/full-source-svg.json)

| 경로 | raw PNG | Print PNG | review | overlay |
| --- | --- | --- | --- | --- |
| Native 2쪽 | [raw](../assets/integration_20261208_numbering_studio_desk/10070/native/raw-002.png) | [Print](../assets/integration_20261208_numbering_studio_desk/10070/native/pdf-002.png) | [review](../assets/integration_20261208_numbering_studio_desk/10070/native/review-002.png) | [overlay](../assets/integration_20261208_numbering_studio_desk/10070/native/overlay-002.png) |
| WASM 2쪽 | [raw](../assets/integration_20261208_numbering_studio_desk/10070/wasm/raw-002.png) | [Print](../assets/integration_20261208_numbering_studio_desk/10070/wasm/pdf-002.png) | [review](../assets/integration_20261208_numbering_studio_desk/10070/wasm/review-002.png) | [overlay](../assets/integration_20261208_numbering_studio_desk/10070/wasm/overlay-002.png) |

[통합 검증 기록](../assets/integration_20261208_numbering_studio_desk/README.md)

## Merge 후 contributor PR comment 계획

개요 번호 형식의 제어 표지 처리를 고쳐 주셔서 감사합니다.

원 PR head `d5a497d5d818800538816a5794a5d1291cc3bdc1`를 검토했습니다. 판정은 **승인**입니다.

한글 2020 11.0.0.9172의 Hancom PDF Print와 성북구 자원순환집행계획 발췌본 전 2쪽을 비교했습니다. Native와 fresh WASM 모두 1·2쪽이 100.00%로 원 PR과 같습니다. 2쪽의 □ 공간적 범위와 □ 내용적 범위 앞에서 여분의 ^가 사라졌습니다.

원 문서의 Native SVG 175쪽도 확인했습니다. SVG 텍스트 92,218개에 ^가 없었습니다.

[Native 전쪽 TSV](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/native/silhouette.tsv) · [fresh WASM 전쪽 TSV](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/wasm/silhouette.tsv)

![Native 2쪽 raw](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/native/raw-002.png)

![Native 2쪽 review](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/native/review-002.png)

![Native 2쪽 overlay](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/native/overlay-002.png)

![fresh WASM 2쪽 raw](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/wasm/raw-002.png)

![fresh WASM 2쪽 review](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/wasm/review-002.png)

![fresh WASM 2쪽 overlay](https://raw.githubusercontent.com/edwardkim/rhwp/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/assets/integration_20261208_numbering_studio_desk/10070/wasm/overlay-002.png)

통합 후보의 GitHub CI와 로컬 전체 회귀 14,814건 및 Native Skia 4,251건이 통과했습니다. [통합 CI](https://github.com/edwardkim/rhwp/actions/runs/48073184503)

통합 PR [#10091](https://github.com/edwardkim/rhwp/pull/10091)에서 검증 후 반영했습니다. [10070 검토 기록](https://github.com/edwardkim/rhwp/blob/b3c0511ba41f259a1f145fabdfae3ebc9f86bf96/mydocs/pr/archives/pr_10070_review.md)
