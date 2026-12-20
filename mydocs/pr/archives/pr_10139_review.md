# PR #10139 리뷰 — 원 수식 글꼴 부재 시 Canvas2D 수식 PUA 글리프 의미 문자 대체 (`#9455`)

## 최종 판정

**승인** — 원 PR head `a7a3622c06758b9e93d5f3e3c5baedfd92be83c2`가 주장 범위(원 수식 글꼴 부재 시 Canvas2D 수식 PUA 글리프의 의미 문자 대체, SVG/Canvas2D 공유 판정 helper, Studio 로컬 글꼴 커버리지 등록)의 구현, 회귀 검사, 로컬 검증 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `johndoekim/rhwp`의 `fix/issue-9455-canvas2d-equation-glyph-fallback`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`, `Canvas visual diff`)와 `MERGEABLE/CLEAN` 상태를 확인해 승인·병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md, visual_fixture_evidence.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/visual_fixture_evidence.md, pr_review/review_template.md
current head: a7a3622c06758b9e93d5f3e3c5baedfd92be83c2
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10139](https://github.com/edwardkim/rhwp/pull/10139) / `johndoekim` / `devel` (`ab3b4ce541a3`) |
| 원 head · branch | `a7a3622c06758b9e93d5f3e3c5baedfd92be83c2` (`johndoekim:fix/issue-9455-canvas2d-equation-glyph-fallback`, `maintainerCanModify=true`) |
| 관련 이슈 | Closes [#9455](https://github.com/edwardkim/rhwp/issues/9455) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 111파일 (코드 11파일 +603/-11, 계획 1파일, 시각 증적 99파일), 7커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 전체 `SUCCESS` |

## 변경과 검토 범위

- `src/renderer/equation/hancom_glyphs.rs`, `svg_render.rs`, `canvas_render.rs`, `src/renderer/web_canvas.rs`: `#9985`/`#10082`가 정한 원 수식 face 커버리지 판정을 `hancom_glyphs::source_fallback_glyph(family, glyph, covers)`로 공유해 SVG와 Canvas2D가 동일한 대체 문자를 선택하도록 통일했다.
- `rhwp-studio/src/core/equation-source-font-session.ts`, `wasm-bridge.ts`, `rhwp-studio/tests/equation-source-font-session.test.ts`, `rhwp-studio/e2e/equation-source-font-issue9455.test.mjs`: 승인된 로컬 글꼴의 수식 원 face 커버리지를 세대별로 중복 없이 등록·정리하고 E2E·브라우저 검증을 추가했다.

## 조판 원칙 준수 검토

| 검토 항목 | 확인 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 원 head `a7a3622c0675`에서 GitHub Full CI(`Build & Test`, `Canvas visual diff`, `CI Impact Policy`) 전체 `SUCCESS`, 로컬 `equation::` 149/149 PASS, Studio `equation-source-font-session.test.ts` 8/8 PASS | 충족 |
| 기존 이슈·해결 PR 선행 분석 | `#9985`·`#10082` 인쇄 프로필 SVG 판정 계약과 Canvas2D 불일치 원인을 대조함 | 충족 |
| 구현 근거와 일반성 | `hancom_glyphs::source_fallback_glyph` 공통 helper로 SVG·Canvas2D(`HancomGlyphs` 및 낱 글리프 상자) 판정 통일, 좌표 보정·클램프 없음 | 충족 |
| 측정·배치 일관성 | 원점·기준선·크기·기울임 행렬 생산값을 그대로 소비 | 충족 |
| 최종 출력 소비 계약 | 10개 수식 문서의 WASM absent(최저 91.27%)·WASM supplied(최저 91.36%)·Native supplied(최저 91.33%) 전쪽 TSV 및 Studio 조건 화면 확인 | 충족 |
| 분할·이어받기 계약 | 표 분할·이어받기 변경 없음 | 비해당 |
| 줄 소속과 점유 높이 | 수식 Canvas2D 글리프 대체만 변경 | 비해당 |
| 사례와 증거의 독립성 | 기존 10개 수식 원본·독립 한컴 Print PDF 대조 TSV 80종 및 확대 PNG 첨부 | 충족 |
| 기준값 변경 | baseline/golden 변경 없음 | 비해당 |
| 90% 통과 후 확대 판독 | `mydocs/pr/assets/issue_9455_canvas2d_equation_fallback/` 확대 수식 PNG 및 Studio 조건 화면 확인 | 충족 |

## 검증 입력 커밋 확인

- 기존 추적 수식 원본·기준 PDF 10종 재사용, `mydocs/pr/assets/issue_9455_canvas2d_equation_fallback/` TSV·PNG 증적 99개 모두 검토 commit(`a7a3622c0675`)에 포함.

## 로컬 및 GitHub 검증 결과

- `git merge-tree --write-tree upstream/devel HEAD` 통과 (`2dda3bd739`), `git diff --check upstream/devel...HEAD` 통과.
- 로컬 집중 검증:
  - `node --test rhwp-studio/tests/equation-source-font-session.test.ts` → **8 passed; 0 failed** (`112ms`).
  - `cargo test --locked --profile release-test --lib equation::` → **149 passed; 0 failed** (`0.07s`).
- GitHub Full CI (`a7a3622c0675`): `Build & Test` `SUCCESS`, `Canvas visual diff` `SUCCESS`, `CI Impact Policy` `SUCCESS`, 실패 0건 (`local_validation.md` 4.3.0 재사용 조건 충족).

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10139`와 `#9455`에 한국어 존댓말로 감사 인사, merge SHA, 검증 요약(SVG/Canvas2D 공유 판정·WASM 10종 수식 문서 전쪽 90% 이상·Studio 단위/E2E 통과)을 게시한다.
