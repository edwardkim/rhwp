# PR #10194 리뷰 — 표 칸 배경 그림 넣기·지우기와 경로 API (#9146 후속)

## 최종 판정

**승인** — 원 PR head `a99e6436a704`가 주장 범위(본문 표·중첩 표 경로 기반 칸 배경 그림 넣기·지우기 네이티브 및 WASM API, 한/글 2022 `InsertBackgroundPicture` 계약 일치, 되돌리기·거절 무변화·HWP/HWPX 2회 반복 저장 보존)의 구현, 로컬 집중 회귀 및 GitHub Full CI를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit을 `anthem82/rhwp`의 `task/9146-cell-background-image-by-path`에 push한 뒤 최신 trailing head의 required check(`Build & Test`, `CI Impact Policy`)와 `MERGEABLE/CLEAN` 상태, 작업지시자의 push·merge 승인을 확인한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: a99e6436a704f55bddcad0cb5e35bc2530ed62cf
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10194](https://github.com/edwardkim/rhwp/pull/10194) / `anthem82` / `devel` (`b18356dd5ff2`) |
| 원 head · branch | `a99e6436a704` (`anthem82:task/9146-cell-background-image-by-path`, `maintainerCanModify=true`) |
| 관련 이슈 | Refs [#9146](https://github.com/edwardkim/rhwp/issues/9146) (이미 `#9890`으로 닫힌 이슈의 후속 PR) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-11) |
| 규모 · 작성 시점 상태 | 14파일 (+961/-0), 2커밋, Non-Draft, `MERGEABLE/CLEAN`, GitHub Full CI 33/33 `SUCCESS` |

## 변경과 검토 범위

- `src/document_core/commands/cell_background_image.rs`, `table_path_ops.rs`, `mod.rs`: `set_cell_background_image_native`·`clear_cell_background_image_native` 및 경로판(`*_by_path_native`)을 추가했다. 칸의 기존 테두리·대각선·중심선을 보존하고 `FillType::Image`(`ImageFillMode::FitToSize`) 채우기만 교체·제거하며, 동일 바이트·확장자의 칸 배경 그림은 `BinData`와 `BorderFill`을 공유한다. 각 공개 함수 본문에서 `sections[section_idx].raw_stream = None`을 직접 무효화하고, 입력·경로·개체 테두리 표 거절을 자원 등록 전에 수행해 실패 시 무변화를 보장한다.
- `src/wasm_api.rs`: `setCellBackgroundImage`, `clearCellBackgroundImage`, `setCellBackgroundImageByPath`, `clearCellBackgroundImageByPath` WASM 바인딩을 노출한다.
- `tests/cases/issue_9146_cell_background_image_by_path.rs`, `tests/fixtures/issue_9146/cell_bg_*.{hwpx,png}`: 한/글 2022 `InsertBackgroundPicture` 자동화 저장본 6종 대조, 되돌리기·거절 무변화, HWP·HWPX 2회 왕복 반복 저장(`background_images_survive_repeated_saves`), SVG `<image` 출력 검사를 추가했다.

## 조판 원칙 및 편집·반복 저장 검토

- **조판 영향**: 조판·파서·직렬화기 코드를 바꾸지 않으며 기존 `BorderFill` 그림 채우기 렌더링·저장 경로를 그대로 소비하므로 별도 Visual Sweep은 비해당이다.
- **편집·반복 저장 검증**: 실제 공개 API와 `export_hwp_native`/`export_hwpx_native` → `from_bytes` 2회 연속 왕복에서 본문·중첩 칸 `BorderFill` 의미, `BinData` 바이트, 본문 텍스트 보존을 확인했다. 저장 레코드 배치는 바꾸지 않아 이전 릴리스 저장본 항목은 비해당이다.
- **로컬·CI 검증**: `git merge-tree --write-tree upstream/devel HEAD`·`git diff --check` 통과, `rust-test-suite-manifest.mjs --check` 통과, 최소 글꼴 환경 집중 회귀 `issue_9146_cell_background_image_by_path` 통과 및 `issue_2724_passthrough_invalidation_guard` **5/5 PASS**, 원 head `a99e6436a704`의 GitHub Full CI (`Native Skia tests`, `Build & Test`, `CI Impact Policy` 등 33/33) 전체 `SUCCESS` (`local_validation.md` 4.3.0 재사용 조건 충족).

## Merge 후 contributor PR comment 계획

병합 완료 후 `#10194`에 한국어 존댓말로 감사 인사, merge SHA, 집중 회귀·반복 저장·`#2724` 무효화 가드 검증 및 `review-only fast-pass` 결과를 게시한다.
