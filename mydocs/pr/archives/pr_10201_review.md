# PR #10201 리뷰 — 농촌진흥청 민원행정 추진계획의 조판과 그림 인쇄 보정

## 최종 판정

**승인** — 원 PR head `72daa4d2f199`가 주장 범위(저장 줄 끝 인라인 도형의 폭 재검증 및 HWPX 원본 저장 줄 보존, 가운데 정렬 사진 칸 문단 앞 간격 중복 배제, 아래쪽 잘린 24비트 BMP 인쇄 전송 창·클립, 본문 상단 인쇄 그림 장치 프레임 포함, HFT 한양신명조 가운뎃점 및 `HYHeadLine-Medium` 확인 글리프 폭 보정)의 구현, 시각 증적, 이전 저장본·반복 저장 검증, 로컬 집중 회귀·보안 검사 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 선행 병합 대상(`#10184`, `#10194`, `#10193` 및 `#10190`·`#10199`·`#10203` 통합 PR) 병합 후 최신 `devel`과의 병합 상태(`MERGEABLE/CLEAN` 또는 `devel` 동기화 후 Full CI)와 이 검토 기록 trailing commit의 required check(`Build & Test`, `CI Impact Policy`), 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 72daa4d2f199a3d300bb9178964b5f0cde7daa97
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10201](https://github.com/edwardkim/rhwp/pull/10201) / `seo-rii` / `devel` (`3e53eba9f0a6`) |
| 원 head · branch | `72daa4d2f199` (`seo-rii:fix/rda-2026-print-geometry`, `maintainerCanModify=true`) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 216파일 (+7337/-144, 코드·회귀·fixture 36파일), 9커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 34/34 `SUCCESS` |

## 변경과 검토 범위

- `src/renderer/composer/inline_frame_admission.rs`, `src/document_core/commands/document.rs`, `src/renderer/{height_cursor.rs,stored_page_origin.rs}`, `src/model/paragraph.rs`, `src/serializer/{line_cache.rs,hwpx/roundtrip/export_cache.rs}`: 단일 저장 줄 끝의 `treat_as_char` 도형이 세로로는 줄 상자 안에 들어오나(`tac_shape_box_hu.1 <= stored.line_height`) 가로 폭을 넘길 때(`reflow_overfull_terminal_inline_shape`) 조판은 2줄로 분할하고 후속 저장 사다리가 1줄 전진을 반영하며, HWPX 저장 시에는 `source_terminal_inline_shape_line`으로 원본 1줄 `LineSeg`를 보존해 재열기·교차 저장에서도 동일 조판을 유지한다. 세로 높이가 저장 줄보다 큰 `sample16` 41쪽 도형은 기존 1줄 저장 조판을 보존한다.
- `src/renderer/float_placement.rs`, `height_measurer.rs`, `layout/{table_layout.rs,table_partial.rs}`: 가운데 정렬 단독 그림 셀에서 폭 0인 빈 줄의 `spacing_before == line.vertical_pos`가 그림 상자 안에 포함될 때 여백을 바깥에 중복 가산하지 않도록 측정과 배치가 동일한 `stored_empty_picture_cell_frame`을 소비한다.
- `src/renderer/image_resolver/print_jpeg_encode.rs`, `print_raster.rs`, `src/paint/builder.rs`, `src/paint/builder/body_clip.rs`: 아래쪽만 자른 24비트 RGB BMP 인쇄 시 한컴 2020 Print와 동일하게 `+3` 원본 표본 여유 행을 JPEG로 전송하고 원래 클립 경계를 유지하며, 본문 안에 포함된 그림의 600 DPI 장치 프레임이 상단 논리 경계 밖으로 미세 스냅될 때 본문 클립이 자르지 않도록 보존한다(셀·글상자·변환 그룹 클립은 유지).
- `src/renderer/{font_metrics_overlays.rs,font_metrics_technical_symbols.rs,layout/text_measurement.rs}`: 한양신명조 HFT 가운뎃점(`·`, `0.384em`)과 `HYHeadLine-Medium` 1024-em 확인 글리프 12개 `hmtx` 전진폭을 반영한다.

## 조판 원칙 및 반복·이전 버전 저장 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 원 head `72daa4d2f199` GitHub Full CI 34/34 `SUCCESS`, 로컬 집중 회귀 5개 모듈 14/14 PASS 및 신규 sample 보안 검사 6/6 PASS (`local_validation.md` 4.3.0 재사용 조건 충족) | 충족 |
| 구현 근거와 일반성 | 한컴 2020 Print 실측(5,020/5,022 HU 폭 경계 재현본, 6단계 잘린 BMP 전송 행 수 대조군, `H2hdrM` hmtx)에 근거, 문서 전용 분기·임의 clamp 없음 | 충족 |
| 측정·배치·백엔드 일관성 | `stored_empty_picture_cell_frame`, `reflow_overfull_terminal_inline_shape`, `LayerBuilder` 인쇄 클립·BMP 전송이 Native Skia와 fresh WASM Canvas에 공통 적용 | 충족 |
| 편집·반복 저장 및 이전 저장본 보존 | `terminal_inline_title_keeps_its_render_geometry_after_hwpx_save`에서 HWPX 왕복 63쪽 `max_disp == 0.0` 확인; `save-reopen.json`에서 이전 커밋 `3e53eba9f0a6` 저장 HWPX를 편집 후 HWPX·HWP 4회 교차/반복 저장해 제목 줄·도형 치수·편집 텍스트 보존 확인 | 충족 |
| 기준값 변경 | 신규 코퍼스 문서 `rda-administration-2026.hwpx` 진입에 따른 `ir_field_sweep_baseline.tsv` 7행 추가(`ir-corpus-qualification.json` 근거 확인), 기존 문서 증가 0건 | 충족 |
| 시각 증적 및 확대 판독 | 농진청 원본 63/63쪽 Native 최저 **97.03%**(9쪽, `<90=0`) / fresh WASM 최저 **96.42%**(13쪽, `<90=0`), 폭 경계 2/2쪽 **99.79% / 99.74%**, `sample16` 64/64쪽 **99.65% / 99.53%**, 편람 383쪽 **99.97%**, 공통 보호 8/8 **100.00%**, `native-rda-p007-review.png`·`wasm-rda-p053-review.png`·`native-sample16-p041-review.png` 직접 판독 완료 | 충족 |

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10201`에 한국어 존댓말로 감사 인사, merge SHA, 63쪽 원본·폭 경계 2쪽·`sample16` 64쪽 시각 검증 및 집중 회귀 14/14·보안 검사·반복 저장 검증 통과 요약을 게시한다.
