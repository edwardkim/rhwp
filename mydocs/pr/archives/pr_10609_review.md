# PR #10609 리뷰 — 배경 표 다음 보도 시점의 음수 줄 간격

## 최종 판정

**승인.** 원 PR 주장과 2024 Hancom PDF 독립 비교를 확인했고, 정본 인쇄 증적을 보완했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10609](https://github.com/edwardkim/rhwp/pull/10609) /  / devel |
| 원 head | `52f6c4db126d0fab7a62369700b07c11d78c1268` |
| 통합 기준 | `f6b98eddf30265ef308cd05471065ca655442e9b` |
| 통합 제품 후보 | `0002ca6849018a194b892136a215c3c28455ee46` |
| reviewer | jangster77 |

## 변경과 검토 범위

빈 문단이 소유한 저장 줄 전진에 음수 줄 간격을 반영하고 실제 저장 원점이 계산 전진과 일치하는 경우에만 적용한다. 배경 표 자체 높이를 본문 흐름에 더하지 않는다.

## 검증 입력과 결과

원 PR의 한컴 2022 Print는 해당 주장 보존을 위한 대조 기록으로 유지하고 공식 제안 판정에는 MCP 한컴 2024 Hancom PDF 새 출력도 함께 사용한다. 1쪽 보도 시점과 기관명 표 아래 경계를 독립 Print와 확인한다.

대상: airport-2022-reference, airport-2024. 입력·PDF SHA 및 페이지의 실제 판정값은 [직접 검증 기록](../assets/issues-oldest-batch13-20261221/direct-validation.json)에 기록했다.

| 문서 | 출력 | 전쪽 | devel 최저 | 후보 최저 | 전쪽 증적 |
| --- | --- | ---: | ---: | ---: | --- |
| airport-2022-reference | native | 1 | 56.64 | 100.00% | [TSV](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2022-reference/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2022-reference/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2022-reference/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2022-reference/overlay-001.png) |
| airport-2024 | native | 1 | 56.90 | 99.99% | [TSV](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2024/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2024/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2024/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10609/final/native/airport-2024/overlay-001.png) |
| airport-2022-reference | wasm | 1 | 56.81 | 100.00% | [TSV](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2022-reference/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2022-reference/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2022-reference/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2022-reference/overlay-001.png) |
| airport-2024 | wasm | 1 | 57.10 | 99.99% | [TSV](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2024/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2024/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2024/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10609/final/wasm/airport-2024/overlay-001.png) |

[원 PR 대비 페이지별 확인](../assets/issues-oldest-batch13-20261221/intake/source-claim-comparison.json).

## 시각 증적과 남은 차이

최종 Native·fresh WASM 전쪽 raw 실루엣(96 DPI, 2px 이웃)에서 98.00% 미만은 0쪽이다. 실제 결과와 같은 쪽의 raw·review·overlay를 위 표에 연결했다. 최종 전체 회귀 15,752건은 원장 보완 후 동일 실행 파일로 재실행한 2건을 포함해 통과했다. 보호문서 Native·fresh WASM 합계 5,264쪽에서 하락 및 누락 0쪽을 확인했다. [전쪽 검증](../assets/issues-oldest-batch13-20261221/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA 고정 Native/fresh WASM raw·review·overlay 이미지와 원 PR 주장 보존 여부, 메인터너 보정 근거가 있는 경우 그 근거를 한국어 존댓말로 게시한다. 실제 CI의 성공 여부 및 최신 devel 반영을 확인한다.
