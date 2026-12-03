# PR #9751 검토 — 쪽보다 큰 나누지 않음 표의 이월

## 검토 범위

「<서식1>」은 첫 쪽에 남고, 16행 표는 둘째 쪽 맨 위로 이동하는지 확인한다.

- 원 PR head `b11689a6cd5460adda8602789babbfb28641401b`. [원 PR](https://github.com/edwardkim/rhwp/pull/9751)
- 적용 커밋 3a78ee5de5, 4ef1fc1a01
- 입력 `samples/issue8651/policy_research_review_application.hwp`, 비교 자료 `pdf/issue8651/policy_research_review_application-hwp2024.pdf`
- 기준 PDF는 데스크톱 한컴의 Hancom PDF 인쇄본이다. 출력 제품·빌드와 파일 해시는 최종 증적에 기록한다.

## 확인한 내용

첫 쪽에는 「<서식1>」 글줄이 있고 표는 없다. 16행 표는 다음 쪽의 본문 위에서 시작한다. Native와 fresh WASM의 렌더 트리에서 확인했으며, 통합 후보는 두 경로 모두 원 PR 제출 TSV의 쪽별 값을 유지하거나 높였다. 체리픽 중 기존 기준표에 devel 항목과 원 PR 항목을 함께 보존했다.

기준 PDF는 데스크톱 한컴 2024 13.0.0.4225의 Hancom PDF Print다. Producer는 `Hancom PDF 1.3.0.550`이다. 비교한 구현은 `4f8a17b1542c8da076ff2c946801a2f13d58c704`, 기준 devel은 `6b53da2bb3cf25bc63fd35e80d4ec51304721f23`다.

| 출력 | 전쪽 범위 | 최저 raw 일치율 | 전쪽 TSV |
| --- | ---: | ---: | --- |
| Native | 2쪽 | 99.65% | [TSV](../assets/planet6897_20261203/final/claims/9751/native/silhouette.tsv) |
| fresh WASM | 2쪽 | 99.65% | [TSV](../assets/planet6897_20261203/final/claims/9751/wasm/silhouette.tsv) |

## 해당 쪽의 증적

### 1쪽

| 출력 | review | overlay | 원본 PNG |
| --- | --- | --- | --- |
| Native | ![Native review](../assets/planet6897_20261203/final/claims/9751/native/review_001.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/9751/native/overlay_001.png) | [RHWP](../assets/planet6897_20261203/final/claims/9751/native/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9751/native/pdf_001.png) |
| fresh WASM | ![fresh WASM review](../assets/planet6897_20261203/final/claims/9751/wasm/review_001.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/9751/wasm/overlay_001.png) | [RHWP](../assets/planet6897_20261203/final/claims/9751/wasm/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9751/wasm/pdf_001.png) |

### 2쪽

| 출력 | review | overlay | 원본 PNG |
| --- | --- | --- | --- |
| Native | ![Native review](../assets/planet6897_20261203/final/claims/9751/native/review_002.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/9751/native/overlay_002.png) | [RHWP](../assets/planet6897_20261203/final/claims/9751/native/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9751/native/pdf_002.png) |
| fresh WASM | ![fresh WASM review](../assets/planet6897_20261203/final/claims/9751/wasm/review_002.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/9751/wasm/overlay_002.png) | [RHWP](../assets/planet6897_20261203/final/claims/9751/wasm/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9751/wasm/pdf_002.png) |

## Merge 후 contributor PR comment 계획

쪽보다 큰 표가 호스트 글줄과 분리돼 다음 쪽 본문 위에서 시작하도록 개선해 주셨습니다.
한컴 Print와 같은 2쪽입니다. 1쪽에는 제목 줄만, 2쪽에는 16행 표가 그려지는 것을 Native와 fresh WASM에서 확인했습니다.

통합 PR 병합과 devel의 증적 파일을 확인한 뒤 아래 쪽을 게시한다. 기준은 데스크톱 한컴 2020 또는 2024 Hancom PDF Print다.

| 입력 | 쪽 | 출력 | raw 실루엣 | 증적 |
| --- | ---: | --- | ---: | --- |
| 9751 | 1 | native | 100.00% | [review](../assets/planet6897_20261203/final/claims/9751/native/review_001.png) · [overlay](../assets/planet6897_20261203/final/claims/9751/native/overlay_001.png) |
| 9751 | 2 | native | 99.65% | [review](../assets/planet6897_20261203/final/claims/9751/native/review_002.png) · [overlay](../assets/planet6897_20261203/final/claims/9751/native/overlay_002.png) |
| 9751 | 1 | wasm | 100.00% | [review](../assets/planet6897_20261203/final/claims/9751/wasm/review_001.png) · [overlay](../assets/planet6897_20261203/final/claims/9751/wasm/overlay_001.png) |
| 9751 | 2 | wasm | 99.65% | [review](../assets/planet6897_20261203/final/claims/9751/wasm/review_002.png) · [overlay](../assets/planet6897_20261203/final/claims/9751/wasm/overlay_002.png) |

리베이스한 head의 파일 트리는 검증한 빌드 소스와 완전히 같다. [리베이스 전후 트리 확인](../assets/planet6897_20261203/final/rebase-tree-identity.json)

## 통합 검증

[통합 PR #9806 검토](pr_9806_review.md)에 코드 CI와 보호문서 전쪽 검증을 연결했다.

## #9806 후속 전쪽 대조

원 PR 제출 4행을 모두 비교했다. 이번 공백 보정은 신청서의 쪽수와 배치를 유지했다.

| 원 PR | 제출 행 | 과거 수치보다 낮은 행 | 동일 조건에서 PNG가 같은 행 | 실제 하락 |
| --- | ---: | ---: | ---: | ---: |
| #9751 | 4 | 0 | 0 | 0 |

| 출력 | 원 PR 제출값 | devel 동일 조건 | 후속 후보 | review | overlay |
| --- | ---: | ---: | ---: | --- | --- |
| Native 2쪽 | 99.62% | 99.65% | 99.65% | ![Native review](../assets/pr9806_original_fidelity_20261203/direct/native/9751/review-002.png) | ![Native overlay](../assets/pr9806_original_fidelity_20261203/direct/native/9751/overlay-002.png) |
| fresh WASM 2쪽 | 99.55% | 99.65% | 99.65% | ![fresh WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/9751/review-002.png) | ![fresh WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/9751/overlay-002.png) |

[전쪽 TSV·PDF·후속 검증 기록](../assets/pr9806_original_fidelity_20261203/README.md)

### #9808 병합 후 기존 contributor 댓글 수정 계획

[기존 검토 댓글](https://github.com/edwardkim/rhwp/pull/9751#issuecomment-7377055908)에 후속 병합 SHA로 확인한 최신 수치와 해당 원 PR의
review·overlay 4장을 반영한다. #9806 당시의 설명과 그림은 이력으로 보존한다.
[후속 통합 검토](pr_9808_review.md)
