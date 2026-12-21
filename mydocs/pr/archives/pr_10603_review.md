# PR #10603 리뷰 — 대체 글꼴 줄 수 변화와 후속 자동 이월

## 최종 판정

**승인.** 원 PR의 2024 개선과 2020 출력 보존·동일 환경 PNG 동일성을 확인했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10603](https://github.com/edwardkim/rhwp/pull/10603) / planet6897 / devel |
| 원 head | `6ffdd4bae0dde7911f8d8bcf74830c4bb499fba9` |
| 통합 기준 | `f6b98eddf30265ef308cd05471065ca655442e9b` |
| 통합 제품 후보 | `0002ca6849018a194b892136a215c3c28455ee46` |
| reviewer | jangster77 |

## 변경과 검토 범위

공통 줄 구성 결과를 후속 위치에 반영하고 사용자가 지정한 쪽·단 시작을 유지한다. 2024 후속 문단의 빈 한 줄과 자동 이월을 보정하며, 원본 저장 제품 2020 대조군은 동일하게 유지해야 한다.

## 검증 입력과 결과

동일 HWPX의 2020·2024 Hancom PDF Print 각 3쪽. Mac의 2020 기준판·후보 PNG 3장은 동일하며 원 PR과 다른 설치 글꼴 버전의 차이를 기록한다. 2024는 원 PR 개선 결과 및 전체 조판을 대조한다.

대상: cabinet-2020, cabinet-2024. 입력·PDF SHA 및 페이지의 실제 판정값은 [직접 검증 기록](../assets/issues-oldest-batch13-20261221/direct-validation.json)에 기록했다.

| 문서 | 출력 | 전쪽 | devel 최저 | 후보 최저 | 전쪽 증적 |
| --- | --- | ---: | ---: | ---: | --- |
| cabinet-2020 | native | 3 | 99.96 | 99.96% | [TSV](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2020/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2020/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2020/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2020/overlay-001.png) |
| cabinet-2024 | native | 3 | 54.26 | 100.00% | [TSV](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2024/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2024/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2024/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10603/final/native/cabinet-2024/overlay-001.png) |
| cabinet-2020 | wasm | 3 | 99.96 | 99.96% | [TSV](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2020/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2020/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2020/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2020/overlay-001.png) |
| cabinet-2024 | wasm | 3 | 54.27 | 100.00% | [TSV](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2024/silhouette.tsv) · [raw](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2024/raw-001.png) · [review](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2024/review-001.png) · [overlay](../assets/issues-oldest-batch13-20261221/pr10603/final/wasm/cabinet-2024/overlay-001.png) |

[원 PR 대비 페이지별 확인](../assets/issues-oldest-batch13-20261221/intake/source-claim-comparison.json).

## 시각 증적과 남은 차이

최종 Native·fresh WASM 전쪽 raw 실루엣(96 DPI, 2px 이웃)에서 98.00% 미만은 0쪽이다. 실제 결과와 같은 쪽의 raw·review·overlay를 위 표에 연결했다. 최종 전체 회귀 15,752건은 원장 보완 후 동일 실행 파일로 재실행한 2건을 포함해 통과했다. 보호문서 Native·fresh WASM 합계 5,264쪽에서 하락 및 누락 0쪽을 확인했다. [전쪽 검증](../assets/issues-oldest-batch13-20261221/protected-validation.json).

## Merge 후 contributor PR comment 계획

병합 SHA 고정 Native/fresh WASM raw·review·overlay 이미지와 원 PR 주장 보존 여부, 메인터너 보정 근거가 있는 경우 그 근거를 한국어 존댓말로 게시한다. 실제 CI의 성공 여부 및 최신 devel 반영을 확인한다.
