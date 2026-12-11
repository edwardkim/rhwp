# PR #10215 리뷰 — 원 수식 글꼴 미공급 시 낱 글리프 상자(`FontGlyph`)의 `%`를 Native·인쇄 SVG에서 의미 문자로 렌더링

## 최종 판정

**승인** — 변경이 주장 범위(`Refs #10138`, `#10139` 후속), Rust 테스트 스위트 매니페스트 검사, 기본·Native Skia(`--features native-skia`) 집중 회귀(`issue_10138_font_glyph_source_fallback`), 13종 문서 시각 증적(`base_head_png_identity.tsv` 및 확대 대조 PNG) 및 원 PR Full CI(39/39 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/visual_fixture_evidence.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: d5d305883bf0bf9758d78ff8cc674bb9d57ff8ef
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10215](https://github.com/edwardkim/rhwp/pull/10215) / `johndoekim` / `devel` (`ec06d8429c29`) |
| 원 head · 커밋 수 | `d5d305883bf0bf9758d78ff8cc674bb9d57ff8ef` |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 39/39 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/equation/hancom_glyphs.rs`: 기존 Canvas2D 전용 `single_source_glyph_fallback`을 `font_glyph_source_fallback(font_family, text, source_covers) -> Option<SourceGlyphFallback>`으로 승격해 `HYhwpEQ`와 `HancomEQN` 첫 family(따옴표·대소문자 무시)의 단일 PUA 문자 중 원 수식 글꼴이 커버하지 않는 글자를 `source_fallback_glyph`로 공통 판정한다.
- `src/renderer/equation/{canvas_render.rs,svg_render.rs}`, `src/renderer/skia/{equation_conv.rs,equation_conv/glyphs.rs}`: Canvas2D·인쇄 SVG·Native Skia 세 백엔드가 동일한 `font_glyph_source_fallback` 결과를 소비하도록 통일했다. Native Skia에서는 `source_face_candidates` / `source_face_covers`로 실제 원 글꼴 커버 여부를 확인하고, 미커버 시 글리프 런과 동일한 `draw_hancom_glyphs` 경로로 의미 문자(`%` 등)를 그리며 원 글꼴이 커버하거나 비대상 상자(타 글꼴·다글자·화살표 조각 등)인 경우 기존 렌더링을 바이트 단위로 유지한다.
- `tests/cases/issue_10138_font_glyph_source_fallback.rs`: 실제 한컴 저장본(`equation-cc9-modern-percent.hwpx`)의 `U+E042` 낱 글리프 상자와 공개 fixture 글꼴(`LastResortHE`, `RHWPExactKerningSmoke`, `RHWPEquationCJKRegular`)을 사용해 원 글꼴 공급/미공급 및 비대상 반례 경계를 SVG·Native Skia 양쪽에서 관계형으로 검증한다.

## 조판·렌더링 원칙 준수 및 시각 검증

- **공통 로직 및 백엔드 일관성**: 세 백엔드(`canvas_render.rs`, `svg_render.rs`, `skia/equation_conv.rs`)가 모두 `hancom_glyphs::font_glyph_source_fallback` 단일 판정을 소비하며 상자 원점·폭·기준선을 변경하지 않는다.
- **시각 증적 직접 확인**:
  - `equation-cc9-modern-percent.hwpx` (원 수식 글꼴 미공급 Native): `55.43% → 100.00%` (`equation-cc9-modern-percent-zoom.png`에서 기존 잘못된 `D` 글리프가 한컴 2020 Print와 동일한 `%`로 복원됨을 직접 확인; 원 글꼴 공급 Native·WASM은 `100.00%` PNG 바이트 불변).
  - `nov2022` 21쪽 (원 수식 글꼴 미공급 Native): `95%`·`99%` 신뢰구간 수식이 포함된 4쪽(`99.63%`, `nov2022-p004-native-absent-head-review.png`) 등 3쪽에서 `%` 의미 문자 복원 확인, 원 글꼴 공급본 및 나머지 대조 문서는 PNG 바이트 불변(`pages_with_different_png == 0`).
- **로컬 재검증** (`d5d305883bf0`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`301c58bdb863`), `node scripts/rust-test-suite-manifest.mjs --check` 통과.
  - `issue_10138_font_glyph_source_fallback` 기본 `release-test` 및 `--features native-skia` 실행 모두 통과.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 `#10215`에 한국어 존댓말로 병합 완료 코멘트(merge SHA 포함)를 게시한다(`Refs #10138`이므로 이슈 상태를 확인하되 임의 종료하지 않음).
