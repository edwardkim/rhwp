# PR #9730 검토 — 분할한 가운데 정렬 칸의 첫 줄과 음수 줄간격

## 검토 범위

1×1 RowBreak 표의 앞 간격 중복과 음수 줄간격의 되감김 오판이 사라지고 본문이 올바른 쪽에 남는지 확인한다.

- 원 PR head `0d1866c45f4944dae6dad1da40ce8497483319a4`. [원 PR](https://github.com/edwardkim/rhwp/pull/9730)
- 적용 커밋 4a43f9601b, 84e7878b50, b46b34b1ad, ead617cd29, 메인터너 보정 4165520a01
- 입력 `samples/issue9709/rowbreak_cell_negative_step.hwp`, 비교 자료 `pdf/issue9709/rowbreak_cell_negative_step-2020.pdf`
- 기준 PDF는 데스크톱 한컴의 Hancom PDF 인쇄본이다. 출력 제품·빌드와 파일 해시는 최종 증적에 기록한다.

## 확인한 내용

공개 원본은 한컴 인쇄본과 같은 60쪽이다. 메인터너는 31쪽의 숫자가 선언된 좁은 칸 안에서 한 줄을 유지하도록 저장 상자의 원점·폭을 사용했다. Native 31쪽은 85.93%에서 100.00%가 됐다.

독립 한컴 2020 PDF의 46쪽 사용 글꼴을 확인해 한컴바탕과 KoPub바탕체 Bold·Light, KoPub돋움체 Medium을 브라우저에 공급했다. 동일한 지정 글꼴을 공급한 집중 측정에서 WASM 31·46·60쪽은 각각 100.00%, 99.71%, 99.48%였다. 최종 빌드 전쪽 TSV에서 다시 확인한다.

원 PR 제출 Native 1쪽 98.23%와 Mac 측정 98.11%의 차이는 동일 Mac에서 원 PR head를 빌드하고 같은 한컴 2020 PDF 및 기존 실제 글꼴 환경을 적용해 확인했다. 원 PR head의 1쪽 raw 98.10684%는 통합 후보에서 같은 두 자리 값 98.11%로 유지됐다.

## 최종 후보 전쪽 검증

검증 소스는 `4f8a17b1542c8da076ff2c946801a2f13d58c704`, 기준 devel은 `6b53da2bb3cf25bc63fd35e80d4ec51304721f23`다. 같은 입력과 대응 Hancom PDF 인쇄본을 Native와 fresh WASM에서 각각 비교했다. 96 DPI의 raw 실루엣 두 자리 표시값을 기록했다.

| 입력 | 출력 | 쪽수 | 최저값 | 전쪽 TSV |
| --- | --- | ---: | ---: | --- |
| 9730 | Native | 3 | 98.11% | [TSV](../assets/planet6897_20261203/final/claims/9730/native/silhouette.tsv) |
| 9730 | fresh WASM | 3 | 98.11% | [TSV](../assets/planet6897_20261203/final/claims/9730/wasm/silhouette.tsv) |
| 0465 | Native | 60 | 98.38% | [TSV](../assets/planet6897_20261203/final/claims/0465/native/silhouette.tsv) |
| 0465 | fresh WASM | 60 | 98.37% | [TSV](../assets/planet6897_20261203/final/claims/0465/wasm/silhouette.tsv) |

## 대표 쪽 증적

### 9730 1쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.11% | [RHWP](../assets/planet6897_20261203/final/claims/9730/native/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9730/native/pdf_001.png) | ![Native review](../assets/planet6897_20261203/final/claims/9730/native/review_001.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/9730/native/overlay_001.png) |
| fresh WASM 98.11% | [RHWP](../assets/planet6897_20261203/final/claims/9730/wasm/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9730/wasm/pdf_001.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/9730/wasm/review_001.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/9730/wasm/overlay_001.png) |

### 9730 2쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.65% | [RHWP](../assets/planet6897_20261203/final/claims/9730/native/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9730/native/pdf_002.png) | ![Native review](../assets/planet6897_20261203/final/claims/9730/native/review_002.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/9730/native/overlay_002.png) |
| fresh WASM 98.64% | [RHWP](../assets/planet6897_20261203/final/claims/9730/wasm/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/9730/wasm/pdf_002.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/9730/wasm/review_002.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/9730/wasm/overlay_002.png) |

### 0465 22쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/0465/native/raw_022.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/native/pdf_022.png) | ![Native review](../assets/planet6897_20261203/final/claims/0465/native/review_022.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/0465/native/overlay_022.png) |
| fresh WASM 99.99% | [RHWP](../assets/planet6897_20261203/final/claims/0465/wasm/raw_022.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/wasm/pdf_022.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/0465/wasm/review_022.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/0465/wasm/overlay_022.png) |

### 0465 23쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.65% | [RHWP](../assets/planet6897_20261203/final/claims/0465/native/raw_023.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/native/pdf_023.png) | ![Native review](../assets/planet6897_20261203/final/claims/0465/native/review_023.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/0465/native/overlay_023.png) |
| fresh WASM 99.66% | [RHWP](../assets/planet6897_20261203/final/claims/0465/wasm/raw_023.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/wasm/pdf_023.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/0465/wasm/review_023.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/0465/wasm/overlay_023.png) |

### 0465 31쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/0465/native/raw_031.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/native/pdf_031.png) | ![Native review](../assets/planet6897_20261203/final/claims/0465/native/review_031.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/0465/native/overlay_031.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/0465/wasm/raw_031.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/wasm/pdf_031.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/0465/wasm/review_031.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/0465/wasm/overlay_031.png) |

### 0465 46쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.70% | [RHWP](../assets/planet6897_20261203/final/claims/0465/native/raw_046.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/native/pdf_046.png) | ![Native review](../assets/planet6897_20261203/final/claims/0465/native/review_046.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/0465/native/overlay_046.png) |
| fresh WASM 99.71% | [RHWP](../assets/planet6897_20261203/final/claims/0465/wasm/raw_046.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/wasm/pdf_046.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/0465/wasm/review_046.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/0465/wasm/overlay_046.png) |

### 0465 60쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.50% | [RHWP](../assets/planet6897_20261203/final/claims/0465/native/raw_060.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/native/pdf_060.png) | ![Native review](../assets/planet6897_20261203/final/claims/0465/native/review_060.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/0465/native/overlay_060.png) |
| fresh WASM 99.48% | [RHWP](../assets/planet6897_20261203/final/claims/0465/wasm/raw_060.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/0465/wasm/pdf_060.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/0465/wasm/review_060.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/0465/wasm/overlay_060.png) |

## Merge 후 contributor PR comment 계획

가운데 정렬 셀의 음수 줄간격을 쪽 되감김과 구분하고, 컷 이후 첫 문단 앞 간격이 중복 적용되는 경로를 바로잡아 주셨습니다.
선거 회계 서식은 두 출력 모두 한컴 Print와 같은 60쪽입니다. 원본 31쪽에서 좁은 칸에 든 숫자와 저장 줄 상자를 보존하는 메인터너 보정 및 관계형 회귀를 더했습니다.

통합 PR 병합과 devel의 증적 파일을 확인한 뒤 아래 쪽을 게시한다. 기준은 데스크톱 한컴 2020 또는 2024 Hancom PDF Print다.

| 입력 | 쪽 | 출력 | raw 실루엣 | 증적 |
| --- | ---: | --- | ---: | --- |
| 9730 | 1 | native | 98.11% | [review](../assets/planet6897_20261203/final/claims/9730/native/review_001.png) · [overlay](../assets/planet6897_20261203/final/claims/9730/native/overlay_001.png) |
| 9730 | 2 | native | 98.65% | [review](../assets/planet6897_20261203/final/claims/9730/native/review_002.png) · [overlay](../assets/planet6897_20261203/final/claims/9730/native/overlay_002.png) |
| 9730 | 1 | wasm | 98.11% | [review](../assets/planet6897_20261203/final/claims/9730/wasm/review_001.png) · [overlay](../assets/planet6897_20261203/final/claims/9730/wasm/overlay_001.png) |
| 9730 | 2 | wasm | 98.64% | [review](../assets/planet6897_20261203/final/claims/9730/wasm/review_002.png) · [overlay](../assets/planet6897_20261203/final/claims/9730/wasm/overlay_002.png) |
| 0465 | 31 | native | 100.00% | [review](../assets/planet6897_20261203/final/claims/0465/native/review_031.png) · [overlay](../assets/planet6897_20261203/final/claims/0465/native/overlay_031.png) |
| 0465 | 31 | wasm | 100.00% | [review](../assets/planet6897_20261203/final/claims/0465/wasm/review_031.png) · [overlay](../assets/planet6897_20261203/final/claims/0465/wasm/overlay_031.png) |

## 원 PR 대조

제출 TSV에서 후보 점수가 낮아 보인 조건은 원 PR head를 같은 원본·한컴 Print PDF·글꼴 프로그램·래스터 설정으로 다시 출력했다. 이 재측정에서 후보의 페이지별 표시값 하락은 0쪽이다. 원 PR 첨부값과 새 기준으로 출력한 값의 차이도 비교 기록에 보존했다.

| 입력 | 출력 | 대조 쪽수 | 상승 | 하락 | 원 head 재측정 |
| --- | --- | ---: | ---: | ---: | --- |
| 9730 | Native | 3 | 0 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9730/native/9730.tsv) |
| 9730 | fresh WASM | 3 | 0 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9730/wasm/9730.tsv) |

