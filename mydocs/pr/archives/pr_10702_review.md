# PR #10702 리뷰 — 쪽 테두리 편집 시 그림·그러데이션 배경 보존

## 최종 판정

**승인 — 최종 통합 후보의 로컬 검증 완료, 병합 전 통합 head CI 조건 적용.**

## 접수 및 적용

- 원 PR [#10702](https://github.com/edwardkim/rhwp/pull/10702), anthem82, base `devel`, 변경 파일 3개, 관련 이슈 [#10698](https://github.com/edwardkim/rhwp/issues/10698).
- reviewer jangster77 배정 및 API 확인 후 원 head `ce5e62953a00ca5a9cdb79bdcc5896a92251fd63`를 fetch했다.
- 통합 base `0f41af15295350b520873118683104e20767fc95`, 순서 4/5, 체리픽 `ed2b84ad13b61e6abf96aa11f32dd99b36ebbde8`. 충돌 없음. 최종 제품 head `a3546bf91ee58cf6ef2d6618824279a67af5e294`.
- [전체 원 head·체리픽 매핑](../assets/integration_10705_20261223/cherry-pick-map.json).

## 주장별 검증

그림 배경 HWPX와 그러데이션 HWP에서 위쪽 테두리 변경 후 배경 종류 유지, 채우기 없음 명시 선택 및 Undo 후 복원을 확인했다. 기존 Rust create_border_fill_from_json은 borderFillId의 원본 정의를 복제하고 gradient/image의 fill을 보존한다.

칸 테두리·배경의 복수 칸 편집 및 그림·그러데이션 신규 작성은 원 PR 범위 밖이다.

## 검증 입력과 범위

- [imgbrush_total_page_fill.hwpx](../../../samples/issue2816/imgbrush_total_page_fill.hwpx) SHA-256 `75d28e63f4610c751ea9cc56a41634c3f7a7761b817170a6b84acfa90511237f` (base에 커밋된 입력).
- [NewYear_s_Day.hwp](../../../samples/basic/NewYear_s_Day.hwp) SHA-256 `1be2736df6b21687f5c1627bac307cc689171928f6ceb0a235af0bc727eb6372` (base에 커밋된 입력).

Studio의 선택·입력·편집 UI 변경이며 Rust 조판·렌더러·Native 출력 경로 및 저장 형식은 동일하다.
실제 변경된 편집 경로를 Chrome에서 확인하며, 정본 보호 전쪽 Visual Sweep과 Native Skia 재검증은 비해당이다.
조판 엔진 공통 원칙을 변경하지 않는다. 비교 PDF를 새로 정의하지 않는다.
동일 Rust source의 fresh dev WASM을 재사용했으며 로컬 최종 검사와 원 PR별 브라우저 결과는
[통합 검증 기록](../assets/integration_10705_20261223/validation.md)에 기록한다.

## 통합 코드 CI

[통합 PR #10706](https://github.com/edwardkim/rhwp/pull/10706)의 코드 head
`b7be28e180c714243c4f8525bf16983d8550bbe3`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51335982944),
[Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/51335982544), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51335982867),
[CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51340536019) 성공. [전체 결과](../assets/integration_10705_20261223/code-ci.json).

## Merge 후 contributor PR comment 계획

통합 PR 병합 SHA와 CI 성공을 확인한 뒤 지정 리뷰어가 원 head, 최종 판정, 실제 E2E 결과,
반영 범위와 보정 내역을 정식 Comment review로 게시한다. 관련 이슈의 해결 근거를 게시해 종료하고 원 PR의 리뷰 요청을 정리한 뒤 종료한다.
