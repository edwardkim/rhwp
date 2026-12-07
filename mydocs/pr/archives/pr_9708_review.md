# PR #9708 검토 — 쪽을 넘기는 표·그림과 호스트 글줄

## 검토 범위

교육자료 예산 원본의 10쪽 표 앞 앵커 줄과 그림 영역, 원 PR의 추가 표본 7종, 연구용역보고서의 이어지는 그림 및 표 조각을 대조한다.

- 원 PR head `ce9f451c9c1b194fb1dd2fb72eabad299aa88b1b`. [원 PR](https://github.com/edwardkim/rhwp/pull/9708)
- 적용 커밋 de3bf9b52f~e813183ce8의 원 PR 10개 커밋, 메인터너 보정 c8e941f0b0, 930237d856, 85974a96b2, 0ba6f1e463, d3bd41617a, f8ade2c534
- 입력 `samples/issue9698/`, 비교 자료 `pdf/issue9698/`
- 기준 PDF는 데스크톱 한컴의 Hancom PDF 인쇄본이다. 출력 제품·빌드와 파일 해시는 최종 증적에 기록한다.

## 확인한 내용

메인터너는 206쪽 보고서의 152~153쪽 겹친 그림과 154~155쪽에 걸친 표를 보정했다. Native 152~155쪽은 각각 99.96%, 100.00%, 98.81%, 100.00%다. 비교 쪽수는 206쪽으로 유지됐다.

105쪽의 이월 표 뒤 다섯 글줄은 기준 PDF보다 약 3.77px 위에 있었다. 배치 중 픽셀 좌표로 변환한 두 값의 부동소수점 오차가 1 HWPUNIT 비교를 벗어나면서 표 아래 여백이 빠졌다. 메인터너 보정 `930237d856`에서 계산 오차를 반영해 원래 여백을 복원했다. Native raw 일치율은 95.35%에서 100.00%로 올라갔다. 같은 빌드로 확인한 104·106쪽과 152~156쪽의 소수 둘째 자리 값은 모두 유지됐다.

118쪽의 도표는 HWP에 불투명 24비트 BMP로 저장됐다. 한컴 2020·2024는 1297×922 원본을 높이 461픽셀의 JPEG 두 띠로 인쇄한다. 메인터너는 기존 큰 이미지의 인쇄 띠 처리를 동일 조건의 BMP에도 적용했다. Native는 96.84%에서 100.00%로 개선됐다.

교육자료 13·17쪽의 `∘`는 원본 굴림에 글리프가 없다. 한컴 2020은 한컴돋움, 한컴 2024는 함초롬바탕을 공급하며 전진폭도 달라진다. 메인터너는 대체 체인에서 실제 선택한 프로그램의 글리프와 전진폭을 함께 쓰도록 보정했다. 18쪽 `◦`에는 굴림으로 확인한 약 0.38em 전진폭을 적용했다. Native 13·17·18쪽은 각각 99.23%, 98.77%, 98.06%다.

14쪽 그림은 32비트 불투명 BMP다. 기준 한컴 Print는 원본 RGB를 유지한 채 JPEG로 인쇄하므로 같은 장치 조건으로 비교했다. Native 90.63%에서 100.00%로 개선됐다.

채점 기준 원본 1쪽에서 RHWP는 한양신명조 굵은 대괄호 뒤에 불필요한 자간을 더했다. 두 Print 엔진의 독립 PDF에서 대괄호 원점과 후속 한글의 원점을 확인했다. 숫자의 굵기 자간은 sample16 1쪽 날짜에서 필요한 계약이므로 보정 범위를 대괄호로 제한했다. 최신 Native 채점 기준 1쪽은 91.44%에서 99.96%로 상승했고, sample16 세 형식의 1쪽은 모두 보호값 100.00%를 유지했다.

연구용역보고서 128쪽에서 필요한 신명 신문명조를 브라우저에 공급하자 `%`·쉼표·소수점의 전진폭이 Native와 일치했다. 집중 WASM 비교의 raw 일치율은 97.80%에서 100.00%로 상승했다. 표 시작 축소본 2쪽은 휴먼명조와 기존 Native 선택 환경을 같은 조건으로 공급해 97.78%에서 98.99%로 개선됐다. 두 증적은 최종 WASM 전쪽 검사에서 다시 확인했다.

### 신명 세고딕 굵기 전진 보정

표 아래 그림은 한컴 인쇄와 같은 JPEG 띠를 출력했으나 도표 제목의 자간 때문에 보고서 146·148·149쪽의 표시값이 원 PR보다 낮았다. 원본이 지정한 신명 세고딕과 실제 공급 face가 같은 경우 기존 굵기 전진을 적용했다. [원본 서식과 원점 분석](../assets/planet6897_20261203/final/segothic-cause.md)

#### 07612 146쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_146.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_146.png) | ![review](../assets/planet6897_20261203/final/claims/07612/native/review_146.png) | ![overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_146.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_146.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_146.png) | ![review](../assets/planet6897_20261203/final/claims/07612/wasm/review_146.png) | ![overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_146.png) |

#### 07612 148쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_148.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_148.png) | ![review](../assets/planet6897_20261203/final/claims/07612/native/review_148.png) | ![overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_148.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_148.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_148.png) | ![review](../assets/planet6897_20261203/final/claims/07612/wasm/review_148.png) | ![overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_148.png) |

#### 07612 149쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_149.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_149.png) | ![review](../assets/planet6897_20261203/final/claims/07612/native/review_149.png) | ![overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_149.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_149.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_149.png) | ![review](../assets/planet6897_20261203/final/claims/07612/wasm/review_149.png) | ![overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_149.png) |

## 최종 후보 전쪽 검증

검증 소스는 `4f8a17b1542c8da076ff2c946801a2f13d58c704`, 기준 devel은 `6b53da2bb3cf25bc63fd35e80d4ec51304721f23`다. 같은 입력과 대응 Hancom PDF 인쇄본을 Native와 fresh WASM에서 각각 비교했다. 96 DPI의 raw 실루엣 두 자리 표시값을 기록했다.

| 입력 | 출력 | 쪽수 | 최저값 | 전쪽 TSV |
| --- | --- | ---: | ---: | --- |
| 00255 | Native | 4 | 98.12% | [TSV](../assets/planet6897_20261203/final/claims/00255/native/silhouette.tsv) |
| 00255 | fresh WASM | 4 | 98.12% | [TSV](../assets/planet6897_20261203/final/claims/00255/wasm/silhouette.tsv) |
| 05037 | Native | 4 | 98.39% | [TSV](../assets/planet6897_20261203/final/claims/05037/native/silhouette.tsv) |
| 05037 | fresh WASM | 4 | 98.39% | [TSV](../assets/planet6897_20261203/final/claims/05037/wasm/silhouette.tsv) |
| 07612 | Native | 206 | 98.71% | [TSV](../assets/planet6897_20261203/final/claims/07612/native/silhouette.tsv) |
| 07612 | fresh WASM | 206 | 98.71% | [TSV](../assets/planet6897_20261203/final/claims/07612/wasm/silhouette.tsv) |
| 208156 | Native | 18 | 98.06% | [TSV](../assets/planet6897_20261203/final/claims/208156/native/silhouette.tsv) |
| 208156 | fresh WASM | 18 | 98.06% | [TSV](../assets/planet6897_20261203/final/claims/208156/wasm/silhouette.tsv) |
| moved_table_tail_line | Native | 4 | 98.12% | [TSV](../assets/planet6897_20261203/final/claims/moved_table_tail_line/native/silhouette.tsv) |
| moved_table_tail_line | fresh WASM | 4 | 98.12% | [TSV](../assets/planet6897_20261203/final/claims/moved_table_tail_line/wasm/silhouette.tsv) |
| own_table_pushes_line | Native | 3 | 98.77% | [TSV](../assets/planet6897_20261203/final/claims/own_table_pushes_line/native/silhouette.tsv) |
| own_table_pushes_line | fresh WASM | 3 | 98.74% | [TSV](../assets/planet6897_20261203/final/claims/own_table_pushes_line/wasm/silhouette.tsv) |
| page_opening_host_below_table | Native | 3 | 100.00% | [TSV](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/silhouette.tsv) |
| page_opening_host_below_table | fresh WASM | 3 | 98.99% | [TSV](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/silhouette.tsv) |
| paragraph_top_offset_origin | Native | 3 | 99.64% | [TSV](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/native/silhouette.tsv) |
| paragraph_top_offset_origin | fresh WASM | 3 | 99.05% | [TSV](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/wasm/silhouette.tsv) |
| table_host_paper_band | Native | 3 | 100.00% | [TSV](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/silhouette.tsv) |
| table_host_paper_band | fresh WASM | 3 | 100.00% | [TSV](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/silhouette.tsv) |
| tac_table_after_decoration | Native | 4 | 98.39% | [TSV](../assets/planet6897_20261203/final/claims/tac_table_after_decoration/native/silhouette.tsv) |
| tac_table_after_decoration | fresh WASM | 4 | 98.39% | [TSV](../assets/planet6897_20261203/final/claims/tac_table_after_decoration/wasm/silhouette.tsv) |
| top_caption_picture_next_page | Native | 6 | 99.90% | [TSV](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/silhouette.tsv) |
| top_caption_picture_next_page | fresh WASM | 6 | 99.90% | [TSV](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/silhouette.tsv) |

## 대표 쪽 증적

### 00255 1쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.96% | [RHWP](../assets/planet6897_20261203/final/claims/00255/native/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/00255/native/pdf_001.png) | ![Native review](../assets/planet6897_20261203/final/claims/00255/native/review_001.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/00255/native/overlay_001.png) |
| fresh WASM 99.96% | [RHWP](../assets/planet6897_20261203/final/claims/00255/wasm/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/00255/wasm/pdf_001.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/00255/wasm/review_001.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/00255/wasm/overlay_001.png) |

### 00255 4쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.90% | [RHWP](../assets/planet6897_20261203/final/claims/00255/native/raw_004.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/00255/native/pdf_004.png) | ![Native review](../assets/planet6897_20261203/final/claims/00255/native/review_004.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/00255/native/overlay_004.png) |
| fresh WASM 99.90% | [RHWP](../assets/planet6897_20261203/final/claims/00255/wasm/raw_004.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/00255/wasm/pdf_004.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/00255/wasm/review_004.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/00255/wasm/overlay_004.png) |

### 05037 1쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.39% | [RHWP](../assets/planet6897_20261203/final/claims/05037/native/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/05037/native/pdf_001.png) | ![Native review](../assets/planet6897_20261203/final/claims/05037/native/review_001.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/05037/native/overlay_001.png) |
| fresh WASM 98.39% | [RHWP](../assets/planet6897_20261203/final/claims/05037/wasm/raw_001.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/05037/wasm/pdf_001.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/05037/wasm/review_001.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/05037/wasm/overlay_001.png) |

### 07612 52쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.96% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_052.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_052.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_052.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_052.png) |
| fresh WASM 99.98% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_052.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_052.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_052.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_052.png) |

