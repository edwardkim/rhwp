# PR #10449 검토 — 중첩 표 누름틀의 속성 조회·수정·지우기

## 최종 판정

**승인**

- 원 PR head `408e012889903714f449a2dfb78696873650f989` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10449](https://github.com/edwardkim/rhwp/pull/10449) · 작성자 `turbobit` · reviewer `jangster77`
- 관련 이슈 관련 이슈 없음

## 체리픽 적용

- `408e012889903714f449a2dfb78696873650f989` → `8b55bd3e3a138daa34e2eff3db01f838bb198712`

## 변경 범위와 검토

중첩 표 경로를 따라 필드를 찾고 같은 경계의 다른 필드를 보존합니다. Studio의 실제 지우기 경로를 검토했습니다.

`nested_click_here_by_path` 6건. 실제 Chrome 깊이 1·2·3, 조회·수정·삭제 후 둘째 필드만 남는 반복 저장과 Studio 단위 테스트 2,980 passed/2 skipped.

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
