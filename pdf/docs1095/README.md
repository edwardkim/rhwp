# 평가표의 기준 줄과 가점 표 간격 검증

[문서 이슈 #1095](https://github.com/planet6897/rhwp-issue-docs/issues/1095)의
[10607.hwp](../../samples/docs1095/10607.hwp)는
[원본](https://github.com/planet6897/rhwp-issue-docs/blob/797b427d1ba1f769fe6e34dbf2b1f0b7296d4dfa/sweep100k/s13_table-table-overlap/10607.hwp)과
Git blob `5e07b54b2db968b43aecb6a834438d7fb4df9194`가 같다.
스크립트를 비활성화하고 한컴 2020 11.0.0.9172에서 [40쪽 인쇄본](10607-2020.pdf)을 만들었다.
Hancom PDF 1.3.0.550, `hancom2020_pdf_driver_one_up`, 인쇄 방법 0, 작업 ID `dabbe30a-4f6c-4492-a69d-0e4243620e49`다.

2026-12-17 KST, 기준 `5f84083f1e`, 후보 `f7f6ced6f0`. 한컴 2020 인쇄본에 대응하는
`scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`으로 측정했다.
표의 값은 색상 경계 보정 전 2px 실루엣 일치율(`silhouette_raw_match_percent`)이다.

| 쪽 | 기준 Native | [후보 Native](10607-native.tsv) | [후보 fresh WASM](10607-wasm.tsv) |
|---|---:|---:|---:|
| 32 | 92.76% | [99.70%](10607-native-032.png) | [99.91%](10607-wasm-032.png) |
| 37 | 76.67% | [99.85%](10607-native-037.png) | [99.85%](10607-wasm-037.png) |
| 40쪽 중 최저 | 76.67% | 98.74% | 98.75% |

32쪽은 308번 문단 끝 29330 HU에 표의 바깥 상자 26551 HU를 더하면 309번 문단의 저장 줄 55881 HU가 된다.
`typeset.rs`가 이 줄을 표 아래에 예약하고 `layout.rs`가 같은 줄을 주석의 선행 줄과 그림의 문단 기준으로 사용한다.
마지막 점수 그림의 세로 오프셋은 −6400 HU다. 인쇄본처럼 다섯 행에 그림이 하나씩 있고 주석 세 개가 표 아래에 이어진다.
확대하면 Native에서 그림 속 작은 숫자와 눈금이 인쇄본보다 옅다.

37쪽은 356번 표의 바깥 상자 끝이 357번 문단의 저장 줄 33956 HU와 같다.
`typeset/table/block/entry.rs`는 같은 단에서 앞 표가 이 줄까지 예약한 경우 확정된 점유 끝을
`HostPlacementConstraint`에 전달한다. 앞 간격을 다시 더하면 겹치지 않는 표를 아래로 민다.
두 괘선 사이의 원본 간격은 (140 + 2465 − 1416 + 140) HU로, 인쇄본의 약 18px와 일치한다.
앞 표가 후속 줄을 확정하지 않은 #10125의 충돌 하한은 유지한다.

[회귀 검사](../../tests/cases/docs_1095_table_host_origins.rs) 세 건은 최소 글꼴 환경에서
기준 라이브러리에 연결하면 모두 실패하고 후보에서는 모두 통과한다. 기준에서는 점수 그림이 첫 평가 행을 벗어나고
첫 주석이 표에 겹치며 가점 표 앞 간격이 22.61px다. 후보의 간격은 17.72px다.