### 07612 59쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_059.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_059.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_059.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_059.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_059.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_059.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_059.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_059.png) |

### 07612 66쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_066.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_066.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_066.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_066.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_066.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_066.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_066.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_066.png) |

### 07612 105쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_105.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_105.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_105.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_105.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_105.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_105.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_105.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_105.png) |

### 07612 118쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_118.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_118.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_118.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_118.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_118.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_118.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_118.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_118.png) |

### 07612 128쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_128.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_128.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_128.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_128.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_128.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_128.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_128.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_128.png) |

### 07612 152쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_152.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_152.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_152.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_152.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_152.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_152.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_152.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_152.png) |

### 07612 153쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_153.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_153.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_153.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_153.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_153.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_153.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_153.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_153.png) |

### 07612 154쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.81% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_154.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_154.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_154.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_154.png) |
| fresh WASM 98.83% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_154.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_154.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_154.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_154.png) |

### 07612 155쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_155.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_155.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_155.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_155.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_155.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_155.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_155.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_155.png) |

### 07612 161쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.78% | [RHWP](../assets/planet6897_20261203/final/claims/07612/native/raw_161.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/native/pdf_161.png) | ![Native review](../assets/planet6897_20261203/final/claims/07612/native/review_161.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/07612/native/overlay_161.png) |
| fresh WASM 98.74% | [RHWP](../assets/planet6897_20261203/final/claims/07612/wasm/raw_161.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/07612/wasm/pdf_161.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/07612/wasm/review_161.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/07612/wasm/overlay_161.png) |

