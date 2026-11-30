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
