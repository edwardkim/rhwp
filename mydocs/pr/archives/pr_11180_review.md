# PR #11180 검토 — 문서/조판: 표·그림·글상자의 자리를 저장된 글줄과 개체 속성에서 정한다 (#11076~#11104)

## 최종 판정

**메인터너 보정 후 수용 가능 — 연결 이슈 20건의 해결 범위 검증 완료.** 표 호스트와 글맵시·OLE 처리의 충돌을 해소하고 축소한 WMF 차트에서 반복 가로 눈금선의 피복량을 바로잡았다. 원본 보고서의 표지에서는 글자 모양과 줄 간격이 다른 앞줄의 3,060 HU 전진을 보존했다. 5G 보도자료의 압축된 앞줄은 회수하며, 휴먼명조의 이전 글자 폭으로 저장된 줄의 시작이 모두 재현되는 경우에만 줄바꿈을 갱신했다.

보정 담당은 jangster77이다. 보정 커밋 [`79be9f49ab`](https://github.com/edwardkim/rhwp/commit/79be9f49abf0748ea8de9a69177d42d82ee6f541), [`bfdf013f1f`](https://github.com/edwardkim/rhwp/commit/bfdf013f1f71a48d81718813d0cf9177e6183cec), [`97e5128d95`](https://github.com/edwardkim/rhwp/commit/97e5128d953da882da0e71ac303e1c6876824f42), [`c28c1d7b6e`](https://github.com/edwardkim/rhwp/commit/c28c1d7b6e39602f3fee9d26159624b674c04126)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `CONFLICTING`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11180](https://github.com/edwardkim/rhwp/pull/11180) · @planet6897 · `devel` · 검토자 jangster77
- 원본 `9f24a6156b9ff84eb0a80c1b875eae03c3f4a4d0` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `e1e16613f34b`, `79be9f49abf0`, `174d72c9a062`, `41e6ee6f001e`, `bb5cbe45d688`, `42235d6b673e` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 종료 요청 [#11076](https://github.com/edwardkim/rhwp/issues/11076), 종료 요청 [#11079](https://github.com/edwardkim/rhwp/issues/11079), 종료 요청 [#11080](https://github.com/edwardkim/rhwp/issues/11080), 종료 요청 [#11081](https://github.com/edwardkim/rhwp/issues/11081), 종료 요청 [#11082](https://github.com/edwardkim/rhwp/issues/11082), 종료 요청 [#11085](https://github.com/edwardkim/rhwp/issues/11085), 종료 요청 [#11086](https://github.com/edwardkim/rhwp/issues/11086), 종료 요청 [#11087](https://github.com/edwardkim/rhwp/issues/11087), 종료 요청 [#11088](https://github.com/edwardkim/rhwp/issues/11088), 종료 요청 [#11089](https://github.com/edwardkim/rhwp/issues/11089), 종료 요청 [#11090](https://github.com/edwardkim/rhwp/issues/11090), 종료 요청 [#11091](https://github.com/edwardkim/rhwp/issues/11091), 종료 요청 [#11092](https://github.com/edwardkim/rhwp/issues/11092), 종료 요청 [#11093](https://github.com/edwardkim/rhwp/issues/11093), 종료 요청 [#11099](https://github.com/edwardkim/rhwp/issues/11099), 종료 요청 [#11100](https://github.com/edwardkim/rhwp/issues/11100), 종료 요청 [#11101](https://github.com/edwardkim/rhwp/issues/11101), 종료 요청 [#11102](https://github.com/edwardkim/rhwp/issues/11102), 종료 요청 [#11103](https://github.com/edwardkim/rhwp/issues/11103), 종료 요청 [#11104](https://github.com/edwardkim/rhwp/issues/11104)

## 변경과 검토 범위

표·그림·글상자의 경계와 겹치는 저장 줄을 대조한다. 표 이후 본문, 쪽 하단 각주, 반복 표제와 다음 쪽 첫 줄의 소속을 함께 확인한다.

캄보디아 보고서에서 선행 수정을 제외하면 165쪽 중 6쪽이 98%에 미달했다. #11180에 포함된 #11096의 변경(원본 `7cb1568a80`)을 복원했다. #11097의 변경은 이번 통합에서 제외했다. #11163과 두 선행 PR 자체의 판정은 별도다. #11152의 글맵시 처리와 OLE 분기를 함께 보존하고 표 바로 뒤 호스트의 여백 판정을 변경된 위치에 연결했다.

## 검증 입력과 결과

검사 파일

- [docs_884_page_tail_and_notes.rs](../../../tests/cases/docs_884_page_tail_and_notes.rs)
- [issue_10858_scaled_group_rows.rs](../../../tests/cases/issue_10858_scaled_group_rows.rs)
- [issue_11058_hcr_symbol_advance.rs](../../../tests/cases/issue_11058_hcr_symbol_advance.rs)
- [issue_11076_table_tails_and_pushed_lines.rs](../../../tests/cases/issue_11076_table_tails_and_pushed_lines.rs)
- [issue_11085_objects_and_page_ownership.rs](../../../tests/cases/issue_11085_objects_and_page_ownership.rs)
- [issue_11099_stored_cell_ladders_and_stacks.rs](../../../tests/cases/issue_11099_stored_cell_ladders_and_stacks.rs)
- [issue_6865_wmf_monochrome_mask_rop.rs](../../../tests/cases/issue_6865_wmf_monochrome_mask_rop.rs)
- [issue_7418_host_text_and_split_row_geometry.rs](../../../tests/cases/issue_7418_host_text_and_split_row_geometry.rs)
- [issue_8878_tac_host_below_float.rs](../../../tests/cases/issue_8878_tac_host_below_float.rs)
- [wmf_shared_bitmap_serialization.rs](../../../tests/cases/wmf_shared_bitmap_serialization.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [blank-lines-after-table-tail.hwp](../../../samples/issue11076/blank-lines-after-table-tail.hwp) | [blank-lines-after-table-tail-2020.pdf](../../../pdf/issue11076/blank-lines-after-table-tail-2020.pdf) | 4 |
| [body-below-stacked-floats.hwp](../../../samples/issue11076/body-below-stacked-floats.hwp) | [body-below-stacked-floats-2020.pdf](../../../pdf/issue11076/body-below-stacked-floats-2020.pdf) | 6 |
| [body-table-below-title-table.hwp](../../../samples/issue11076/body-table-below-title-table.hwp) | [body-table-below-title-table-2020.pdf](../../../pdf/issue11076/body-table-below-title-table-2020.pdf) | 5 |
| [bullet-shape-opening-page.hwp](../../../samples/issue11076/bullet-shape-opening-page.hwp) | [bullet-shape-opening-page-2020.pdf](../../../pdf/issue11076/bullet-shape-opening-page-2020.pdf) | 6 |
| [cell-table-above-stored-line.hwp](../../../samples/issue11076/cell-table-above-stored-line.hwp) | [cell-table-above-stored-line-2020.pdf](../../../pdf/issue11076/cell-table-above-stored-line-2020.pdf) | 4 |
| [cell-tables-on-zero-width-lines.hwp](../../../samples/issue11076/cell-tables-on-zero-width-lines.hwp) | [cell-tables-on-zero-width-lines-2020.pdf](../../../pdf/issue11076/cell-tables-on-zero-width-lines-2020.pdf) | 6 |
| [host-line-after-column-split-table.hwp](../../../samples/issue11076/host-line-after-column-split-table.hwp) | [host-line-after-column-split-table-2020.pdf](../../../pdf/issue11076/host-line-after-column-split-table-2020.pdf) | 24 |
| [host-line-after-table-tail.hwp](../../../samples/issue11076/host-line-after-table-tail.hwp) | [host-line-after-table-tail-2020.pdf](../../../pdf/issue11076/host-line-after-table-tail-2020.pdf) | 10 |
| [square-table-in-row-height.hwp](../../../samples/issue11076/square-table-in-row-height.hwp) | [square-table-in-row-height-2020.pdf](../../../pdf/issue11076/square-table-in-row-height-2020.pdf) | 20 |
| [square-table-on-second-line.hwp](../../../samples/issue11076/square-table-on-second-line.hwp) | [square-table-on-second-line-2020.pdf](../../../pdf/issue11076/square-table-on-second-line-2020.pdf) | 6 |
| [title-table-under-raised-float.hwp](../../../samples/issue11076/title-table-under-raised-float.hwp) | [title-table-under-raised-float-2020.pdf](../../../pdf/issue11076/title-table-under-raised-float-2020.pdf) | 2 |
| [cell-picture-below-blank-line.hwp](../../../samples/issue11085/cell-picture-below-blank-line.hwp) | [cell-picture-below-blank-line-2020.pdf](../../../pdf/issue11085/cell-picture-below-blank-line-2020.pdf) | 5 |
| [float-on-rewound-line.hwpx](../../../samples/issue11085/float-on-rewound-line.hwpx) | [float-on-rewound-line-2020.pdf](../../../pdf/issue11085/float-on-rewound-line-2020.pdf) | 4 |
| [host-line-on-page-after-table.hwp](../../../samples/issue11085/host-line-on-page-after-table.hwp) | [host-line-on-page-after-table-2020.pdf](../../../pdf/issue11085/host-line-on-page-after-table-2020.pdf) | 4 |
| [host-lines-split-before-table.hwp](../../../samples/issue11085/host-lines-split-before-table.hwp) | [host-lines-split-before-table-2020.pdf](../../../pdf/issue11085/host-lines-split-before-table-2020.pdf) | 5 |
| [object-band-before-spacing.hwp](../../../samples/issue11085/object-band-before-spacing.hwp) | [object-band-before-spacing-2020.pdf](../../../pdf/issue11085/object-band-before-spacing-2020.pdf) | 2 |
| [ole-in-group.hwp](../../../samples/issue11085/ole-in-group.hwp) | [ole-in-group-2020.pdf](../../../pdf/issue11085/ole-in-group-2020.pdf) | 4 |
| [picture-on-line-after-blank.hwp](../../../samples/issue11085/picture-on-line-after-blank.hwp) | [picture-on-line-after-blank-2020.pdf](../../../pdf/issue11085/picture-on-line-after-blank-2020.pdf) | 6 |
| [scaled-box-and-unrotated-group.hwp](../../../samples/issue11085/scaled-box-and-unrotated-group.hwp) | [scaled-box-and-unrotated-group-2020.pdf](../../../pdf/issue11085/scaled-box-and-unrotated-group-2020.pdf) | 4 |
| [split-table-below-text-line.hwp](../../../samples/issue11085/split-table-below-text-line.hwp) | [split-table-below-text-line-2020.pdf](../../../pdf/issue11085/split-table-below-text-line-2020.pdf) | 5 |
| [text-in-gap-above-table.hwp](../../../samples/issue11085/text-in-gap-above-table.hwp) | [text-in-gap-above-table-2020.pdf](../../../pdf/issue11085/text-in-gap-above-table-2020.pdf) | 5 |
| [textbox-bullets-and-borders.hwp](../../../samples/issue11085/textbox-bullets-and-borders.hwp) | [textbox-bullets-and-borders-2020.pdf](../../../pdf/issue11085/textbox-bullets-and-borders-2020.pdf) | 3 |
| [blank-line-and-inline-table.hwp](../../../samples/issue11099/blank-line-and-inline-table.hwp) | [blank-line-and-inline-table-2020.pdf](../../../pdf/issue11099/blank-line-and-inline-table-2020.pdf) | 2 |
| [blank-line-below-float.hwpx](../../../samples/issue11099/blank-line-below-float.hwpx) | [blank-line-below-float-2020.pdf](../../../pdf/issue11099/blank-line-below-float-2020.pdf) | 4 |
| [cell-ladder-gap.hwpx](../../../samples/issue11099/cell-ladder-gap.hwpx) | [cell-ladder-gap-2020.pdf](../../../pdf/issue11099/cell-ladder-gap-2020.pdf) | 4 |
| [cell-line-between-neighbours.hwpx](../../../samples/issue11099/cell-line-between-neighbours.hwpx) | [cell-line-between-neighbours-2020.pdf](../../../pdf/issue11099/cell-line-between-neighbours-2020.pdf) | 3 |
| [centered-cell-with-blank-tail.hwpx](../../../samples/issue11099/centered-cell-with-blank-tail.hwpx) | [centered-cell-with-blank-tail-2020.pdf](../../../pdf/issue11099/centered-cell-with-blank-tail-2020.pdf) | 3 |
| [footer-shape-above-line.hwpx](../../../samples/issue11099/footer-shape-above-line.hwpx) | [footer-shape-above-line-2020.pdf](../../../pdf/issue11099/footer-shape-above-line-2020.pdf) | 2 |
| [line-below-picture-in-centered-cell.hwp](../../../samples/issue11099/line-below-picture-in-centered-cell.hwp) | [line-below-picture-in-centered-cell-2020.pdf](../../../pdf/issue11099/line-below-picture-in-centered-cell-2020.pdf) | 2 |
| [nested-table-in-long-cell.hwpx](../../../samples/issue11099/nested-table-in-long-cell.hwpx) | [nested-table-in-long-cell-2020.pdf](../../../pdf/issue11099/nested-table-in-long-cell-2020.pdf) | 3 |
| [overlay-on-blank-line.hwpx](../../../samples/issue11099/overlay-on-blank-line.hwpx) | [overlay-on-blank-line-2020.pdf](../../../pdf/issue11099/overlay-on-blank-line-2020.pdf) | 2 |
| [picture-above-caption-in-page-cell.hwpx](../../../samples/issue11099/picture-above-caption-in-page-cell.hwpx) | [picture-above-caption-in-page-cell-2020.pdf](../../../pdf/issue11099/picture-above-caption-in-page-cell-2020.pdf) | 2 |
| [picture-below-carried-blank.hwpx](../../../samples/issue11099/picture-below-carried-blank.hwpx) | [picture-below-carried-blank-2020.pdf](../../../pdf/issue11099/picture-below-carried-blank-2020.pdf) | 4 |
| [picture-stack-above-text.hwpx](../../../samples/issue11099/picture-stack-above-text.hwpx) | [picture-stack-above-text-2020.pdf](../../../pdf/issue11099/picture-stack-above-text-2020.pdf) | 2 |
| [pictures-stacked-in-cell.hwpx](../../../samples/issue11099/pictures-stacked-in-cell.hwpx) | [pictures-stacked-in-cell-2020.pdf](../../../pdf/issue11099/pictures-stacked-in-cell-2020.pdf) | 2 |
| [pictures-stacked-over-pages.hwp](../../../samples/issue11099/pictures-stacked-over-pages.hwp) | [pictures-stacked-over-pages-2020.pdf](../../../pdf/issue11099/pictures-stacked-over-pages-2020.pdf) | 3 |
| [raised-group-in-body.hwp](../../../samples/issue11099/raised-group-in-body.hwp) | [raised-group-in-body-2020.pdf](../../../pdf/issue11099/raised-group-in-body-2020.pdf) | 2 |
| [row-cut-at-page-frame.hwpx](../../../samples/issue11099/row-cut-at-page-frame.hwpx) | [row-cut-at-page-frame-2020.pdf](../../../pdf/issue11099/row-cut-at-page-frame-2020.pdf) | 6 |
| [square-object-beside-line.hwp](../../../samples/issue11099/square-object-beside-line.hwp) | [square-object-beside-line-2020.pdf](../../../pdf/issue11099/square-object-beside-line-2020.pdf) | 1 |
| [36441289-shift500.hwpx](../../../mydocs/pr/assets/issue_11055/issue_8878/36441289-shift500.hwpx) | [36441289-shift500-2020.pdf](../../../pdf/issue8878/36441289-shift500-2020.pdf) | 2 |

칸 안 그림 문서는 PDF에 포함된 KoPub 바탕·돋움 계열을 WASM에 공급하지 않은 첫 실행에서 5쪽 84.95%였다. KoPub 바탕·돋움 TTF로 같은 문서 전쪽을 대조하자 기준판 최저 94.85%에서 후보 5쪽 모두 100.00%가 됐다.

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| blank-lines-after-table-tail-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-blank-lines-after-table-tail-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-blank-lines-after-table-tail-2020/wasm/review_001.png) |
| body-below-stacked-floats-2020 | 1 | [99.75% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-body-below-stacked-floats-2020/native/review_005.png) | [99.76% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-body-below-stacked-floats-2020/wasm/review_005.png) |
| body-table-below-title-table-2020 | 5 | [98.55% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-body-table-below-title-table-2020/native/review_004.png) | [98.34% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-body-table-below-title-table-2020/wasm/review_005.png) |
| bullet-shape-opening-page-2020 | 2 | [99.88% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-bullet-shape-opening-page-2020/native/review_003.png) | [99.88% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-bullet-shape-opening-page-2020/wasm/review_003.png) |
| cell-table-above-stored-line-2020 | 4 | [99.92% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-table-above-stored-line-2020/native/review_003.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-table-above-stored-line-2020/wasm/review_001.png) |
| cell-tables-on-zero-width-lines-2020 | 6 | [99.62% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-tables-on-zero-width-lines-2020/native/review_002.png) | [99.62% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-tables-on-zero-width-lines-2020/wasm/review_002.png) |
| host-line-after-column-split-table-2020 | 24 | [99.81% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-line-after-column-split-table-2020/native/review_004.png) | [99.81% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-line-after-column-split-table-2020/wasm/review_004.png) |
| host-line-after-table-tail-2020 | 3 | [99.39% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-line-after-table-tail-2020/native/review_005.png) | [99.09% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-line-after-table-tail-2020/wasm/review_005.png) |
| square-table-in-row-height-2020 | 19 | [99.02% (20쪽)](../assets/integration_11148_11193_20261230/cases/11180-square-table-in-row-height-2020/native/review_020.png) | [99.02% (20쪽)](../assets/integration_11148_11193_20261230/cases/11180-square-table-in-row-height-2020/wasm/review_020.png) |
| square-table-on-second-line-2020 | 3 | [99.95% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-square-table-on-second-line-2020/native/review_005.png) | [99.95% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-square-table-on-second-line-2020/wasm/review_005.png) |
| title-table-under-raised-float-2020 | 1 | [99.25% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-title-table-under-raised-float-2020/native/review_001.png) | [99.97% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-title-table-under-raised-float-2020/wasm/review_001.png) |
| cell-picture-below-blank-line-2020 | 3 | [99.93% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-picture-below-blank-line-2020/native/review_002.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-picture-below-blank-line-2020/wasm/review_001.png) |
| float-on-rewound-line-2020 | 4 | [99.95% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-float-on-rewound-line-2020/native/review_004.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-float-on-rewound-line-2020/wasm/review_001.png) |
| host-line-on-page-after-table-2020 | 4 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-line-on-page-after-table-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-line-on-page-after-table-2020/wasm/review_001.png) |
| host-lines-split-before-table-2020 | 3 | [99.67% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-lines-split-before-table-2020/native/review_005.png) | [99.69% (5쪽)](../assets/integration_11148_11193_20261230/cases/11180-host-lines-split-before-table-2020/wasm/review_005.png) |
| object-band-before-spacing-2020 | 2 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-object-band-before-spacing-2020/native/review_001.png) | [99.67% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-object-band-before-spacing-2020/wasm/review_002.png) |
| ole-in-group-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-ole-in-group-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-ole-in-group-2020/wasm/review_001.png) |
| picture-on-line-after-blank-2020 | 4 | [99.25% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-on-line-after-blank-2020/native/review_004.png) | [99.24% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-on-line-after-blank-2020/wasm/review_004.png) |
| scaled-box-and-unrotated-group-2020 | 3 | [99.79% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-scaled-box-and-unrotated-group-2020/native/review_003.png) | [99.79% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-scaled-box-and-unrotated-group-2020/wasm/review_003.png) |
| split-table-below-text-line-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-split-table-below-text-line-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-split-table-below-text-line-2020/wasm/review_001.png) |
| text-in-gap-above-table-2020 | 3 | [99.60% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-text-in-gap-above-table-2020/native/review_003.png) | [99.61% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-text-in-gap-above-table-2020/wasm/review_003.png) |
| textbox-bullets-and-borders-2020 | 3 | [99.97% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-textbox-bullets-and-borders-2020/native/review_002.png) | [99.97% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-textbox-bullets-and-borders-2020/wasm/review_002.png) |
| blank-line-and-inline-table-2020 | 2 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-blank-line-and-inline-table-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-blank-line-and-inline-table-2020/wasm/review_001.png) |
| blank-line-below-float-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-blank-line-below-float-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-blank-line-below-float-2020/wasm/review_001.png) |
| cell-ladder-gap-2020 | 3 | [99.71% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-ladder-gap-2020/native/review_003.png) | [99.72% (3쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-ladder-gap-2020/wasm/review_003.png) |
| cell-line-between-neighbours-2020 | 1 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-line-between-neighbours-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-cell-line-between-neighbours-2020/wasm/review_001.png) |
| centered-cell-with-blank-tail-2020 | 2 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-centered-cell-with-blank-tail-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-centered-cell-with-blank-tail-2020/wasm/review_001.png) |
| footer-shape-above-line-2020 | 1 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-footer-shape-above-line-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-footer-shape-above-line-2020/wasm/review_001.png) |
| line-below-picture-in-centered-cell-2020 | 2 | [99.76% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-line-below-picture-in-centered-cell-2020/native/review_002.png) | [99.76% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-line-below-picture-in-centered-cell-2020/wasm/review_002.png) |
| nested-table-in-long-cell-2020 | 2 | [99.97% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-nested-table-in-long-cell-2020/native/review_002.png) | [99.97% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-nested-table-in-long-cell-2020/wasm/review_002.png) |
| overlay-on-blank-line-2020 | 2 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-overlay-on-blank-line-2020/native/review_001.png) | [98.89% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-overlay-on-blank-line-2020/wasm/review_002.png) |
| picture-above-caption-in-page-cell-2020 | 1 | [99.91% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-above-caption-in-page-cell-2020/native/review_002.png) | [99.92% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-above-caption-in-page-cell-2020/wasm/review_002.png) |
| picture-below-carried-blank-2020 | 4 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-below-carried-blank-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-below-carried-blank-2020/wasm/review_001.png) |
| picture-stack-above-text-2020 | 2 | [99.49% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-stack-above-text-2020/native/review_002.png) | [99.49% (2쪽)](../assets/integration_11148_11193_20261230/cases/11180-picture-stack-above-text-2020/wasm/review_002.png) |
| pictures-stacked-in-cell-2020 | 2 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-pictures-stacked-in-cell-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-pictures-stacked-in-cell-2020/wasm/review_001.png) |
| pictures-stacked-over-pages-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-pictures-stacked-over-pages-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-pictures-stacked-over-pages-2020/wasm/review_001.png) |
| raised-group-in-body-2020 | 2 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-raised-group-in-body-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-raised-group-in-body-2020/wasm/review_001.png) |
| row-cut-at-page-frame-2020 | 5 | [99.18% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-row-cut-at-page-frame-2020/native/review_004.png) | [99.19% (4쪽)](../assets/integration_11148_11193_20261230/cases/11180-row-cut-at-page-frame-2020/wasm/review_004.png) |
| square-object-beside-line-2020 | 1 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-square-object-beside-line-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-square-object-beside-line-2020/wasm/review_001.png) |
| 36441289-shift500-2020 | 1 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-36441289-shift500-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11180-36441289-shift500-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

