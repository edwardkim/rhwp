# #10361 Direct PDF 그림·벡터 지원

[지원 조건](../tech/direct_pdf_preflight.md)에 따라 단일 색조 흑백과
무조정 Pattern8x8 PNG, 확인된 JPEG 채움 워터마크, 중립 PCX 배경을
추가했다. 정적 SVG는 `vector_svg`가 켜진 경우에만 먼저 벡터를 시도한다.

| 확인한 범위 | 근거 |
| --- | --- |
| 기존 포크 반영 상태와 383쪽 편람 | [1단계](../working/task_m100_10361_stage1.md) |
| 흑백·격자·워터마크와 호스트 표시 | [2단계](../working/task_m100_10361_stage2.md) |
| PCX 디코드 | [3단계](../working/task_m100_10361_stage3.md) |
| 선택형 벡터와 기존 래스터 | [4단계](../working/task_m100_10361_stage4.md) |
| 회귀 11건, PDF 18개와 Poppler 대조 | [5단계](../working/task_m100_10361_stage5.md) |

연속 사각 보간, 혼합 채움, 분리되지 않은 그림자, 일부 화살촉과
14,400pt 초과 쪽은 기존 거절을 유지했다. 메타파일 쪽 배경과
추가 보정 조합은 미검증이다. [1단계](../working/task_m100_10361_stage1.md)의
편람 수치는 선행 빌드에서 측정했다. 최종 제출 SHA의 편람 대조는 PR에 기록한다.
