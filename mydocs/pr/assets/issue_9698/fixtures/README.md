# #9698 보정(넘긴 개체 원점·표가 민 글줄) 시각 증적

## 기준 PDF

모든 기준은 한/글 2020(11.0.0.9172) Hancom PDF Print다(`hwp-convert-mcp` client 0.10.0,
`--engine 2020`, `pdf_output_mode=hancom2020_pdf_driver_one_up`). 원본은 한/글 2010·2018·2020
저장본이라 정본 계약에 따라 엔진 2020으로 인쇄했다. 공개 오라클의 기존 PDF는
`Creator: Hwp 2022`라 쓰지 않았다.

| 표본 | 원본 | 기준 PDF 쪽수 |
|---|---|---|
| `samples/issue9698/moved_table_tail_line.hwp` | 항공영어구술능력증명시험 5등급이하 채점 기준(원본) | 4 |
| `samples/issue9698/tac_table_after_decoration.hwp` | 산청군의회 응시원서 서식(원본) | 4 |
| `samples/issue9698/top_caption_picture_next_page.hwp` | 상가임대차 분쟁 연구용역보고서 33~36쪽 발췌 | 6 |
| `samples/issue9698/page_opening_host_below_table.hwp` | 같은 보고서 58~59쪽 발췌 | 3 |
| `samples/issue9698/own_table_pushes_line.hwp` | 같은 보고서 160~161쪽 발췌 | 3 |
| `samples/issue9698/paragraph_top_offset_origin.hwp` | 같은 보고서 65~66쪽 발췌 | 3 |

발췌는 `rhwp extract-pages <원본> <출력> --from N --to M` 결과이고, 각 발췌본을 위와 같이 인쇄했다.

## 측정

- `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`, 판정값 `silhouette_raw_match_percent`.
- `native/`: 수정 후 Native(native-skia release). `wasm/`: 같은 소스의 fresh WASM
  (`scripts/wasm-pack-locked.cmd --target web`). `base-native/`: 보정 전 PR head `815c72c362`(Native).
- 글꼴: Windows 11 설치 글꼴. review·overlay PNG는 최종 소스로 다시 출력했다.

## 글꼴로만 남은 차이

다음 쪽은 줄·표·그림 위치가 1px 안에서 같고, 한/글이 HFT 전용 글꼴로 인쇄한 글자 모양만 다르다.
rhwp Native는 HFT를 CFF로 변환한 프로그램이 있어야 같은 윤곽을 그리며, 이 환경에는 변환본이 없다.

- `moved_table_tail_line` 1쪽 제목(한양 계열 HFT): Native 90.57, WASM 91.68.
- `page_opening_host_below_table` 2쪽, `paragraph_top_offset_origin` 3쪽 표 글자(「#신명조」 HFT):
  97.80·97.82 / 97.69·97.71.