### 208156 10쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/208156/native/raw_010.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/native/pdf_010.png) | ![Native review](../assets/planet6897_20261203/final/claims/208156/native/review_010.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/208156/native/overlay_010.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/208156/wasm/raw_010.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/wasm/pdf_010.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/208156/wasm/review_010.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/208156/wasm/overlay_010.png) |

### 208156 13쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.23% | [RHWP](../assets/planet6897_20261203/final/claims/208156/native/raw_013.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/native/pdf_013.png) | ![Native review](../assets/planet6897_20261203/final/claims/208156/native/review_013.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/208156/native/overlay_013.png) |
| fresh WASM 99.24% | [RHWP](../assets/planet6897_20261203/final/claims/208156/wasm/raw_013.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/wasm/pdf_013.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/208156/wasm/review_013.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/208156/wasm/overlay_013.png) |

### 208156 14쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/208156/native/raw_014.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/native/pdf_014.png) | ![Native review](../assets/planet6897_20261203/final/claims/208156/native/review_014.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/208156/native/overlay_014.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/208156/wasm/raw_014.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/wasm/pdf_014.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/208156/wasm/review_014.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/208156/wasm/overlay_014.png) |

### 208156 17쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.77% | [RHWP](../assets/planet6897_20261203/final/claims/208156/native/raw_017.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/native/pdf_017.png) | ![Native review](../assets/planet6897_20261203/final/claims/208156/native/review_017.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/208156/native/overlay_017.png) |
| fresh WASM 98.76% | [RHWP](../assets/planet6897_20261203/final/claims/208156/wasm/raw_017.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/wasm/pdf_017.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/208156/wasm/review_017.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/208156/wasm/overlay_017.png) |

