# PR #10222 리뷰 — 시스템 대체 글꼴 미설치 환경의 호환 PDF 제목 보존

## 최종 판정

**승인** — 변경이 주장 범위, Rust 테스트 스위트 매니페스트 및 단위 티어 정책 검사, 집중 단위 회귀(`compatibility_pdf_shapes_missing_font_with_bundled_cjk` 등 3/3 통과) 및 원 PR Full CI(39/39 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 5e2a7cabaf1fa8cc8f2e8f775be4c90fd8d971b6
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10222](https://github.com/edwardkim/rhwp/pull/10222) / `seo-rii` / `devel` (`817718b8ab3f`) |
| 원 head · 커밋 수 | `5e2a7cabaf1fa8cc8f2e8f775be4c90fd8d971b6` (1커밋) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 39/39 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/renderer/pdf.rs`:
  - `compatibility_pdf_font_resolver`를 도입해 호환 PDF(`svg2pdf`) 변환용 `usvg::Options`를 구성한다.
  - `fallback_serif`가 기본 시스템 명조(`default_serif_family()`)인데 `fontdb`에 해당 글꼴이 없고 번들 `Noto Sans KR`이 존재할 때에만, 기존 `select_font`가 `None`을 반환하면 번들 `Noto Sans KR`(요청된 weight/stretch/style 반영)로 초기 텍스트 런 face를 선택해 `usvg`의 문자별 fallback이 동작할 수 있게 했다.
  - 일반 시스템 글꼴이 있는 환경과 사용자가 별도 `fallback_serif`를 명시한 경우에는 기존 `select_font` 경로를 그대로 사용하여 출력을 바이트 단위로 보존한다.
  - 단위 테스트 `compatibility_pdf_shapes_missing_font_with_bundled_cjk`를 추가해 기본 명조가 없는 `fontdb`에서 미설치 글꼴(`한컴 윤체 B`) 제목(`KTX 소요시간`)이 `Noto Sans KR`로 정상 셰이핑·PDF 변환되고, 명시 글꼴(`RHWP Public Batang`)은 그대로 선택됨을 검증한다.

## 검증 요약

- **로컬 재검증** (`5e2a7cabaf1f`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`6c945d91f5fa`), `rust-test-suite-manifest.mjs --check`, `rust-unit-test-tiers.mjs --check` 통과.
  - `renderer::pdf::tests` (`compatibility_pdf_shapes_missing_font_with_bundled_cjk` 등) **3 / 3 통과**.
- **일반 조판·저장 결과 영향**: 조판을 마친 SVG를 호환 PDF로 변환하는 `usvg` 글꼴 리졸버 단계에만 적용되며 문서 조판(Native Skia·WASM·SVG 레이아웃)과 HWP/HWPX 저장 결과에는 영향을 주지 않는다.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후, 작업지시자 확인을 거친 감사 코멘트를 `#10222`에 게시한다.
