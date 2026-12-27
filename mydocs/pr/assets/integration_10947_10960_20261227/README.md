# 2026-12-27 통합 검증 #10947 · #10950 · #10951 · #10954 · #10959 · #10960

[조판 및 CanvasKit 원인 분석](analysis.md)

## 한글 인쇄본과 쪽수

저장소의 원본과 한글 2020 11.0.0.9172, Hancom PDF 1.3.0.550으로 인쇄한 PDF의 해시·쪽수를 [쪽수 대조 자료](../../../../tests/fixtures/oracle_page_count_verified_references.json)에 고정했다. 모두 제출된 인쇄본을 검증해 사용했다. 쪽수는 PDF 순번이며 문서 하단에 인쇄된 쪽 번호와 다를 수 있다.

| 입력 | 인쇄 쪽수 |
|---|---:|
| docs871/marine-gifted-report.hwp |209|
| docs897/self-evaluation-index.hwp |103|
| issue10924/hidden-blank-lines-page-end.hwp |3|
| issue10945/negative-offset-captioned-table-stack.hwp |2|
| issue10926/recruitment_plan_review.hwpx |9|
| issue10926/justified_tab_edges.hwpx |1|
| issue10926/justified_tab_words.hwpx |1|

빈 줄 감추기 견본은 쪽 단위 인쇄 대응을 [Native](hidden-blank-lines-page-end-native.tsv)와 [fresh WASM](hidden-blank-lines-page-end-wasm.tsv)으로 확인했다.
