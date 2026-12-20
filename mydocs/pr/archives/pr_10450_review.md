# PR #10450 검토 — 자리차지 표의 열·행 크기 지정

## 최종 판정

**승인**

- 원 PR head `f7e135c94f327c73718a236b3258bdd0b6e7c322` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10450](https://github.com/edwardkim/rhwp/pull/10450) · 작성자 `turbobit` · reviewer `jangster77`
- 관련 이슈 관련 이슈 없음

## 체리픽 적용

- `f7e135c94f327c73718a236b3258bdd0b6e7c322` → `046541d29e54cb172825e8f6aacf539bd2257f3c`

## 변경 범위와 검토

`createTableEx`가 글자처럼 취급 여부와 무관하게 열 너비와 행 높이를 전달합니다. 오류의 원자성과 기본 크기를 검사합니다.

`create_table_ex_sizes` 4건. 실제 Chrome에서 두 모드 및 5개 형식·재저장 경로의 열 너비 [6000,12000,24000] HU와 행 높이 [3000,5000] HU 보존.

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
