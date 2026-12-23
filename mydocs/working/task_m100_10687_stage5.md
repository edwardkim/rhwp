# 차트 변환본의 인쇄·화면 및 반복 저장 대조

Issue: #10687

2026-12-23 · [구현 계획](../plans/task_m100_10687_impl.md) · [한컴 실측](task_m100_10687_stage1.md) · [두 저장 형식](task_m100_10687_stage2.md) · [표식 판정](task_m100_10687_stage3.md) · [편집창](task_m100_10687_stage4.md)

## 원본과 변환본

[공개 표본](../../samples/chart/README.md)에서 5종의 HWP·HWPX를 한컴에서 직접 인쇄했다. [원본 10개와 인쇄본의 해시](assets/issue10687/original-print.tsv)를 기록했다. 한컴에서 다른 종류로 바꾼 인쇄본은 앞 단계의 [변환 기록](assets/issue10687/hancom-print.tsv)에 있다. 세 종류는 원본을 그대로 인쇄한 결과와 해당 종류로 바꾼 결과의 화면이 같아 같은 기준 PDF를 사용한다.

모두 한 쪽이다. PDFium 96 dpi, 호환 설정 2022, 2px 실루엣 원점수로 최저값을 비교했다. [원본 10쪽](assets/issue10687/controls.tsv)과 [변환본 12쪽](assets/issue10687/final.tsv)의 PNG 해시도 대조했다. 6방향을 두 형식에 적용한 12개 모두 같은 종류의 원본과 각 렌더러의 점수와 PNG가 같다. 아래 비교 그림은 왼쪽부터 한컴, Native Skia, 최적화한 브라우저 WASM 순이다.

| 목표 종류 | 변환본 수 | Native | WASM | 비교 |
| --- | ---: | ---: | ---: | --- |
| 묶은 세로 막대 | 4 | 99.61% | 99.84% | [가로 → 세로](assets/issue10687/bar-col.png) |
| 묶은 가로 막대 | 4 | 99.86% | 99.75% | [세로 → 가로](assets/issue10687/col-bar.png) |
| 꺾은선 | 4 | 97.85% | 97.99% | [가로 → 꺾은선](assets/issue10687/bar-line.png) |

[Native 변환본](assets/issue10687/raw/native/conversion/) · [WASM 변환본](assets/issue10687/raw/wasm/conversion/) · [Native 원본](assets/issue10687/raw/native/controls/) · [WASM 원본](assets/issue10687/raw/wasm/controls/)

### 표시 차이와 판정

- [표식 수정 전 변환본](assets/issue10687/initial.tsv)에서 꺾은선 점수는 Native 97.90%, WASM 98.07%였다. 그래프의 점 12개와 범례의 점 3개가 불필요하게 그려졌다. 이를 없애니 점수는 각각 0.05%p와 0.08%p 낮아졌지만 한컴의 표식 설정을 지키고 원래 꺾은선의 화면과 일치한다.
- [기준 devel과 후보의 SVG 40개](assets/issue10687/svg-control.tsv) 중 한컴에서 꺾은선으로 바꾼 4개와 rhwp에서 바꾼 4개에만 그 차이가 있다. 원본 10개의 [표식 수정 전 렌더링](assets/issue10687/pilot.tsv)과 최종 렌더링이 일치한다.
- 일반 꺾은선에서 가로축의 항목 이름은 한컴보다 위에 있고 그래프 오른쪽 끝도 왼쪽에 있다. 표식이 있는 대조군에서는 점의 크기도 작다. [표식이 있는 꺾은선](assets/issue10687/markers-original.png)은 96.70%와 96.89%, [표식이 있는 누적 꺾은선](assets/issue10687/stacked-markers-original.png)은 97.10%와 97.31%다. 두 그림은 한컴과 Native를 대조했다. 독립 인쇄본은 [일반](../../pdf/issue10687/markers-2020.pdf)과 [누적](../../pdf/issue10687/stacked-markers-2020.pdf)으로 구분한다.
- 원본과 변환본 모두 [새 검사 등록 하한](../manual/pr_review/visual_fixture_evidence.md)은 충족했다. 꺾은선의 기존 표시 차이는 [쪽별 제출 기준](../manual/verification/visual_verification_governance.md) 98%에 못 미친다. 점수를 근거로 해당 차이를 면제하거나 기준을 변경하지 않았다.

## 저장과 다시 편집

1. [저장 구조 48개](assets/issue10687/xml-retention.tsv)는 같은 형식으로 저장한 첫 결과와 두 번째 결과, 반대 형식으로 저장한 결과 총 36개 파일에서 읽었다. 중첩 OLE의 루트 CLSID와 나머지 스트림 두 개가 유지됐다. 계열 번호·순서, 계열명, 범주와 값, 범례와 데이터 레이블, 원래 축 ID와 수식 9개를 확인했다. 축 위치는 목표 종류에 맞게 바뀐다. 별도 차트 XML이 있으면 두 표현을 모두 확인했다.
2. [최적화 WASM에서 저장 후 다시 연 결과 48개](assets/issue10687/wasm-roundtrip.tsv)는 6방향 × 입력 2형식 × 출력 2형식 × 반복 2회다. 각 경우에서 종류와 첫 값 7.25, 계열 3개, 데이터 12개를 확인했다. 시험 적용이 원본을 바꾸지 않는지도 확인했다.
3. [공개 API 회귀 검사](../../tests/cases/issue_10687_chart_conversion.rs)는 종류와 값의 복원, 형식별 반복 저장, 공유 원본의 분리, 지원하지 않는 요청 거부, 희소 값과 표식을 검사한다. 표식이 있는 정상 대조군을 함께 검사하며 픽셀 좌표나 SVG 해시를 기대값으로 고정하지 않았다.
