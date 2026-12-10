# PR #10176 리뷰 — 농진청 예찰방제 매뉴얼 묶음 글상자·쪽 번호·중첩 표 간격 보정

## 최종 판정

**승인** — 원 PR head `50b1f2c1eb62`가 주장 범위(묶음 글상자 쪽 감추기, 확장된 묶음 글상자 저장 글꼴 메트릭 재조판, 상쇄 회전 사각형 축 보존, 부분 표 안 온전한 셀의 인라인 표 앞 간격 보존)의 구현, 회귀 검사, 로컬 검증 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `seo-rii/rhwp`의 `fix/pest-stored-inline-host-lead`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태, 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: 50b1f2c1eb62
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10176](https://github.com/edwardkim/rhwp/pull/10176) / `seo-rii` / `devel` (`ce624eefab4f`) |
| 원 head · branch | `50b1f2c1eb62` (`seo-rii:fix/pest-stored-inline-host-lead`, `maintainerCanModify=true`) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 96파일 (+2255/-120), 7커밋(`#10172`와 `854b3d999719` 공유, 무충돌), Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 전체 `SUCCESS` |

## 변경과 검토 범위

- `src/renderer/page_number.rs`, `src/document_core/commands/formatting.rs`: 묶음 글상자 쪽 감추기를 도형이 놓인 쪽에 적용(`#10172`와 공통 기반 커밋 `854b3d999719`).
- `src/renderer/font_metrics_data.rs`: `local_program_metric_name`에 `"나눔고딕 Light"` → `"NanumGothic Light"` 매핑 추가.
- `src/renderer/layout/shape_layout.rs`: 회전·역회전이 저장 행렬에서 상쇄된 사각형(`rectangle_fills_saved_axes`)의 이중 회전 방지 및 확장 묶음 글상자의 저장 글꼴 메트릭 재조판 적용.
- `src/renderer/layout/table_partial.rs`: 부분 표 안에서도 분할되지 않은 온전한 셀(`!cell_was_split && !height_override_clip && !is_rowbreak_straddle && !is_repeated_header_cell`)의 단일 TAC 인라인 표 앞 간격 보존.
- `tests/cases/grouped_textbox_font_reflow.rs`, `pest_manual_stored_inline_cell_origin.rs`, `page_hide_on_page.rs` 추가·보강.

## 조판 원칙 준수 검토

- **공통 로직·일반성**: `rectangle_fills_saved_axes`, `local_program_metric_name`, `stored_inline_owner_lead_for_cut` 공통 경로 사용, 샘플 전용 조건·클램프 없음. (충족)
- **시각 증적**: 원본 38/38쪽에서 3쪽 `33.81/34.43%` → **99.98/99.50%**, 7쪽 `96.18/96.36%` → **98.22/98.57%**, 19쪽 `93.32/94.24%` → **99.08/99.29%**, 하락 쪽 0건. Native 최저 **93.27%** (`<90=0`), WASM 23쪽(`89.92%`)은 `HY헤드라인M` 부재 및 PDF 부분 글꼴 cmap 부재에 대한 정식 글꼴 예외(`p23-geometry-and-supply.json`, `p23-font-evidence.json`, `p23-font-gate.json`, 글자 영역 1px 이내 일치) 충족. 편람 383쪽 **99.97%**, 기여자 공통 보호 8/8 **100.00%**, lossless roundtrip `diff=0, r2=0`. (충족)
- **로컬·CI 검증**: `git merge-tree --write-tree upstream/devel HEAD`·`git diff --check` 통과, `rust-test-suite-manifest.mjs --check` 통과, 집중 회귀 3종(`grouped_textbox_font_reflow` 3/3, `pest_manual_stored_inline_cell_origin` 1/1, `page_hide_on_page` 5/5) 전부 PASS, GitHub Full CI (`Build & Test`, `Canvas visual diff`, `CI Impact Policy`) 전체 `SUCCESS` (`local_validation.md` 4.3.0 재사용 조건 충족). (충족)

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10176`에 한국어 존댓말로 감사 인사, merge SHA, 검증 요약(3·7·19쪽 개선, 집중 회귀 9/9 통과, 23쪽 글꼴 예외 확인)을 게시한다.