### 208156 18쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.06% | [RHWP](../assets/planet6897_20261203/final/claims/208156/native/raw_018.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/native/pdf_018.png) | ![Native review](../assets/planet6897_20261203/final/claims/208156/native/review_018.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/208156/native/overlay_018.png) |
| fresh WASM 98.06% | [RHWP](../assets/planet6897_20261203/final/claims/208156/wasm/raw_018.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/208156/wasm/pdf_018.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/208156/wasm/review_018.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/208156/wasm/overlay_018.png) |

### own_table_pushes_line 3쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 98.77% | [RHWP](../assets/planet6897_20261203/final/claims/own_table_pushes_line/native/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/own_table_pushes_line/native/pdf_003.png) | ![Native review](../assets/planet6897_20261203/final/claims/own_table_pushes_line/native/review_003.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/own_table_pushes_line/native/overlay_003.png) |
| fresh WASM 98.74% | [RHWP](../assets/planet6897_20261203/final/claims/own_table_pushes_line/wasm/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/own_table_pushes_line/wasm/pdf_003.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/own_table_pushes_line/wasm/review_003.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/own_table_pushes_line/wasm/overlay_003.png) |

### page_opening_host_below_table 2쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/pdf_002.png) | ![Native review](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/review_002.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/overlay_002.png) |
| fresh WASM 98.99% | [RHWP](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/pdf_002.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/review_002.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/overlay_002.png) |

### page_opening_host_below_table 3쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/pdf_003.png) | ![Native review](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/review_003.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/overlay_003.png) |
| fresh WASM 99.94% | [RHWP](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/pdf_003.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/review_003.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/wasm/overlay_003.png) |

### paragraph_top_offset_origin 3쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/native/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/native/pdf_003.png) | ![Native review](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/native/review_003.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/native/overlay_003.png) |
| fresh WASM 99.05% | [RHWP](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/wasm/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/wasm/pdf_003.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/wasm/review_003.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/wasm/overlay_003.png) |

### table_host_paper_band 2쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/pdf_002.png) | ![Native review](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/review_002.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/overlay_002.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/raw_002.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/pdf_002.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/review_002.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/overlay_002.png) |

### table_host_paper_band 3쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/pdf_003.png) | ![Native review](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/review_003.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/overlay_003.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/pdf_003.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/review_003.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/table_host_paper_band/wasm/overlay_003.png) |

### top_caption_picture_next_page 3쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/pdf_003.png) | ![Native review](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/review_003.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/overlay_003.png) |
| fresh WASM 100.00% | [RHWP](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/raw_003.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/pdf_003.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/review_003.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/overlay_003.png) |

### top_caption_picture_next_page 4쪽

