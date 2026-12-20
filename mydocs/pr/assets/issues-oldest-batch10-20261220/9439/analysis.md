# #9439 WMF 그림 전체 자르기 좌표의 HWP 저장

KAF 부록 `samples/issue9419/kaf_appendix_2020.hwpx`의 54쪽 인쇄를 원 제보와 같은 한컴 2020 Print로 대조했다. 39쪽과 52쪽의 WMF는 각각 18000×6660 및 28980×13200 HU의 전체 자연 창을 선택한다. `orgSz`와 표시 프레임은 41071×15203 및 45318×19896 HU이고 `curSz`는 0 센티널이다. HWP 저장에서 자연 창 좌표를 그대로 쓰면 한컴은 표시 프레임을 기준으로 해석하여 도식 하단을 자른다.

실제 MCP 인쇄 실험에서 imgDim 생략·0·프레임 지정만으로는 해결되지 않았다. 전체 crop을 표시 프레임 좌표로 바꾸면 두 그림의 독립 인쇄 bbox가 원본과 일치했다. 39쪽은 PDFium 픽셀까지 동일했다. HWPX 원본 전체 WMF 창의 경계가 증명되는 경우만 저장 투영에서 양 축을 변경하며 부분 자르기는 원래 경계를 유지한다. 기존 그림 extra·imgDim 처리는 유지한다. 회귀 검사는 54쪽, 해당 두 그림의 전체 crop 및 부분 crop 보존을 검사한다.

실험 로그 `output/pr-review/issues-oldest-batch10-20261220/logs/9439-pdfium-comparison.log`.

Mac 최소 글꼴 집중 검사 PASS (`current-focused-v2.log`).

최신 동일 한컴 2020 `11.0.0.9172` Hancom PDF 인쇄로 원본과 변환본을 각각 재출력한 결과 54쪽의 96 DPI RGB 픽셀이 모두 일치했다. 기존 동일 빌드 인쇄본과 새 원본 인쇄본 사이에는 13쪽 등 글꼴/배치 차이가 있으므로 기존 독립 원본 Print를 공통 제품 출력 비교 기준으로 유지한다. 새 두 인쇄본은 [MCP 영수증](mcp-receipts.json), [전쪽 직접 비교 결과](mcp-print-comparison.json)와 함께 보관한다. 설치된 H2HDRM 프로그램의 변형으로 WASM 11쪽의 97.08% 차이를 복구했다. 같은 환경의 기준 devel도 97.08%였다. 원본·변환본 Native 전쪽 54+54쪽 최저 98.48%를 확인했다.

최종 코드에서 fresh WASM 원본·변환본도 각각 54쪽 완료, 최저 99.73%. 전체 TSV는 `native/{original,converted}/silhouette.tsv`, `wasm/{original,converted}/silhouette.tsv`에 보관한다. 11쪽의 헤드라인 프로그램 실제 변경 해시는 `e50c7200521c3ea59840e5dd42e79708905a74a607f2300ed862fe2491caf831`이다. 나머지 글꼴과 원본 Print 선택 조건은 동일하게 유지했다.

MCP의 실제 서버 `input_preprocess` 표식과 인쇄/다운로드 동일 job, SHA·쪽수는 [인쇄 기록](print-evidence.json) 및 [공개 oracle 감사 결과](print-evidence-audit.json)에 보존했다. 스크립트 안전 처리된 HWP는 공개 oracle 등록 상태가 `candidate`이며, 실물 스크립트에 조판 변경 명령이 없음을 [공통 조사](../print-provenance.json)에서 확인했다.
