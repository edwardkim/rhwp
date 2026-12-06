# #7798 해결 확인

[제보](https://github.com/edwardkim/rhwp/issues/7798)에 기록된 1행 표의 크기와 저장 줄 위치로 재현 문서를 만들고 96 DPI, 한글 2024 호환 모드에서 `rhwp export-render-tree`를 실행했다. [PR #8148](https://github.com/edwardkim/rhwp/pull/8148)의 직전 `a6e9d18fc1`과 직후 `2e087a5b4b` 사이에서 표와 뒤 본문의 위치가 바뀌었다. 검증 결과를 [종료 댓글](https://github.com/edwardkim/rhwp/issues/7798#issuecomment-7257229094)에 남겼다.

- [저장 줄 재현본](stored-ladder.hwpx)은 제보의 첫 줄부터 마지막 줄 끝까지의 좌표를 검사한다. 마지막 줄 끝 33,720 HWPUNIT과 위아래 안 여백 282 HWPUNIT의 합은 34,002 HWPUNIT이다. 새 조판이 적용되면 표 높이 453.4px로 나타난다.
- [각 줄의 글자 크기도 맞춘 재현본](stored-ladder-with-line-font-sizes.hwpx)은 [한컴 2024 한 장씩 인쇄 PDF](stored-ladder-with-line-font-sizes-2024-print.pdf)와 직접 비교했다. Print PDF의 표 높이가 459.66px, 최신 rhwp의 표 높이가 460.0px였다.
- [빌드별 실측 TSV](measurements.tsv)에 숫자를 모았다. 이 재현 문서에는 공개 검증을 위해 만든 텍스트를 사용했다.