[원 PR 제출 TSV와 동일 조건 재측정 기록](../assets/planet6897_20261203/final/original-compare/summary.json)

## 통합 검증

[통합 PR #9806 검토](pr_9806_review.md)에 코드 CI와 보호문서 전쪽 검증을 연결했다.

## #9806 후속 전쪽 대조

한컴 2020 Print에서 KoPub바탕체 Bold의 문서 지정 한컴바탕 대체를 확인했다. 이 경계에서 원본의 반각 공백 전진을 복원했다. 전체 원본 0465의 60쪽은 같은 조건에서 최신 devel보다 낮은 쪽이 없었다. 최저값은 Native 98.38%, fresh WASM 98.37%다.

| 원 PR | 제출 행 | 과거 수치보다 낮은 행 | 동일 조건에서 PNG가 같은 행 | 실제 하락 |
| --- | ---: | ---: | ---: | ---: |
| #9730 | 6 | 0 | 0 | 0 |

| 출력 | 원 PR 제출값 | devel 동일 조건 | 후속 후보 | review | overlay |
| --- | ---: | ---: | ---: | --- | --- |
| Native 1쪽 | 98.23% | 98.11% | 100.00% | ![Native review](../assets/pr9806_original_fidelity_20261203/direct/native/9730/review-001.png) | ![Native overlay](../assets/pr9806_original_fidelity_20261203/direct/native/9730/overlay-001.png) |
| fresh WASM 1쪽 | 98.32% | 98.15% | 100.00% | ![fresh WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/9730/review-001.png) | ![fresh WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/9730/overlay-001.png) |

[전쪽 TSV·PDF·후속 검증 기록](../assets/pr9806_original_fidelity_20261203/README.md)

### #9808 병합 후 기존 contributor 댓글 수정 계획

[기존 검토 댓글](https://github.com/edwardkim/rhwp/pull/9730#issuecomment-7377053677)에 후속 병합 SHA로 확인한 최신 수치와 해당 원 PR의
review·overlay 4장을 반영한다. #9806 당시의 설명과 그림은 이력으로 보존한다.
[후속 통합 검토](pr_9808_review.md)
