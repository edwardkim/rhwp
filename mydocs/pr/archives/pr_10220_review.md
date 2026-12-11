# PR #10220 리뷰 — 브라우저 캔버스와 호환 PDF의 비교 DPI 일치화

## 최종 판정

**승인** — 변경이 주장 범위, E2E 스크립트 구문·비교 경로 분리 검증 및 원 PR Full CI(39/39 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 98959b267c7066c8dfeb877bcf956e7e8c30728a
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10220](https://github.com/edwardkim/rhwp/pull/10220) / `seo-rii` / `devel` (`eb2ed2bebfd9`) |
| 원 head · 커밋 수 | `98959b267c7066c8dfeb877bcf956e7e8c30728a` (1커밋) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 39/39 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `rhwp-studio/e2e/pdf-render-diff-report.mjs`: Poppler 호환 PDF 래스터화에 실제 전달되는 정수 DPI(`config.rasterDpi = Math.max(1, Math.round(72 * config.scale))`)를 브라우저 Canvas2D의 96 DPI 기준 배율(`CANVAS_PAGE_DPI = 96`, `config.browserCaptureScale = config.rasterDpi / CANVAS_PAGE_DPI`)로 환산해 `renderPageToCanvas`에 전달하고, Markdown 요약 리포트에 `- browser capture scale`을 기록한다.
- 직접 PDF 호환 게이트(`directComparison`: `pdfRasterPath` ↔ `directRasterPath`, 양쪽 모두 Poppler `config.rasterDpi`)는 기존 그대로 유지되고, 브라우저 호환 리포트 비교(`reportComparison`: `referencePath` ↔ `pdfRasterPath`)만 동일 물리 DPI로 정합화되어 기존 96 DPI 대 72 DPI 크기 불일치 경고(`basic/KTX.hwp` `1123×794` 대 `841×595`)가 해소된다.

## 검증 요약

- **로컬 재검증** (`98959b267c70`, macOS):
  - `node --check rhwp-studio/e2e/pdf-render-diff-report.mjs`, `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`1a33eb2cbc32`) 통과.
  - 원 PR GitHub CI에서 E2E / `Frontend package gates` / `Canvas visual diff` / `Build & Test` 전체 통과 확인.
- **조판·저장 결과 영향**: 비해당 — E2E 시각 리포트 비교 스크립트의 참조 캔버스 캡처 배율만 정정하며 엔진·렌더러·저장 출력은 변경하지 않음.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 `#10220`에 한국어 존댓말로 병합 완료 코멘트(merge SHA 포함)를 게시한다.
