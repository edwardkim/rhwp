# #9620 분할 표 뒤 문단 편집 검증

[이슈 #9620](https://github.com/edwardkim/rhwp/issues/9620)의 삽입, 한 문단 지우기, 여러 문단 지우기를 확인했다. 검증에 사용한 코드는 `3d2fab59eb699821240b6989523c3b1af8a02598`다. 인쇄본과 비교할 때 96 DPI, 호환 조판 2022, 색상 경계 보정 전 2px 실루엣 일치율을 사용했다.

## hwpx_sample2.hwp

편집 대상은 구역 0의 문단 75다. 앞 표의 종료 조각과 같은 쪽인 9쪽에서 저장 첫 줄 원점 39,884 HWPUNIT을 유지했다. 삽입은 첫머리에 ‘가’를 넣고, 한 문단 지우기는 ‘가나다’를 삽입한 같은 세션에서 앞 두 글자를 지웠다. 여러 문단 지우기는 문단 75 첫머리에서 문단 76의 앞 두 글자까지 지워 ‘모바일 신청방법’을 남겼다.

여러 문단 지우기에서 뒤 표의 시작이 한 줄 위로 이동한다. 첫 조각은 새 본문 높이에 맞춰 ‘유의사항’ 줄까지 소비하고, 10쪽의 이어받기 조각은 ‘모바일청약은’으로 시작한다. 이어받기 조각이 소비한 끝 좌표로 후속 본문의 저장 원점을 이어서 갱신했다. ‘현장방문 신청방법’, 다음 표와 그림은 10쪽에서 순서와 상대 간격을 유지한다. HWP와 HWPX로 각각 두 번 저장하고 다시 열었으며, 실행 취소와 다시 실행의 HWP 바이트가 각 단계의 원래 바이트와 일치했다.

| 편집 | 한컴 2024 Print | Native 전쪽 TSV | fresh WASM 전쪽 TSV | 대표 비교 |
| --- | --- | --- | --- | --- |
| 글자 삽입 | [29쪽](../../../../../../pdf/issue-9620/sample2-insert-2024.pdf) | [최저 98.89%](tsv/sample2-insert-native.tsv) | [최저 98.91%](tsv/sample2-insert-wasm.tsv) | [9쪽](png/sample2-insert-p09.png) |
| 한 문단 지우기 | [29쪽](../../../../../../pdf/issue-9620/sample2-single-2024.pdf) | [최저 98.89%](tsv/sample2-single-native.tsv) | [최저 98.91%](tsv/sample2-single-wasm.tsv) | [9쪽](png/sample2-single-p09.png) |
| 여러 문단 지우기 | [29쪽](../../../../../../pdf/issue-9620/sample2-multi-2024.pdf) | [최저 98.89%](tsv/sample2-multi-native.tsv) | [최저 98.91%](tsv/sample2-multi-wasm.tsv) | [9쪽](png/sample2-multi-p09.png) · [10쪽](png/sample2-multi-p10.png) |

여러 문단 지우기의 Native와 fresh WASM 일치율은 9쪽에서 각각 99.98%, 10쪽에서 각각 100.00%였다. [인쇄 영수증·입력 해시](sample2-verification.json) · [증적 해시](sample2-SHA256SUMS)

## sme_announcement_split_table_successor.hwpx

구역 0 문단 15의 저장 첫 줄은 세 편집 경로 모두 31,273 HWPUNIT에 남았다. 한컴 2020 Print와 Native·fresh WASM의 46쪽 모두를 대조했다. Native와 fresh WASM 모두 최저 98.37%였고, 표 아래의 편집 문단이 놓인 4쪽은 모두 100.00%였다.

| 편집 | 한컴 2020 Print | Native 전쪽 TSV | fresh WASM 전쪽 TSV | 4쪽 비교 |
| --- | --- | --- | --- | --- |
| 글자 삽입 | [46쪽](../../../../../../pdf/issue-9620/sme-insert-2020.pdf) | [TSV](tsv/sme-insert-native.tsv) | [TSV](tsv/sme-insert-wasm.tsv) | [PNG](png/sme-insert-p04.png) |
| 한 문단 지우기 | [46쪽](../../../../../../pdf/issue-9620/sme-single-2020.pdf) | [TSV](tsv/sme-single-native.tsv) | [TSV](tsv/sme-single-wasm.tsv) | [PNG](png/sme-single-p04.png) |
| 여러 문단 지우기 | [46쪽](../../../../../../pdf/issue-9620/sme-multi-2020.pdf) | [TSV](tsv/sme-multi-native.tsv) | [TSV](tsv/sme-multi-wasm.tsv) | [PNG](png/sme-multi-p04.png) |

[인쇄 영수증·입력 해시](sme-verification.json) · [증적 해시](sme-SHA256SUMS)

## kaf_table_section.hwp

구역 1 문단 9의 저장 첫 줄은 세 편집 경로 모두 42,210 HWPUNIT에 남았고, 19쪽에서 앞 표의 마지막 조각 아래에 놓였다. 44쪽이 모두 보존됐다. 세 편집본의 19쪽은 Native와 fresh WASM 모두 100.00%였다.

| 편집 | 한컴 2020 Print | Native 전쪽 TSV | fresh WASM 전쪽 TSV | 19쪽 비교 |
| --- | --- | --- | --- | --- |
| 글자 삽입 | [44쪽](../../../../../../pdf/issue-9620/kaf-insert-2020.pdf) | [TSV](tsv/kaf-insert-native.tsv) | [TSV](tsv/kaf-insert-wasm.tsv) | [PNG](png/kaf-insert-p19.png) |
| 한 문단 지우기 | [44쪽](../../../../../../pdf/issue-9620/kaf-single-2020.pdf) | [TSV](tsv/kaf-single-native.tsv) | [TSV](tsv/kaf-single-wasm.tsv) | [PNG](png/kaf-single-p19.png) |
| 여러 문단 지우기 | [44쪽](../../../../../../pdf/issue-9620/kaf-multi-2020.pdf) | [TSV](tsv/kaf-multi-native.tsv) | [TSV](tsv/kaf-multi-wasm.tsv) | [PNG](png/kaf-multi-p19.png) |

새 한컴 2020 인쇄본의 31쪽에는 #9386 검토에서 확인한 CID 글꼴 참조 오류가 재현됐다. 그 쪽의 Native와 fresh WASM 일치율은 95.74%, 95.82%였다. 내용이 동일한 31쪽을 유효한 최초 한컴 2020 Print로 다시 대조해 각각 98.84%, 98.79%를 확인했다. [#9386 인쇄본 조사](../../../planet6897_20261125/kaf-print-repair/README.md#31쪽-기준-pdf-확인) · [유효한 독립 인쇄본](../../../../../../pdf/issue9000/kaf_table_section-2020.pdf) · [인쇄 영수증·입력 해시](kaf-verification.json) · [증적 해시](kaf-SHA256SUMS)