떠 있는 개체 아래 제목 표 1쪽은 원 PR 재실행과 같은 99.25%다. RGB가 달라진 23픽셀은 가는 경계선에 해당한다. [원본 재실행](../assets/integration_11148_11193_20261230/replayed-pages.tsv)과 [잘림 보기 조건](../assets/integration_11148_11193_20261230/studio-print.tsv)을 구분했다.

#11088은 본문 편집 뒤 저장·다시 열기를 두 번 반복해 HWP의 OLE 레코드 2개와 HWPX의 OLE 요소 2개를 확인했다. #11082는 [원본 14쪽 눈금선 보정 및 인쇄 대조](../../tech/investigations/integration_11148_11193_20261230/11082.md)을 따로 기록했다.

기준판의 [쪽수 불일치](../assets/integration_11148_11193_20261230/base-page-counts.tsv)는 쪽별 점수와 따로 기록했다. 기준판에 없는 쪽은 점수를 비워 두고 양쪽에 있는 쪽만 하락 집계에 포함했다. 통합 후보는 인쇄본의 모든 쪽을 대조했다.

- Native 189쪽 중 최저 98.55%는 `11180-body-table-below-title-table-2020` 4쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 189쪽 중 최저 98.34%는 `11180-body-table-below-title-table-2020` 5쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.

원본 보고서와 반례는 [전쪽 대조](../assets/integration_11148_11193_20261230/extra/scores.tsv)와 [조건 분석](../../tech/investigations/integration_11148_11193_20261230/inline-prefix-and-controls.md)에 기록했다.
