# PR #10236 리뷰 — CFB 디렉터리 형제를 UTF-16 코드 단위로 정렬 (#10078)

## 최종 판정

**승인** — rhwp 첫 외부 기여 PR(`RionHwang0`)로, 변경이 주장 범위(`Refs #10078` 1번 항목), MS-CFB 2.6.4 사양, Rust 테스트 스위트 매니페스트 검사, 집중 회귀(`issue_10078_cfb_utf16_sibling_order` 3/3 통과) 및 원 PR Full CI(37/37 통과)를 보정 없이 그대로 충족한다.

- **merge 전 조건**: 이 검토 기록 trailing commit의 `review-only fast-pass` required check 통과 및 최신 `devel` 병합 가능 상태를 확인한 뒤 승인 리뷰를 등록하고 일반 병합한다. contributor fork 브랜치는 삭제하지 않고 유지한다.

~~~text
base route: collaborator_external_pr.md + first_time_contributor.md
modifiers: intake_and_review.md, local_validation.md, review_only_fast_pass.md
loaded documents: pr_review_workflow.md, pr_review/README.md, pr_review/intake_and_review.md, pr_review/collaborator_external_pr.md, pr_review/first_time_contributor.md, pr_review/local_validation.md, pr_review/review_only_fast_pass.md, pr_review/review_template.md
current head: 9b1efc8c9f6cd2a212e851162364026b44643f58
~~~

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR · 작성자 · base | [#10236](https://github.com/edwardkim/rhwp/pull/10236) / `RionHwang0` (첫 외부 기여자) / `devel` (`affde1d04fe6`) |
| 원 head · maintainer 보정 | `9b1efc8c9f6cd2a212e851162364026b44643f58` (1커밋) / 코드 보정 없음 |
| reviewer · 지정 확인 | `postmelee` (`requested_reviewers` API 재확인 완료, 2026-12-12) |
| 원 PR CI | `Build & Test`·`Canvas visual diff`·`CI Impact Policy` 등 37/37 `SUCCESS`, `MERGEABLE/CLEAN` |

## 변경과 검토 범위

- `src/serializer/mini_cfb.rs`:
  - 디렉터리 형제 red-black 트리 정렬 키의 대문자 변환을 `char::to_uppercase`(`ß` → `SS` 등 길이 확장 가능)에서 1:1 단일 문자 대문자 변환(`cfb_uppercase`)으로 교체해 원본 이름과 UTF-16 길이가 달라지지 않게 했다.
  - 정렬 기준을 UTF-8 바이트 길이(`String::len`)에서 MS-CFB 2.6.4 사양대로 `(encode_utf16().count(), encode_utf16())` 순서로 수정해 한글 1글자 이름(UTF-16 1단위, UTF-8 3바이트)이 영문 2글자 이름(UTF-16 2단위)보다 앞에 놓이도록 고쳤다.
- `tests/cases/issue_10078_cfb_utf16_sibling_order.rs`:
  - 독립 `cfb` 크레이트 리더로 한글·영문 혼합 스트림 이름 정렬(`hangul_names_sort_by_utf16_length`)과 `ß` 포함 1:1 대문자 길이 불변(`uppercasing_keeps_one_char_for_one`)을 검증하고, 실제 제품 경로인 `replace_ole_stream` → `all_ole_streams`에서 한글 이름 스트림이 포함된 중첩 OLE CFB 재포장·재열기 및 root CLSID 보존(`repacked_ole_container_with_hangul_stream_names_reopens`)을 검증한다.

## 검증 요약

- **로컬 재검증** (`9b1efc8c9f6c`, macOS Apple Silicon):
  - `git diff --check`, `git merge-tree --write-tree upstream/devel HEAD`(`30828e7a930c`, 최신 `devel` 대비 revert·충돌 위험 없음 확인), `rust-test-suite-manifest.mjs --check` 통과.
  - `issue_10078_cfb_utf16_sibling_order` **3 / 3 통과**.
- **조판·이전 저장본 영향**: 조판 경로 변경 없음. 이전 버전이 한글 이름 형제 스트림을 잘못된 순서로 기록한 손상 CFB가 아니라 표준 MS-CFB 2.6.4 순서를 생성하게 되어 표준 리더(`cfb` 크레이트 및 한컴/OLE 리더)와의 호환성이 복원된다.

## Merge 후 처리 계획

승인 리뷰 등록 및 `devel` 일반 병합 후 contributor fork 브랜치를 보존하고, 작업지시자 확인을 거친 첫 기여 환영·감사 코멘트를 `#10236`에 게시한다(`Refs #10078` 1번 항목 부분 해결이므로 이슈 `#10078`은 유지).
