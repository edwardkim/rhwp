# #7642 다중 행 PILE과 위아래 첨자의 인쇄 대조

10월 시험지 16쪽의 식에 빈 행이 있다. 한컴 2024 Print에서 위첨자 5와 아래첨자 3의 기준선이 16.56pt 떨어져 있다. 96 DPI에서는 22.08px다. [실제 시험지의 글자 원점](all-13-p16.tsv)과 [합성 대조식 21개의 원점](baselines.tsv)을 분리했다. 표의 좌표는 PDF의 좌상단에서 아래로 잰 pt 값이다. 해당 항목을 측정하지 않은 칸은 `NA`로 표시했다.

## 시험지

- `tests/fixtures/verified_exam_source_pages.tsv`의 all-13은 `samples/3-10월_교육_통합_2022.hwpx`와 `pdf/issue7642-equation-print/equation-12-3-10월_교육_통합_2022-hwpx-print-2024.pdf`의 18쪽을 연결한다. 원본 해시는 `f37246219339c8900b19f3da65afc105fbf6823afe5f2bb357a7e4c2b14b0314`, PDF 해시는 `a0cd2d828682a4eb6baae60d7d9d1409b04c7665213030063ccf1ae1a6d135ce`다.
- `mydocs/working/task_m100_7642_stage78.md`에 이 PDF의 한컴 2024 Print 경로가 기록돼 있다. 해당 PDF의 출력 제품 빌드 번호는 확인되지 않았다.
- 16쪽 오른쪽 30번의 원본 수식 ID는 `1117228478`이다. 9pt D01에 같은 수식 문자열과 글꼴 HYhwpEQ, Equation Version 60, BaseUnit 900, 저장 폭 17542, 높이 2460, 기준선 65를 사용했다. 시험지에서 첫 대괄호와 첨자를 포함하는 19자 구간은 한 번만 나온다.

## 한컴에서 독립 인쇄한 합성 대조식

| 자료 | 입력 | 한컴 2024 Print | 대조식 수 |
|---|---|---|---:|
| 9pt | [HWPX](../../../../tests/fixtures/issue7642/pile-delimiter-controls-9pt.hwpx) | [PDF](../../../../pdf/issue7642-equation-print/pile-delimiter-controls-9pt-2024.pdf) | 12 |
| 18pt | [HWPX](../../../../tests/fixtures/issue7642/pile-delimiter-controls-18pt.hwpx) | [PDF](../../../../pdf/issue7642-equation-print/pile-delimiter-controls-18pt-2024.pdf) | 9 |

두 입력은 본문인 `Contents/section0.xml`에 수식과 행 번호를 배치했다. 나머지 11개 ZIP 항목은 저장소의 `tests/fixtures/pr7600-equation-font-frame/equation-font-frame-roles-hcr.hwpx`와 바이트 단위로 일치한다. 두 입력의 저장 버전 필드는 12.0.0.535다. 2026년 12월 12일 두 파일을 한컴 2024 13.0.0.4225에서 Hancom PDF 1.3.0.550으로 한 쪽씩 인쇄했다. [출력 영수증에서 확인한 값과 파일 해시](print.tsv)에 Print method 0과 1-up을 기록했다. 18pt 대조식은 BaseUnit과 저장 폭·높이를 두 배로 했다. HWPX의 미리보기는 원래 양식에서 온 것으로 본문 검토에는 실제 문서와 인쇄본을 사용한다.

| 구간 | 9pt 기준선 간격 | 18pt 기준선 간격 |
|---|---:|---:|
| D01 시험지의 첫 괄호 | 16.54785 | — |
| D02 대괄호 안의 `PILE{#}` | 16.54785 | 33.21562 |
| D03 PILE 생략 | 6.23541 | 12.59076 |
| D04 `PILE{##}` | 26.98021 | 53.84049 |
| D07 `PILE{A#B}` | 16.54788 | 33.21564 |
| D08 `PILE{}` | 6.23541 | — |
| D12 소괄호 안의 `PILE{#}` | 16.54790 | 33.21560 |
| D13 단일 분수 | — | 35.85360 |

9pt의 D05와 D06은 비어 있는 행을 각각 뒤와 앞에 둔다. D09부터 D11은 첨자가 없거나 하나뿐이므로 쌍의 간격을 비워 뒀다. 9pt 대괄호의 왼쪽 조각 E100과 E103 사이 간격은 D02에서 10.31243pt, D04에서 20.62487pt다. 두 값의 차 10.31244pt가 한 행이 더 차지한 거리다. 이 값과 위아래 첨자의 간격은 측정 대상이 다르다.

## 좌표 재확인

이 디렉터리에서 다음 명령으로 인쇄본의 문자별 원점을 읽을 수 있다.

저장소 루트에서 실행한다.

```bash
for size in 9pt 18pt
do
  mutool draw -F stext -o - "pdf/issue7642-equation-print/pile-delimiter-controls-$size-2024.pdf" 1
done
```

MuPDF 1.21.1에서 HCRDotum의 행 번호 D01 등으로 수식을 구분하고 HyhwpEQ의 문자별 원점을 확인했다. 이 인쇄본에서 아래첨자 3은 U+E036, 위첨자 5는 U+E038이다. 같은 대괄호 뒤의 첫 번째 쌍을 선택했다. 아래첨자의 y에서 위첨자의 y를 빼면 표의 간격을 얻는다. D01에서 뒤따르는 적분의 첨자는 제외한다. 이 측정은 인쇄본의 글자 위치를 보여 준다. 신규 엔진의 쪽별 일치율과 렌더링 결과는 별도 검증 대상이다.
