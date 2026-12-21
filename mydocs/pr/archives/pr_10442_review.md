# PR #10442 검토 — 글 추출과 훑기에서 각주·미주와 그림 캡션 보존

## 최종 판정

**승인**

- 원 PR head `828474c3b54e10ac7283f6bca41bf2ff5a87705a` · 통합 기준 `f585f7f4fae0d212b25858671fc8475d0bb698b9` · 최종 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`
- [원 PR #10442](https://github.com/edwardkim/rhwp/pull/10442) · 작성자 `turbobit` · reviewer `jangster77`
- 관련 이슈 관련 이슈 없음

## 체리픽 적용

- `828474c3b54e10ac7283f6bca41bf2ff5a87705a` → `991dd4a99b2ef3c7dde2ff3cf794f93f0d30536e`

## 변경 범위와 검토

각주·미주 번호와 글, 그림 캡션을 출력 순서에 넣고 자동번호 빈칸을 제거합니다. 표 캡션과 훑기의 번호 제외 및 중첩 문단의 동작을 확인했습니다.

`text_file_notes_captions` 6건 및 실제 Chrome 조회 A/B. 웹한글 API는 원 작성자가 텍스트 동작 비교에 사용했습니다.

[공통 검증](../assets/integration_20261217_10442_10453/README.md) · [실제 API 및 반복 저장 기준판](../assets/integration_20261217_10442_10453/actual-wasm-base.json) · [최종 후보](../assets/integration_20261217_10442_10453/actual-wasm-final.json) · [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json)

## Merge 후 원 PR 조치

최종 통합 PR과 CI URL, 원 head 및 merge SHA를 명시하고 검증 내용과 대표 비교·오버레이를 실제 이미지로 게시합니다. 적용 범위의 원 PR 및 완료 이슈를 종료합니다.