| 출력 | raw | review | overlay |
| --- | --- | --- | --- |
| Native 99.90% | [RHWP](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/raw_004.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/pdf_004.png) | ![Native review](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/review_004.png) | ![Native overlay](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/overlay_004.png) |
| fresh WASM 99.90% | [RHWP](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/raw_004.png) · [한컴 Print](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/pdf_004.png) | ![fresh WASM review](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/review_004.png) | ![fresh WASM overlay](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/wasm/overlay_004.png) |

## Merge 후 contributor PR comment 계획

표가 포함된 문단에서 그림과 앵커 줄을 올바르게 배치하고, 저장 원점에 맞게 다음 쪽으로 이어지도록 개선해 주셨습니다.
교육자료는 한컴 Print와 같은 18쪽입니다. 같은 원본을 다시 인쇄해 확인한 뒤, 남아 있던 표 아래 여백, 인라인 도형 위치, 기호 글꼴 전진폭, 불투명 BMP 인쇄 띠를 메인터너 보정했습니다.

통합 PR 병합과 devel의 증적 파일을 확인한 뒤 아래 쪽을 게시한다. 기준은 데스크톱 한컴 2020 또는 2024 Hancom PDF Print다.

| 입력 | 쪽 | 출력 | raw 실루엣 | 증적 |
| --- | ---: | --- | ---: | --- |
| 00255 | 4 | native | 99.90% | [review](../assets/planet6897_20261203/final/claims/00255/native/review_004.png) · [overlay](../assets/planet6897_20261203/final/claims/00255/native/overlay_004.png) |
| 05037 | 1 | wasm | 98.39% | [review](../assets/planet6897_20261203/final/claims/05037/wasm/review_001.png) · [overlay](../assets/planet6897_20261203/final/claims/05037/wasm/overlay_001.png) |
| page_opening_host_below_table | 3 | native | 100.00% | [review](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/review_003.png) · [overlay](../assets/planet6897_20261203/final/claims/page_opening_host_below_table/native/overlay_003.png) |
| top_caption_picture_next_page | 4 | native | 99.90% | [review](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/review_004.png) · [overlay](../assets/planet6897_20261203/final/claims/top_caption_picture_next_page/native/overlay_004.png) |
| own_table_pushes_line | 3 | native | 98.77% | [review](../assets/planet6897_20261203/final/claims/own_table_pushes_line/native/review_003.png) · [overlay](../assets/planet6897_20261203/final/claims/own_table_pushes_line/native/overlay_003.png) |
| paragraph_top_offset_origin | 3 | native | 100.00% | [review](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/native/review_003.png) · [overlay](../assets/planet6897_20261203/final/claims/paragraph_top_offset_origin/native/overlay_003.png) |
| table_host_paper_band | 2 | native | 100.00% | [review](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/review_002.png) · [overlay](../assets/planet6897_20261203/final/claims/table_host_paper_band/native/overlay_002.png) |
| 208156 | 10 | native | 100.00% | [review](../assets/planet6897_20261203/final/claims/208156/native/review_010.png) · [overlay](../assets/planet6897_20261203/final/claims/208156/native/overlay_010.png) |
| 208156 | 10 | wasm | 100.00% | [review](../assets/planet6897_20261203/final/claims/208156/wasm/review_010.png) · [overlay](../assets/planet6897_20261203/final/claims/208156/wasm/overlay_010.png) |

## 원 PR 대조

제출 TSV에서 후보 점수가 낮아 보인 조건은 원 PR head를 같은 원본·한컴 Print PDF·글꼴 프로그램·래스터 설정으로 다시 출력했다. 이 재측정에서 후보의 페이지별 표시값 하락은 0쪽이다. 원 PR 첨부값과 새 기준으로 출력한 값의 차이도 비교 기록에 보존했다.

