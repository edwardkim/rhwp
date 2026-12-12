# 표·그림과 글줄의 이월을 재검증하는 방법

이 자료는 planet6897 님의 PR 네 건을 함께 적용하고 메인테이너가 보완한 결과다. [검토 원장](../maintainer/final/README.md)에 빌드·검사 결과와 수용 범위를 구분했다. [원 PR과 통합본을 같은 조건에서 대조한 표](../maintainer/final/originals.tsv)에서 원 커밋별 차이를 확인할 수 있다.

## 검증 입력과 출력

[입력·인쇄본·전쪽 TSV 목록](documents.tsv)의 각 행은 하나의 입력과 한컴 Print PDF에 대응한다. 입력과 PDF는 저장소 루트 기준, TSV는 이 폴더 기준 경로다. 원본에서 사용한 저장 위치와 글꼴, 한컴에서 다시 저장한 대조본은 [보완 기록](../maintainer/README.md)에 설명했다. 공개 파생본은 tests/fixtures/page_flow 아래에 두었다.

- 실제 출력은 제품 소스 `05762c0e070734f4640d10342166d3786016dbca`에서 생성했다. 검사 추가 후 `3d7eb2baa08b2ef65fbf034fafaa8dcd45c64198`의 CLI·WASM·JS도 [동일한 바이트](../maintainer/final/builds.tsv)였다. 이 커밋 뒤에는 검토 문서와 이미 실행한 검증 자료만 추가했다.
- `scripts/visual_sweep.py --silhouette-only --dpi 96 --compat 2022`와 [문서별 글꼴 목록](../maintainer/final/font-supply.tsv)을 사용했다. Native는 Skia release-test, 브라우저는 새 release WASM의 Canvas2D다. 독립 대조군인 `control`은 한컴 2024 인쇄와 2024 호환 조건이다.
- 목표 입력 34개 603쪽과 별도 대조군 1개 52쪽을 두 경로에서 확인했다. 표의 최저값은 2px 내용 실루엣의 색상 경계 보정 전 수치다. [대표 그림 목록](panels.tsv)의 비교 PNG는 왼쪽부터 rhwp, 한컴 인쇄, 겹침 순서다. 별도 겹침 PNG에서 파란색은 rhwp에만 있는 부분, 빨간색은 인쇄에만 있는 부분이다. 자동 수치와 직접 판독을 함께 사용했다.

## 파생 입력의 독립 인쇄

[인쇄 내역](print.tsv)에 파생본 28개의 입력과 PDF 해시, 한컴 2020 빌드, 인쇄 방식, 전처리 여부, 전체 쪽수와 글꼴 공급 확인 결과를 보존했다. 서버 세션 정보와 로컬 경로는 제외했다.

HWPX 25개는 전처리가 없었다. HWP 3개는 한컴이 스크립트 실행을 차단한 상태로 인쇄했다. 이 세 건은 `input_preprocess=none`을 요구하는 자동 감사 통과 건수에 포함하지 않는다. 아래 두 열의 각 한컴 인쇄본을 PDFium 96 DPI로 읽고 [쪽별 print_png 해시](../maintainer/final/pages.tsv)를 대조했다. 두 형식에서 기준 인쇄가 같은지 확인한 결과다.

| HWP | HWPX | 인쇄 PNG가 같은 쪽 |
| --- | --- | ---: |
| normalized-natural-91 | natural-91 | 1/1 |
| normalized-after-table-1 | after-table-1 | 123/123 |
| tail_spacing | normalized-tail_spacing | 15/15 |

## 문서별 파일

