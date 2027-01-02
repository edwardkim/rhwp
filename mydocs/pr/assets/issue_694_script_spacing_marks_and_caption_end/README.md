# 문서 이슈 #694·#622·#708 — 첨자 자간, 결합 기호 폭, 나뉜 표의 캡션, 그림 옆 문단

96 DPI, `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣 일치율). 수정 전은 devel `7f027257af`이다.
입력은 세 보고서에서 결함이 있던 쪽을 잘라 한글 2020으로 저장한 HWP다. 첫 견본은 제목 글꼴을 한컴바탕으로 바꿨고
`signboard-tables-caption-carry`는 그림을 뺐다. 기준 PDF의 Creator는 `Hwp 2020 11.0.0.9172`이다.

| 견본 | 쪽 | 수정 전 Native | Native | fresh WASM |
| --- | --- | --- | --- | --- |
| `green-growth-cover-subscript` | 1 | 83.52% | 100.00% | 100.00% |
| `energy-survey-combining-marks` | 1 | 93.24% | 99.96% | 99.98% |
| `energy-survey-combining-marks` | 2 | 98.22% | 99.97% | 99.91% |
| `energy-survey-combining-marks` | 3 | 99.93% | 99.93% | 99.80% |
| `signboard-split-table-caption` | 1 | 쪽수가 4쪽이라 비교 불가 | 100.00% | 100.00% |
| `signboard-split-table-caption` | 2 | 쪽수가 4쪽이라 비교 불가 | 100.00% | 100.00% |
| `signboard-split-table-caption` | 3 | 쪽수가 4쪽이라 비교 불가 | 100.00% | 100.00% |
| `signboard-tables-caption-carry` | 1 | 100.00% | 100.00% | 100.00% |
| `signboard-tables-caption-carry` | 2 | 100.00% | 100.00% | 100.00% |
| `signboard-tables-caption-carry` | 3 | 82.30% | 100.00% | 100.00% |
| `signboard-tables-caption-carry` | 4 | 20.69% | 100.00% | 100.00% |
| `signboard-tables-caption-carry` | 5 | 99.96% | 99.96% | 99.96% |
| `signboard-survey-picture-lane` | 1 | 91.88% | 100.00% | 100.00% |
| `signboard-survey-title-spaces` | 1 | 82.10% | 99.98% | 99.98% |

`original-694`·`original-622`·`original-708` TSV는 자르지 않은 원본을 이 PC의 한글 2020(11.0.0.1623) 인쇄본과 비교한 값이다.
`native/handbook_silhouette.tsv`는 편람 383쪽 결과다.
