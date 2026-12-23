# PR #10700 리뷰 — 웹 메뉴와 도구 상자의 클립보드 붙이기

## 최종 판정

**메인터너 보정 후 수용 가능 — 최종 통합 후보의 로컬 검증 완료, 병합 전 통합 head CI 조건 적용.**

## 접수 및 적용

- 원 PR [#10700](https://github.com/edwardkim/rhwp/pull/10700), anthem82, base `devel`, 변경 파일 6개, 관련 이슈 [#10696](https://github.com/edwardkim/rhwp/issues/10696).
- reviewer jangster77 배정 및 API 확인 후 원 head `2107a071789ed62b3c349df0ce0353f64e06a35a`를 fetch했다.
- 통합 base `0f41af15295350b520873118683104e20767fc95`, 순서 2/5, 체리픽 `64121346ab883c7723caf9d10788200f50f226cc`. 충돌 없음. 최종 제품 head `a3546bf91ee58cf6ef2d6618824279a67af5e294`.
- [전체 원 head·체리픽 매핑](../assets/integration_10705_20261223/cherry-pick-map.json).

## 주장별 검증

복사→붙이기, 오려두기→붙이기, 외부 클립보드→메뉴 붙이기, 읽기 권한 거부 시 내부 복사본을 실제 UI로 확인했다.

**메인터너 보정** `9957abfe0722e2e88566ade8c67aeabfc0c1035a`: 읽기 응답을 지연한 뒤 새 문서를 열면 새 문서에 `stale text`가 삽입되는 실제 반례를 발견했다. 문서 generation과 양식 모드를 검사해 늦은 응답을 폐기한다. 동일 E2E를 추가해 재검증했다. [보정 근거](../assets/integration_10705_20261223/clipboard-maintainer.md).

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
