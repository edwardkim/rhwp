# 분할 표 HWP와 HWPX의 인쇄 대조 기준

같은 이름의 HWP와 HWPX를 따로 인쇄해 형식별 원본과 출력의 관계를 고정했다. [파일 해시와 한컴 인쇄 기록](print.tsv)은 2026년 12월 22일의 한컴 2024 13.0.0.4225 실행 결과다. 표의 모든 입력은 한 면에 한 쪽씩 인쇄했고, 실제 출력 드라이버는 Hancom PDF 1.3.0.550이다.

| 이슈 | 원본 | 한컴 2024 Print | 전체 쪽수 | 확인할 쪽 |
|---|---|---|---:|---|
| #1686 | [pr-1674.hwp](../../../../samples/pr-1674.hwp) | [PDF](../../../../pdf/issue1686/pr-1674-hwp-2024.pdf) | 35 | 3, 5, 7, 8, 27, 28 |
| #1686 | [pr-1674.hwpx](../../../../samples/hwpx/pr-1674.hwpx) | [PDF](../../../../pdf/issue1686/pr-1674-hwpx-2024.pdf) | 35 | 3, 5, 7, 8, 27, 28 |
| #7063 | [hwpx_sample2.hwpx](../../../../samples/hwpx_sample2.hwpx) | [PDF](../../../../pdf/issue7063/hwpx_sample2-hwpx-2024.pdf) | 29 | 8, 9, 19 |
| #7063 | [hwpx_sample2.hwp](../../../../samples/hwpx_sample2.hwp) | [PDF](../../../../pdf/issue7063/hwpx_sample2-hwp-2024.pdf) | 29 | 8, 9, 19 |

## 이전 자료의 적용 범위

기존 비교표의 `pr-1674-hwp-2020.pdf`와 `pr-1674-hwpx-2020.pdf`, `hwpx_sample2-hwpx-2020.pdf`는 Creator가 Hwp 2022인 출력이다. 이전 호환 모드의 수치를 해석할 때만 사용한다. 기존 2024 자료 중 형식이 파일명에 없거나 출력 빌드가 0.0.0.0인 자료는 이번 표와 분리한다.

이번 네 쌍은 #1686의 제목과 분할 표 뒤 본문, #7063의 다음 쪽 표를 포함한 제목 정렬을 확인하는 입력이다. #10555는 `artist_rights_act_comparison.hwp` 30쪽과 해당 문서의 한컴 2020 Print를 사용한다.