| 이슈 | 검증 입력 | 한컴 Print | Native 최저 | WASM 최저 |
| --- | --- | ---: | ---: | ---: |
| #10217 | [money](../../../../../samples/issue10217/moneylending_ad_guide_2007.hwp) | [11쪽](../../../../../pdf/issue10217/moneylending_ad_guide_2007-hancom2020.pdf) | [98.78%](native/money_silhouette.tsv) | [98.78%](wasm/money_silhouette.tsv) |
| #10217 | [natural-91](../../../../../tests/fixtures/page_flow/issue10217/natural-91.hwpx) | [1쪽](../../../../../pdf/issue10217/page-flow/natural-91-2020.pdf) | [98.59%](native/natural-91_silhouette.tsv) | [98.57%](wasm/natural-91_silhouette.tsv) |
| #10217 | [normalized-natural-91](../../../../../tests/fixtures/page_flow/issue10217/normalized-natural-91.hwp) | [1쪽](../../../../../pdf/issue10217/page-flow/normalized-natural-91-2020.pdf) | [99.01%](native/normalized-natural-91_silhouette.tsv) | [98.98%](wasm/normalized-natural-91_silhouette.tsv) |
| #8382 | [vietnam](../../../../../samples/issue5714/1490000-200800034_vietnam_labor_report.hwp) | [123쪽](../../../../../pdf/issue8382/1490000-200800034_vietnam_labor_report-2020.pdf) | [98.54%](native/vietnam_silhouette.tsv) | [98.53%](wasm/vietnam_silhouette.tsv) |
| #8382 | [vietnam_rhwp_hwpx](../../../../../samples/issue8382/1490000-200800034_vietnam_labor_report-rhwp.hwpx) | [123쪽](../../../../../pdf/issue8382/1490000-200800034_vietnam_labor_report-rhwp-hwp2020.pdf) | [98.54%](native/vietnam_rhwp_hwpx_silhouette.tsv) | [98.53%](wasm/vietnam_rhwp_hwpx_silhouette.tsv) |
| #8382 | [after-table-1](../../../../../tests/fixtures/page_flow/issue8382/after-table-1.hwpx) | [123쪽](../../../../../pdf/issue8382/page-flow/after-table-1-2020.pdf) | [98.54%](native/after-table-1_silhouette.tsv) | [98.53%](wasm/after-table-1_silhouette.tsv) |
| #8382 | [normalized-after-table-1](../../../../../tests/fixtures/page_flow/issue8382/normalized-after-table-1.hwp) | [123쪽](../../../../../pdf/issue8382/page-flow/normalized-after-table-1-2020.pdf) | [98.98%](native/normalized-after-table-1_silhouette.tsv) | [98.94%](wasm/normalized-after-table-1_silhouette.tsv) |
| #10183 | [inline](../../../../../samples/issue10183/anchor_line_inline_float.hwpx) | [2쪽](../../../../../pdf/issue10183/anchor_line_inline_float-2020.pdf) | [100.00%](native/inline_silhouette.tsv) | [100.00%](wasm/inline_silhouette.tsv) |
| #10183 | [split](../../../../../samples/issue10183/anchor_line_split_host.hwpx) | [1쪽](../../../../../pdf/issue10183/anchor_line_split_host-2020.pdf) | [100.00%](native/split_silhouette.tsv) | [100.00%](wasm/split_silhouette.tsv) |
| #10183 | [split-bottom-40000](../../../../../tests/fixtures/page_flow/issue10183/split-bottom-40000.hwpx) | [3쪽](../../../../../pdf/issue10183/page-flow/split-bottom-40000-2020.pdf) | [100.00%](native/split-bottom-40000_silhouette.tsv) | [100.00%](wasm/split-bottom-40000_silhouette.tsv) |
| #10183 | [split-bottom-48000](../../../../../tests/fixtures/page_flow/issue10183/split-bottom-48000.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/split-bottom-48000-2020.pdf) | [100.00%](native/split-bottom-48000_silhouette.tsv) | [100.00%](wasm/split-bottom-48000_silhouette.tsv) |
| #10183 | [split-bottom-52000](../../../../../tests/fixtures/page_flow/issue10183/split-bottom-52000.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/split-bottom-52000-2020.pdf) | [100.00%](native/split-bottom-52000_silhouette.tsv) | [100.00%](wasm/split-bottom-52000_silhouette.tsv) |
| #10183 | [compat29-38800-cell0](../../../../../tests/fixtures/page_flow/issue10183/compat29-38800-cell0.hwpx) | [3쪽](../../../../../pdf/issue10183/page-flow/compat29-38800-cell0-2020.pdf) | [100.00%](native/compat29-38800-cell0_silhouette.tsv) | [100.00%](wasm/compat29-38800-cell0_silhouette.tsv) |
| #10183 | [compat29-39800-cell0](../../../../../tests/fixtures/page_flow/issue10183/compat29-39800-cell0.hwpx) | [3쪽](../../../../../pdf/issue10183/page-flow/compat29-39800-cell0-2020.pdf) | [100.00%](native/compat29-39800-cell0_silhouette.tsv) | [100.00%](wasm/compat29-39800-cell0_silhouette.tsv) |
| #10183 | [compat29-40000-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-40000-after500.hwpx) | [3쪽](../../../../../pdf/issue10183/page-flow/compat29-40000-after500-2020.pdf) | [100.00%](native/compat29-40000-after500_silhouette.tsv) | [100.00%](wasm/compat29-40000-after500_silhouette.tsv) |
| #10183 | [compat29-40000-cell140](../../../../../tests/fixtures/page_flow/issue10183/compat29-40000-cell140.hwpx) | [3쪽](../../../../../pdf/issue10183/page-flow/compat29-40000-cell140-2020.pdf) | [100.00%](native/compat29-40000-cell140_silhouette.tsv) | [100.00%](wasm/compat29-40000-cell140_silhouette.tsv) |
| #10183 | [compat29-40000-cell40](../../../../../tests/fixtures/page_flow/issue10183/compat29-40000-cell40.hwpx) | [3쪽](../../../../../pdf/issue10183/page-flow/compat29-40000-cell40-2020.pdf) | [100.00%](native/compat29-40000-cell40_silhouette.tsv) | [100.00%](wasm/compat29-40000-cell40_silhouette.tsv) |
| #10183 | [compat29-40000-cell80](../../../../../tests/fixtures/page_flow/issue10183/compat29-40000-cell80.hwpx) | [3쪽](../../../../../pdf/issue10183/page-flow/compat29-40000-cell80-2020.pdf) | [100.00%](native/compat29-40000-cell80_silhouette.tsv) | [100.00%](wasm/compat29-40000-cell80_silhouette.tsv) |
| #10183 | [compat29-45790-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-45790-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-45790-after500-2020.pdf) | [100.00%](native/compat29-45790-after500_silhouette.tsv) | [100.00%](wasm/compat29-45790-after500_silhouette.tsv) |
| #10183 | [compat29-45800-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-45800-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-45800-after500-2020.pdf) | [100.00%](native/compat29-45800-after500_silhouette.tsv) | [100.00%](wasm/compat29-45800-after500_silhouette.tsv) |
| #10183 | [compat29-45900-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-45900-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-45900-after500-2020.pdf) | [100.00%](native/compat29-45900-after500_silhouette.tsv) | [100.00%](wasm/compat29-45900-after500_silhouette.tsv) |
| #10183 | [compat29-46000-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-46000-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-46000-after500-2020.pdf) | [100.00%](native/compat29-46000-after500_silhouette.tsv) | [100.00%](wasm/compat29-46000-after500_silhouette.tsv) |
| #10183 | [compat29-46080-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-46080-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-46080-after500-2020.pdf) | [100.00%](native/compat29-46080-after500_silhouette.tsv) | [100.00%](wasm/compat29-46080-after500_silhouette.tsv) |
| #10183 | [compat29-47000-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-47000-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-47000-after500-2020.pdf) | [100.00%](native/compat29-47000-after500_silhouette.tsv) | [100.00%](wasm/compat29-47000-after500_silhouette.tsv) |
| #10183 | [compat29-47500-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-47500-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-47500-after500-2020.pdf) | [100.00%](native/compat29-47500-after500_silhouette.tsv) | [100.00%](wasm/compat29-47500-after500_silhouette.tsv) |
| #10183 | [compat29-48000-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-48000-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-48000-after500-2020.pdf) | [100.00%](native/compat29-48000-after500_silhouette.tsv) | [100.00%](wasm/compat29-48000-after500_silhouette.tsv) |
| #10183 | [compat29-48000-cell80](../../../../../tests/fixtures/page_flow/issue10183/compat29-48000-cell80.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-48000-cell80-2020.pdf) | [100.00%](native/compat29-48000-cell80_silhouette.tsv) | [100.00%](wasm/compat29-48000-cell80_silhouette.tsv) |
| #10183 | [compat29-52000-after500](../../../../../tests/fixtures/page_flow/issue10183/compat29-52000-after500.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-52000-after500-2020.pdf) | [100.00%](native/compat29-52000-after500_silhouette.tsv) | [100.00%](wasm/compat29-52000-after500_silhouette.tsv) |
| #10183 | [compat29-52000-cell80-vpos0](../../../../../tests/fixtures/page_flow/issue10183/compat29-52000-cell80-vpos0.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-52000-cell80-vpos0-2020.pdf) | [100.00%](native/compat29-52000-cell80-vpos0_silhouette.tsv) | [100.00%](wasm/compat29-52000-cell80-vpos0_silhouette.tsv) |
| #10183 | [compat29-52000-cell80-vpos50242](../../../../../tests/fixtures/page_flow/issue10183/compat29-52000-cell80-vpos50242.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-52000-cell80-vpos50242-2020.pdf) | [100.00%](native/compat29-52000-cell80-vpos50242_silhouette.tsv) | [100.00%](wasm/compat29-52000-cell80-vpos50242_silhouette.tsv) |
| #10183 | [compat29-52000-cell80](../../../../../tests/fixtures/page_flow/issue10183/compat29-52000-cell80.hwpx) | [2쪽](../../../../../pdf/issue10183/page-flow/compat29-52000-cell80-2020.pdf) | [100.00%](native/compat29-52000-cell80_silhouette.tsv) | [100.00%](wasm/compat29-52000-cell80_silhouette.tsv) |
| #10224 | [safety](../../../../../samples/issue10224/industrial_safety_education_guide.hwp) | [14쪽](../../../../../pdf/issue10224/industrial_safety_education_guide-hancom2020.pdf) | [98.92%](native/safety_silhouette.tsv) | [98.91%](wasm/safety_silhouette.tsv) |
| #10224 | [tail_spacing](../../../../../tests/fixtures/page_flow/issue10224/tail_spacing.hwp) | [15쪽](../../../../../pdf/issue10224/page-flow/tail_spacing-2020.pdf) | [98.79%](native/tail_spacing_silhouette.tsv) | [98.82%](wasm/tail_spacing_silhouette.tsv) |
| #10224 | [normalized-tail_spacing](../../../../../tests/fixtures/page_flow/issue10224/normalized-tail_spacing.hwpx) | [15쪽](../../../../../pdf/issue10224/page-flow/normalized-tail_spacing-2020.pdf) | [98.79%](native/normalized-tail_spacing_silhouette.tsv) | [98.82%](wasm/normalized-tail_spacing_silhouette.tsv) |
| #1853 | [control](../../../../../samples/issue1853_caption_precedes_body_split.hwpx) | [52쪽](../../../../../pdf/issue1853_caption_precedes_body_split-2024.pdf) | [98.39%](native/control_silhouette.tsv) | [98.39%](wasm/control_silhouette.tsv) |


