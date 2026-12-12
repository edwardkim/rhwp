# PR #10207 리뷰 — HWPML 2.7 머리말·꼬리말·그림·자동 번호와 글자·문단·표 여백 속성 지원 (#9031)

## 최종 판정

**승인** — 변경이 주장 범위(`Closes #9031`, `Refs #10206`), Rust 테스트 스위트 매니페스트 검사, HML 파서·직렬화·왕복 집중 회귀(`hml_parser`·`hml_serializer`·`issue_9031_hml_header_footer_picture` 74/74 통과), 신규 sample 보안 검사(`security_corpus_regression` 6/6 통과), 중앙선거관리위원회 HWPML 2.7 법규 2종(`190471` 17쪽·`190472` 21쪽) 및 합성 대조군 2종 전쪽 시각 증적(최저 99.20/99.26% ~ 100.00%)과 원 PR Full CI(37/37 통과)를 모두 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다.

~~~text
base route: collaborator_external_pr.md
modifiers: intake_and_review.md, local_validation.md, visual_fixture_evidence.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/local_validation.md, pr_review/visual_fixture_evidence.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 292bddcb86af4a86e204be4b60b7a8a35015b4ba
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10207](https://github.com/edwardkim/rhwp/pull/10207) / `planet6897` / `devel` (`eff4f9b5ee5b`) |
| 원 head · 코드 head | `292bddcb86af4a86e204be4b60b7a8a35015b4ba` (코드·테스트: `bce8f73a6d`, 후속 3커밋은 검증 자료 및 `.gitattributes` TSV 보존 규칙) |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 37/37 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/parser/hml/{reader.rs,adapter.rs}`:
  - HWPML 버전 게이트에 `2.7`을 추가하고 빈 `ParaShape=""` 문단을 기본 문단 모양으로 해석한다.
  - `TEXT/HEADER`·`FOOTER`(`ApplyPageType`, `PARALIST@VertAlign` → `list_attr` bit 21–22), `TEXT/PICTURE`(`SHAPEOBJECT`·`SHAPECOMPONENT`·`IMAGERECT`·`IMAGECLIP`·`INSIDEMARGIN`·`IMAGE` 및 `TAIL/BINDATASTORAGE/BINDATA` base64·선택적 raw deflate 크기 상한 디코딩), `AUTONUM`(쪽 번호·전체 쪽수)을 공통 IR(`Control::Header`·`Footer`·`Picture`·`AutoNumber` 및 `bin_data_list`/`bin_data_content`)로 변환한다.
  - `CHARSHAPE`(`BOLD`·`ITALIC`·`EMBOSS`·`ENGRAVE`·`SUPERSCRIPT`·`SUBSCRIPT`), `PARASHAPE`(줄 나눔 단위·외톨이줄·다음 문단과 함께·문단 보호·앞 쪽 나눔·한 줄 입력), 표 `OUTSIDEMARGIN` 및 `CELL@HasMargin="false"`(`apply_inner_margin=false`)를 HWP5 공통 속성 비트로 매핑한다.
- `src/serializer/hml/{head.rs,body.rs,preflight.rs}`: 새로 읽는 단순 글자·문단·표 여백 속성을 비기본값일 때 HML로 다시 직렬화하며(이전 릴리스의 preflight는 비기본값을 차단했으므로 기존 저장본 호환성 유지), 아직 직렬화하지 않는 머리말·꼬리말·그림·자동 번호는 손실 방지를 위해 저장 차단을 유지한다.
- `tests/cases/issue_9031_hml_header_footer_picture.rs`, `tests/hml_parser.rs`, `tests/hml_serializer.rs`: 영역 소속·그림 바이트·꼬리말 `VertAlign` 상하 관계·손실 저장 차단·단순 속성 HML 왕복(`simple_attributes_round_trip_through_hml_save`) 6건과 기존 미지원 인라인 예시(`<PICTURE/>` → `<ELLIPSE/>` + 빈 `<PICTURE/>` 무경고 파싱) 갱신을 포함했다.

## 시각 증적 및 로컬 재검증 요약

- **시각 증적 직접 확인**:
  - `samples/hml/issue_9031/190471.hwp` ↔ `pdf/issue_9031/190471-2024.pdf` (17/17쪽): Native 최저 **99.20%**(2쪽, 나머지 16쪽 **100.00%**), fresh WASM 최저 **99.26%**(2쪽, 나머지 16쪽 **100.00%**). `190471_review_001.png`(`100.00%`)에서 머리말 선관위 로고 그림·하단선·본문 법령 스타일·꼬리말 `1 / 17` 자동 번호 일치를 확인했다.
  - `samples/hml/issue_9031/190472.hwp` ↔ `pdf/issue_9031/190472-2024.pdf` (21/21쪽): Native·fresh WASM 전쪽 **100.00%** (`190472_review_001.png` 직접 확인).
  - `issue_9031_synthetic.hml`(2쪽)·`issue_9031_synthetic_top.hml`(2쪽)·`formatting_table.hml`(1쪽): Native·fresh WASM 전쪽 **100.00%** (기존 `samples/hml/aligns.hml` 8·10쪽 짝수 쪽 안쪽/바깥쪽 정렬 차이는 base와 동일한 기존 렌더러 이슈 `#10206`으로 분리 추적됨을 `base-native/aligns_silhouette.tsv`로 대조 확인).
  - 원 PR 제출 행정업무운영 편람 383쪽(`passed`, 최저 `99.97%`) 확인.
- **로컬 재검증** (`292bddcb86af`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`19df3fa51e62`), `rust-test-suite-manifest.mjs --check` 통과.
  - `hml_parser`·`hml_serializer`·`issue_9031_hml_header_footer_picture`: **74 / 74 통과**.
  - `security_corpus_regression` (신규 HML 표본 4건): **6 / 6 통과**.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 `#10207`에 한국어 존댓말로 병합 완료 코멘트(merge SHA 포함)를 게시하고 연결 이슈 `#9031`에 증적 요약을 남긴 뒤 종료를 확인한다(`#10206`은 별도 추적 이슈이므로 유지).