| 입력 | 출력 | 대조 쪽수 | 상승 | 하락 | 원 head 재측정 |
| --- | --- | ---: | ---: | ---: | --- |
| 00255 | Native | 4 | 1 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/native/00255.tsv) |
| 05037 | Native | 4 | 3 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/native/05037.tsv) |
| 07612 | Native | 206 | 28 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/native/07612.tsv) |
| 208156 | Native | 18 | 4 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/native/208156.tsv) |
| moved_table_tail_line | Native | 4 | 1 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/native/moved_table_tail_line.tsv) |
| tac_table_after_decoration | Native | 4 | 3 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/native/tac_table_after_decoration.tsv) |
| top_caption_picture_next_page | Native | 6 | 2 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/native/top_caption_picture_next_page.tsv) |
| 00255 | fresh WASM | 4 | 1 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/00255.tsv) |
| 07612 | fresh WASM | 206 | 28 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/07612.tsv) |
| 208156 | fresh WASM | 18 | 4 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/208156.tsv) |
| moved_table_tail_line | fresh WASM | 4 | 1 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/moved_table_tail_line.tsv) |
| own_table_pushes_line | fresh WASM | 3 | 0 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/own_table_pushes_line.tsv) |
| page_opening_host_below_table | fresh WASM | 3 | 0 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/page_opening_host_below_table.tsv) |
| paragraph_top_offset_origin | fresh WASM | 3 | 0 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/paragraph_top_offset_origin.tsv) |
| top_caption_picture_next_page | fresh WASM | 6 | 2 | 0 | [TSV](../assets/planet6897_20261203/final/original-compare/9708/wasm/top_caption_picture_next_page.tsv) |

[원 PR 제출 TSV와 동일 조건 재측정 기록](../assets/planet6897_20261203/final/original-compare/summary.json)

## 통합 검증

[통합 PR #9806 검토](pr_9806_review.md)에 코드 CI와 보호문서 전쪽 검증을 연결했다.

## #9806 후속 전쪽 대조

과거 점수 하락으로 표시된 쪽은 원 PR과 같은 독립 한컴 2020 Print를 다시 적용해 판독했다. 05037 응시원서에서는 실제 수신처 시작 위치 오차를 확인해, 다음 저장 줄을 단독으로 차지한 글자취급 표 앞의 본문 줄이 선두 공백에도 정렬 여분을 나누도록 보정했다. 표 발췌본 두 쪽은 원본 글꼴 공급을 복원해 WASM 100.00%로 검증했다.

1쪽 사진 칸 오른쪽 ㊞ 도장 안내의 점선 사각형은 한컴 Print에서 도장 주변까지만 보인다. Native 렌더 트리에서 후보와 devel의 안내 사각형 위치와 높이(160.9px)가 같고 해당 영역의 PNG도 일치했다. 기존 테두리 차이는 이번 보정 범위에서 제외했다.

| 원 PR | 제출 행 | 과거 수치보다 낮은 행 | 동일 조건에서 PNG가 같은 행 | 실제 하락 |
| --- | ---: | ---: | ---: | ---: |
| #9708 | 516 | 18 | 18 | 0 |

| 출력 | 원 PR 제출값 | devel 동일 조건 | 후속 후보 | review | overlay |
| --- | ---: | ---: | ---: | --- | --- |
| Native 1쪽 | 98.42% | 98.39% | 99.52% | ![Native review](../assets/pr9806_original_fidelity_20261203/direct/native/tac_table_after_decoration/review-001.png) | ![Native overlay](../assets/pr9806_original_fidelity_20261203/direct/native/tac_table_after_decoration/overlay-001.png) |
| fresh WASM 1쪽 | 98.36% | 98.41% | 99.53% | ![fresh WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/tac_table_after_decoration/review-001.png) | ![fresh WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/tac_table_after_decoration/overlay-001.png) |
| 표 아래 본문 원점 발췌본 · fresh WASM 2쪽 | 97.69% | 100.00% | 100.00% | ![fresh WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/page_opening_host_below_table/review-002.png) | ![fresh WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/page_opening_host_below_table/overlay-002.png) |
| 문단 상단 원점 발췌본 · fresh WASM 3쪽 | 97.71% | 100.00% | 100.00% | ![fresh WASM review](../assets/pr9806_original_fidelity_20261203/direct/wasm/paragraph_top_offset_origin/review-003.png) | ![fresh WASM overlay](../assets/pr9806_original_fidelity_20261203/direct/wasm/paragraph_top_offset_origin/overlay-003.png) |

[전쪽 TSV·PDF·후속 검증 기록](../assets/pr9806_original_fidelity_20261203/README.md)

### #9808 병합 후 기존 contributor 댓글 수정 계획

[기존 검토 댓글](https://github.com/edwardkim/rhwp/pull/9708#issuecomment-7377051391)에 후속 병합 SHA로 확인한 최신 수치와 해당 원 PR의
review·overlay 12장을 반영한다. #9806 당시의 설명과 그림은 이력으로 보존한다.
[후속 통합 검토](pr_9808_review.md)
