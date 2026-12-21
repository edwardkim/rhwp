# PR #10578 리뷰 — 방과후학교 첫 표 원점 및 후속 표 간격

## 최종 판정

**메인터너 보정 후 승인.** 체리픽 충돌에서 기준의 독립 표 조건과 원 PR의 앵커 회수·후속 음수 간격 처리를 보존했다. 원 주장 시각·관계 검사와 대조군을 통과했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10578](https://github.com/edwardkim/rhwp/pull/10578) / planet6897 / devel |
| 원 head | `89e557843f8afe6346abeb4689574140f8e585e3` |
| 통합 기준 | `f6b98eddf30265ef308cd05471065ca655442e9b` |
| 통합 제품 후보 | `0002ca6849018a194b892136a215c3c28455ee46` |
| reviewer | jangster77 |

## 변경과 검토 범위

빈 앵커 회수량과 저장 표 줄 원점의 소유를 조판·그리기에서 공유한다. 이전 통합 과정에서 충돌했던 양쪽 독립 조건을 보존했다. #5524·5G 보도자료(#10510) 및 두 66쪽 대조군의 쪽 소속과 여백 보존을 확인한다.

## 검증 입력과 결과

13쪽 원본 전체와 5G 5쪽을 같은 한컴 2024 Print에 비교한다. 원 PR의 1쪽 표 겹침, 1쪽 두 표 사이 55.2px, 2~5쪽 PNG 보존 및 대조군 140쪽을 검토한다.

대상: afterschool, spectrum. 입력·PDF SHA 및 페이지의 실제 판정값은 [직접 검증 기록](../assets/issues-oldest-batch13-20261221/direct-validation.json)에 기록했다.

| 문서 | 출력 | 전쪽 | devel 최저 | 후보 최저 | 전쪽 증적 |
| --- | --- | ---: | ---: | ---: | --- |
| afterschool | native | 13 | 86.29 | 99.94% | [TSV](../assets/issues-oldest-batch13-20261221/pr10578/final/native/afterschool/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10578/final/native/afterschool/raw-004.png) · [review](../assets/issues-oldest-batch13-20261221/pr10578/final/native/afterschool/review-004.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10578/final/native/afterschool/overlay-004.png) |
| spectrum | native | 5 | 99.82 | 99.82% | [TSV](../assets/issues-oldest-batch13-20261221/pr10578/final/native/spectrum/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10578/final/native/spectrum/raw-002.png) · [review](../assets/issues-oldest-batch13-20261221/pr10578/final/native/spectrum/review-002.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10578/final/native/spectrum/overlay-002.png) |
| afterschool | wasm | 13 | 86.35 | 99.94% | [TSV](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/afterschool/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/afterschool/raw-004.png) · [review](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/afterschool/review-004.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/afterschool/overlay-004.png) |
| spectrum | wasm | 5 | 99.82 | 99.82% | [TSV](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/spectrum/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/spectrum/raw-002.png) · [review](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/spectrum/review-002.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10578/final/wasm/spectrum/overlay-002.png) |

[원 PR 대비 페이지별 확인](../assets/issues-oldest-batch13-20261221/intake/source-claim-comparison.json).

## 시각 증적과 남은 차이

최종 Native·fresh WASM 전쪽 raw 실루엣(96 DPI, 2px 이웃)에서 98.00% 미만은 0쪽이다. 실제 결과와 같은 쪽의 raw·review·overlay를 위 표에 연결했다. 최종 전체 회귀 15,752건은 원장 보완 후 동일 실행 파일로 재실행한 2건을 포함해 통과했다. 보호문서 Native·fresh WASM 합계 5,264쪽에서 하락 및 누락 0쪽을 확인했다. [전쪽 검증](../assets/issues-oldest-batch13-20261221/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA 고정 Native/fresh WASM raw·review·overlay 이미지와 원 PR 주장 보존 여부, 메인터너 보정 근거가 있는 경우 그 근거를 한국어 존댓말로 게시한다. 실제 CI의 성공 여부 및 최신 devel 반영을 확인한다.
