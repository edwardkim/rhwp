# #10191 긴 병합 표의 반복 측정

## 재현과 수정

제보 원본은 비공개다. 공개 fixture의 구조를 바탕으로 작성한
`samples/issue10191/nested-merged-clean.hwpx`는 190행×5열, 최대 27행을 걸치는
병합 셀 10개와 자리차지 중첩 표 55개를 가진 142쪽의 합성 문서다.
원본의 병합 셀 안 반복 측정 경로를 재현했다. 기준판 프로파일에서
`drain_block_table_continuation → row_cut_height_in_source_band →
reflow_block_cell_flow_in_cell → measure_table_for_row_frames`가 반복됐다.

기존 표 행 높이 원장의 borrow 소유 기간 안에서 표·스타일·호환 프로필·단 간격을
기준으로 전체 측정 결과와 측정 대상이 없는 결과를 재사용한다. 편집·새 조판에서
원장 수명이 끝나므로 이전 문서 상태의 값이 남지 않는다.

## 실제 동일 환경 측정

| 항목 | 기준 | 후보 |
|---|---:|---:|
| 페이지 | 142 | 142 |
| 조판 | 77,620.0ms | 3,060.6ms |
| 렌더 | 107,760.8ms | 57,295.5ms |
| 총 처리 | 185,397.6ms | 60,383.7ms |

Mac Native release, 1회 워밍업 후 1회 측정이며 다른 검증을 병행했다.
절대 시간은 참고값이다. 실제 출력 SVG 142개와 SHA-256 모두 동일하다.
제보자의 비공개 45쪽 문서 자체의 실측은 아직 없다.

[기준 측정](10191/base-bench.txt) · [후보 측정](10191/candidate-bench.txt) ·
[전쪽 동일성](10191/svg-parity.json)