## 제출 전 확인

2026-12-13 01:27:52 KST에 열린 PR을 Draft 포함 전수 조회했다. 16건 중 edwardkim 본인 PR 0건, 리뷰어 지정으로 제외한 본인 PR 0건, 개별 병합 시뮬레이션 대상 0건이었다. 원 PR 네 건 모두 제출 커밋이 바뀌지 않았고 통합 이력에 포함된다.

`git merge-tree --write-tree 73ccd52b823934158cb9988a35605fc593a56360 86bcf7900d0594420c1baeec37052ca4d6577bd8`는 종료 코드 0, 충돌 0건이었다. 반환 트리 `06b2d418e1b73dda6a6a5987ea7edae0f2e43816`가 해당 후보 트리와 같았다. 이 커밋에서 검증 입력과 PDF 70개, 전쪽 TSV 70개, 비교·겹침 PNG 56개를 Git 객체에서 다시 읽었다. 196개의 SHA-256이 실행 자료와 모두 일치했다. 제출 직전 문서 변경도 같은 방식으로 확인한다.

추가·변경한 samples 문서 5개의 경로를 `RHWP_SECURITY_SWEEP_SAMPLES_JSON`에 전달해 `security_corpus_regression::new_sample_documents_are_clean_across_all_three_detectors`를 실행했다. 5개 모두 은닉 텍스트, 인젝션 신호, 유니코드 기만 검사에서 통과했다.
