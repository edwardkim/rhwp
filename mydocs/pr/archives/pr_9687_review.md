# PR #9687 검토 — 빈 앵커의 자리차지 표가 쓴 문단 간격

## 검토 범위

법무부 보도자료가 한컴 인쇄본과 같은 8쪽으로 나뉘고 두 번째 표의 분할이 저장 줄 경계를 따르는지 확인한다.

- 원 PR head `38a27a12233d0a272d64dc2ee1e094c403240c83`. [원 PR](https://github.com/edwardkim/rhwp/pull/9687)
- 적용 커밋 b22d9cfb12, c88324f3b3
- 입력 `samples/issue9673/156365417_moj_foreign_entertainer_rights.hwp`, 비교 자료 `pdf/issue9673/156365417_moj_foreign_entertainer_rights-2020.pdf`
- 기준 PDF는 데스크톱 한컴의 Hancom PDF 인쇄본이다. 출력 제품·빌드와 파일 해시는 최종 증적에 기록한다.

## 확인한 내용

기준 devel은 9쪽이고 독립 인쇄본과 통합 후보는 모두 8쪽이다. 1쪽 두 표 사이에서 저장된 간격이 유지되고, 4쪽에서는 앞 표 꼬리 없이 붙임이 시작한다. 통합 후보는 두 경로 모두 원 PR 제출 TSV의 모든 쪽 값을 유지하거나 높였다.

기준 PDF는 데스크톱 한컴 2020 11.0.0.9172의 Hancom PDF Print다. Producer는 `Hancom PDF 1.3.0.550`이다. 비교한 구현은 `4f8a17b1542c8da076ff2c946801a2f13d58c704`, 기준 devel은 `6b53da2bb3cf25bc63fd35e80d4ec51304721f23`다.

| 출력 | 전쪽 범위 | 최저 raw 일치율 | 전쪽 TSV |
| --- | ---: | ---: | --- |
| Native | 8쪽 | 99.62% | [TSV](../assets/planet6897_20261203/final/claims/9687/native/silhouette.tsv) |
| fresh WASM | 8쪽 | 99.64% | [TSV](../assets/planet6897_20261203/final/claims/9687/wasm/silhouette.tsv) |

## 해당 쪽의 증적

### 1쪽

| 출력 | review | overlay | 원본 PNG |
| --- | --- | --- | --- |
| Native | ![Native review](../assets/planet6897_20261203/final/claims/9687/native/review_001.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/9687/native/overlay_001.png) | [RHWP](../assets/planet6897_20261203/final/claims/9687/native/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9687/native/pdf_001.png) |
| fresh WASM | ![fresh WASM review](../assets/planet6897_20261203/final/claims/9687/wasm/review_001.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/9687/wasm/overlay_001.png) | [RHWP](../assets/planet6897_20261203/final/claims/9687/wasm/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9687/wasm/pdf_001.png) |

### 4쪽

| 출력 | review | overlay | 원본 PNG |
| --- | --- | --- | --- |
| Native | ![Native review](../assets/planet6897_20261203/final/claims/9687/native/review_004.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/9687/native/overlay_004.png) | [RHWP](../assets/planet6897_20261203/final/claims/9687/native/raw_004.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9687/native/pdf_004.png) |
| fresh WASM | ![fresh WASM review](../assets/planet6897_20261203/final/claims/9687/wasm/review_004.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/9687/wasm/overlay_004.png) | [RHWP](../assets/planet6897_20261203/final/claims/9687/wasm/raw_004.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9687/wasm/pdf_004.png) |

## Merge 후 contributor PR comment 계획

빈 앵커에 이어지는 두 번째 자리차지 표가 저장 줄 경계에서 나뉘도록 개선해 주셨습니다.
법무부 보도자료는 Native와 fresh WASM 모두 한컴 Print와 같은 8쪽입니다. 1쪽의 두 표 사이 간격과 4쪽 붙임 시작을 직접 확인했습니다.

통합 PR 병합과 devel의 증적 파일을 확인한 뒤 아래 쪽을 게시한다. 기준은 데스크톱 한컴 2020 또는 2024 Hancom PDF Print다.

| 입력 | 쪽 | 출력 | raw 실루엣 | 증적 |
| --- | ---: | --- | ---: | --- |
| 9687 | 1 | native | 99.92% | [review](../assets/planet6897_20261203/final/claims/9687/native/review_001.png) · [overlay](../assets/planet6897_20261203/final/claims/9687/native/overlay_001.png) |
| 9687 | 4 | native | 99.62% | [review](../assets/planet6897_20261203/final/claims/9687/native/review_004.png) · [overlay](../assets/planet6897_20261203/final/claims/9687/native/overlay_004.png) |
| 9687 | 1 | wasm | 99.92% | [review](../assets/planet6897_20261203/final/claims/9687/wasm/review_001.png) · [overlay](../assets/planet6897_20261203/final/claims/9687/wasm/overlay_001.png) |
| 9687 | 4 | wasm | 99.64% | [review](../assets/planet6897_20261203/final/claims/9687/wasm/review_004.png) · [overlay](../assets/planet6897_20261203/final/claims/9687/wasm/overlay_004.png) |

리베이스한 head의 파일 트리는 검증한 빌드 소스와 완전히 같다. [리베이스 전후 트리 확인](../assets/planet6897_20261203/final/rebase-tree-identity.json)

## 통합 검증

[통합 PR #9806 검토](pr_9806_review.md)에 코드 CI와 보호문서 전쪽 검증을 연결했다.

## #9806 후속 전쪽 대조

원 PR 제출 16행을 모두 비교했다. 이번 공백 보정은 이 입력의 페이지 대응을 유지했다.

| 원 PR | 제출 행 | 과거 수치보다 낮은 행 | 동일 조건에서 PNG가 같은 행 | 실제 하락 |
| --- | ---: | ---: | ---: | ---: |
| #9687 | 16 | 0 | 0 | 0 |

| 출력 | 원 PR 제출값 | devel 동일 조건 | 후속 후보 | review | overlay |
| --- | ---: | ---: | ---: | --- | --- |
| Native 4쪽 | 99.49% | 99.62% | 99.62% | ![Native review](../assets/pr9806_original_fidelity_20261203/direct/native/9687/review-004.png) | ![Native overlay](../assets/pr9806_original_fidelity_20261203/direct/native/9687/overlay-004.png) |
| fresh WASM 4쪽 | 99.57% | 99.64% | 99.64% | ![fresh WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/9687/review-004.png) | ![fresh WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/9687/overlay-004.png) |

[전쪽 TSV·PDF·후속 검증 기록](../assets/pr9806_original_fidelity_20261203/README.md)

### #9808 병합 후 기존 contributor 댓글 수정 계획

[기존 검토 댓글](https://github.com/edwardkim/rhwp/pull/9687#issuecomment-7377049094)에 후속 병합 SHA로 확인한 최신 수치와 해당 원 PR의
review·overlay 4장을 반영한다. #9806 당시의 설명과 그림은 이력으로 보존한다.
[후속 통합 검토](pr_9808_review.md)
