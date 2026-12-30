# 원본과 추가 대조 문서

2026년 12월 31일 `c28c1d7b6e`를 새로 빌드하고 한컴 PDF를 96dpi로 그려
[전쪽 수치](scores.tsv)를 대조했다. 점수는 Visual Sweep의 색상 경계 보정 전
2px 이웃 실루엣이다. 기본 대조 102건과 분리한 6종이며 출력 경로별 282쪽이다.

| 입력 | 인쇄 기준 | 쪽수 | Native 최저 | fresh WASM 최저 |
|---|---|---:|---:|---:|
| 5G 주파수 보도자료 | 한컴 2024 | 5 | [99.82%](spectrum/native/silhouette.tsv) | [99.82%](spectrum/wasm/silhouette.tsv) |
| 통계청 업무계획 | [한컴 2020](2024work-print.json) | 26 | [99.06%](w24/native/silhouette.tsv) | [99.09%](w24/wasm/silhouette.tsv) |
| 방과후학교 | 한컴 2024 | 13 | [99.94%](afterschool/native/silhouette.tsv) | [98.67%](afterschool/wasm/silhouette.tsv) |
| 연구 보고서 613 | 한컴 2024 | 69 | [98.60%](research-613/native/silhouette.tsv) | [98.57%](research-613/wasm/silhouette.tsv) |
| 캄보디아 공무원 교육 | 한컴 2020 | 165 | [99.82%](cambodia/native/silhouette.tsv) | [99.82%](cambodia/wasm/silhouette.tsv) |
| 수식 문서 505 | [한컴 2024 추가 진단](505-print.json) | 4 | [100.00%](505/native/silhouette.tsv) | [100.00%](505/wasm/silhouette.tsv) |

`base`는 최초 devel, `source11180`은 원본 두 보고서의 원 PR 재실행이다.
`before_correction`은 #11200을 합쳐 본 중간 트리, `candidate`는 최종 코드다.
빈칸은 해당 비교가 없는 경우다. 각 문서 폴더에 경로별로 나란히 비교한 그림과 겹침 그림을 넣었다.

- 5G [2쪽](spectrum/native/review_002.png)과 [4쪽](spectrum/wasm/review_004.png)에서 줄이 나뉘는 위치를 바로잡았다.
  613의 [첫 표](research-613/native/review_001.png)는 표 앞의 독립된 줄을 보존한다.
  방과후학교 [표지](afterschool/wasm/review_001.png)의 배치는 유지된다.
  [저장 줄 분석과 글꼴 선언](../../../../tech/investigations/integration_11148_11193_20261230/inline-prefix-and-controls.md)에
  통계청 [목차](w24/wasm/review_003.png)와 [글머리표](w24/native/review_025.png)의 대조 조건도 기록했다.
- 캄보디아 보고서는 원 PR이 포함한 선행 커밋 `7cb1568a80`을 복원했다.
  [42쪽](cambodia/wasm/review_042.png) 주석과 [117쪽](cambodia/native/review_117.png) 표의 위치를 확인했다.
  원본 BMP의 인쇄 색을 유지하는 `--print-bmp-full-color`를 기준판과 원 PR, 후보에 똑같이 적용했다.
  기본 그림 변환으로는 106·159쪽의 색이 바뀌므로 [106쪽](cambodia/native/review_106.png)과 [159쪽](cambodia/wasm/review_159.png)을 따로 대조했다.
- 505는 [3쪽](505/native/review_003.png)과 [4쪽](505/wasm/review_004.png)의 수식 정렬을 확인했다.
  기존 두 인쇄본의 실제 생성기는 한글 2022다. 새 2024 인쇄본은 MCP가 스크립트를 비활성화했고
  원본의 기본 스크립트에는 본문이 없었다. 네 쪽을 96dpi로 비교해 이전 인쇄본과 같은 것을 확인했다.
  별도 진단에만 사용했으며 전처리 없는 보호문서 정본으로 등록하지 않았다.
