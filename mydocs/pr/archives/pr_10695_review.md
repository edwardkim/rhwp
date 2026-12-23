# PR #10695 리뷰 — 본문 선택 중 중첩 표 음영 겹침

## 최종 판정

**승인 — 최종 통합 후보의 로컬 검증 완료, 병합 전 통합 head CI 조건 적용.**

## 접수 및 적용

- 원 PR [#10695](https://github.com/edwardkim/rhwp/pull/10695), holelung, base `devel`, 변경 파일 5개, 관련 이슈 [#10694](https://github.com/edwardkim/rhwp/issues/10694).
- reviewer jangster77 배정 및 API 확인 후 원 head `c36035b92ae1fb40cacf57afc3e0f890ae948a99`를 fetch했다.
- 통합 base `0f41af15295350b520873118683104e20767fc95`, 순서 1/5, 체리픽 `b407b5bcc45634378e1d915fa44e0eaf4169916b`. 충돌 없음. 최종 제품 head `a3546bf91ee58cf6ef2d6618824279a67af5e294`.
- [전체 원 head·체리픽 매핑](../assets/integration_10705_20261223/cherry-pick-map.json).

## 주장별 검증

본문 선택 음영의 표 사각형 중 동일 쪽에서 다른 사각형이 전부 덮는 경우만 제외한다. 본문 선택 범위·복사·삭제 경로는 동일하다. `form-002.hwp` 9쪽의 안쪽 표 음영 중복과 긴 선택·스크롤·실행 취소를 검증했다.

원 PR에 명시된 바깥 표가 선택되지 않은 경우의 엔진 조회 한계는 남아 있다. 이 PR은 #10694의 겹쳐 칠하는 경우를 해결한다.

## 검증 입력과 범위

- [form-002.hwp](../../../samples/hwpx/hancom-hwp/form-002.hwp) SHA-256 `070d46beaf5db901c931d8a7ed34bc4e41a42e9dfcb7f46f7d9ef219da905cfb` (base에 커밋된 입력).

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
