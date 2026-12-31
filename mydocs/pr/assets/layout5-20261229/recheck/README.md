# [#11163](https://github.com/edwardkim/rhwp/pull/11163) 최신 기준판 재검증

## 판정과 재현 조건

2026-12-31 KST에 [32f55760186d](https://github.com/edwardkim/rhwp/commit/32f55760186d68482cc334ac1ddedfa9344b5fec)(devel96)와 [e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)(final96)를 비교했다. [이전 통합 기록](../README.md)은 이전 커밋의 재현 자료다. 최신 판정은 [통합 검토](../../../archives/pr_11163_review.md)를 따른다.

[입력·PDF·글꼴 설정](../inputs.tsv)의 35개 파일 SHA-256을 코드 커밋과 대조했다. 96 DPI, 인쇄 모드, 문서별 한글 2020 또는 2024 인쇄본, compat 2022 또는 2024, Native Skia와 새 WASM Canvas2D에서 색상 경계 보정 전 2px 내용 실루엣 일치율을 비교했다. 캄보디아 문서는 PNG 래스터와 BMP 원색을 함께 사용했다. 평가 편람은 해당 옵션을 제공하는 원 PR과 후보에 JPEG 원색을 적용했다.

- [빌드와 SHA](tools.tsv) · [원본 TSV 목록과 해시](runs.tsv) · [제출값과 기준판](pages.tsv) · [동일 조건에서 원 PR과 대조](source-pages.tsv)
- [대표 62건](closing.tsv) · [추가 대조 11건](closing-side.tsv). 이미지 경로는 이 디렉터리를 기준으로 하며 파일이 없으면 SHA가 같은 상위 디렉터리 이미지를 가리킨다. 각 원 PR 검토 문서에 실제 파일을 연결했다.
- [기존 기록과 달라진 쪽](changes.tsv) · [확대 1](refresh96-detail-0.png) · [확대 2](refresh96-detail-8.png). 조례 122쪽과 연수 보고서 64·72·73·74·120쪽은 최신 기준판과 출력이 동일하다. 글줄 순서와 표 경계, 목록과 문장 간격을 확인했다.
- 8개 입력을 각 경로에서 494쪽씩 검증했다. 545건이 제출 수치보다 낮아 같은 인쇄본으로 원 PR을 다시 측정했다. 543건은 PNG가 같고 나머지 2건은 연수 보고서 120쪽으로 글줄이 칸에 유지되고 양쪽 원 PR과 점수가 같다. 워드 문서는 기여자 제출값 99.53 / 99.61%에서 99.65 / 99.72%로 개선됐다. 기준판 2쪽의 첫 쪽만 비교한 수치는 진단용이며 후보 1쪽은 독립 인쇄본 전체와 대조했다.
- 98% 미만인 8건은 동일 환경의 원 PR과 픽셀이 같다. [확대 판독](../lows.png)과 [선택 글꼴](glyphs.tsv)에서 표지의 굵기, 영문과 숫자의 획 차이를 확인했다. 조례 표지의 HY견고딕은 Apple SD Gothic Neo로, 제안서의 NotoSansKRExtraLight는 HCR Dotum으로 대체됐다. 새 누락이나 겹침은 없었다. [배치 진단](anomalies.tsv)에서 조례 넘침은 19건에서 17건으로 줄고 본문 글자 겹침은 0건이다.

## 글상자 회귀

[비교 그림](camb117.png)은 왼쪽부터 이전 충돌 해소 후보, 최종 후보, 한컴 인쇄본이다. 위는 Native, 아래는 WASM이다. [기존 판정](previous-117.tsv)과 [재검증 SHA 및 이미지 해시](recheck-117.tsv)를 함께 보존했다.

[#11174](https://github.com/edwardkim/rhwp/pull/11174) 이후 후보 14a0f1d1c34a에서 117쪽 본문이 3줄에서 4줄로 늘고 글줄 높이가 14.7px에서 9.1px로 줄어 두 출력 모두 90.75%였다. 실제 저장 문서의 가로 배율은 2.656이다. 글상자 폭 19410 HU에서 양쪽 283 HU와 문단 오른쪽 686 HU를 빼면 저장 폭 18158 HU와 같다.

[#11216](https://github.com/edwardkim/rhwp/pull/11216)에 포함된 [#11180](https://github.com/edwardkim/rhwp/pull/11180)의 공통 판정([79be9f49abf0](https://github.com/edwardkim/rhwp/commit/79be9f49abf0748ea8de9a69177d42d82ee6f541))을 유지했다. shape_layout.rs의 matrix_textbox_reflow가 확대를 식별하면 reflow_matrix_paragraph에서 ParagraphBox::content_for_style의 여백과 격자를 적용한 폭을 저장 줄과 대조한다. 이미 맞는 줄은 textbox_reflow::in_frame에 보내지 않는다. 문서별 보정은 없다. 제목과 본문, 다음 안내 줄의 순서와 높이를 [실물 검사](../../../../../tests/cases/docs_884_page_tail_and_notes.rs)로 보호했다. 3줄과 14.7px를 회복했고 99.84 / 99.79%로 최초 원 PR 출력과 일치했다. 실제 폭이 34880 HU에서 35301 HU로 넓어진 확대본과 높이만 바뀐 대조군 등 3개는 모두 양쪽 100%다.
76쪽 자동 표시 2건은 [글머리표 확대](bullets.png)에서 11개 모두 확인했다. [편집과 재저장](word-round.tsv)은 화면, HWP 두 번, HWPX 두 번 순서다.

## 기존 동작 보존

- [기준판 변경 문서 등 124개](svg.tsv)의 1650쪽 SVG가 동일했다. [앞서 병합된 26종](preserved.tsv)은 1672쪽 중 194쪽의 RGB가 바뀌었고 하락은 없었다. [추가 8종](side.tsv) 336쪽과 [주보](jubo.tsv)의 쪽수와 배치를 확인했다. 주보 4쪽은 원 PR보다 0.03%p 낮지만 기준판보다 Native 0.12%p, WASM 0.15%p 개선됐다. 상단 그림의 y는 원 PR 52.9px, 기준판과 후보 54.8px였다. 인쇄본의 잉크 범위 56~152px와 후보가 같고 x 80~499, y 40~164 영역의 명도 차이는 0이다. 6쪽은 원 PR과 같다.
- [정본 대조](protected.tsv) 5264쪽 모두 환경별 기준판 이상이다. 공식값 미만 126쪽 중 125쪽은 기준판과 PNG가 같고 화학 기준 93쪽 Native도 같은 99.97%다. [변화 영역](protected-changes.tsv)과 [선·글자 확대](protected/protected96-detail-0.png)를 대조했다. 색 띠와 글자 가장자리 변화로 누락이나 겹침은 없다. 중첩 표 8쪽은 HCR Dotum 일반·굵은 글꼴 선택을 확인했고 sample10의 연결 그림 3개도 체크했다.
- [기여자 편람 제출값](handbook.tsv) 1915건 대비 하락이 없다. HWPX Native 383쪽의 최저는 99.97%다. [Skia 모듈별 실행](skia.tsv)과 [#11115 새 커밋의 변경 내용 대조](11115-patches.tsv)도 확인했다.
