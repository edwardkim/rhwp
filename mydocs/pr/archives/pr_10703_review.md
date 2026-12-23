# PR #10703 리뷰 — 셀 블록 글자·문단 모양 단축키

## 최종 판정

**승인 — 최종 통합 후보의 로컬 검증 완료, 병합 전 통합 head CI 조건 적용.**

## 접수 및 적용

- 원 PR [#10703](https://github.com/edwardkim/rhwp/pull/10703), anthem82, base `devel`, 변경 파일 5개, 관련 이슈 [#10699](https://github.com/edwardkim/rhwp/issues/10699).
- reviewer jangster77 배정 및 API 확인 후 원 head `a9f32b9844c37db9b6632d11b53e3c69410c3adb`를 fetch했다.
- 통합 base `0f41af15295350b520873118683104e20767fc95`, 순서 5/5, 체리픽 `cbff356650ac9563475cfca41ea155573da51667`. 충돌 없음. 최종 제품 head `a3546bf91ee58cf6ef2d6618824279a67af5e294`.
- [전체 원 head·체리픽 매핑](../assets/integration_10705_20261223/cherry-pick-map.json).

## 주장별 검증

1×3 표 앞 두 칸(첫 칸 두 문단)을 선택한 뒤 Ctrl+B, Alt+L 장평 120%, Alt+T 줄 간격 90%를 실제 키와 대화상자로 적용했다. 고르지 않은 셋째 칸 및 선택 유지, Undo 세 번의 복원을 확인했다.

보호 셀의 기존 키 차단을 유지한다. 서로 다른 서식의 초기값 표시는 기존 커서 칸 기준이고 F6 스타일은 범위 밖이다.

## 검증 입력과 범위

- 브라우저 E2E에서 합성 문서 또는 실제 Clipboard API 입력을 생성한다.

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
