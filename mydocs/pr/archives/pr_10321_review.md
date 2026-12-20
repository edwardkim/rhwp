# PR #10321 리뷰 — perf(typeset): 미주 재생의 수식 캐시 해시와 어울림 기준 비교 비용을 줄인다 (#10177)

## 최종 판정

**승인 — 원 PR이 주장한 변경의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10321) · 작성자 `turbobit` · reviewer `jangster77`
- 원 head `b636f47f41df13b20ee3d784182cf9b33baede7e`, 체리픽 순서 14/16, 적용 전 `effa73adcd48d0813d5780190c4553ec333083cf`, 적용 후 `a4d1d07c278fa650ec10bfc62cd7b75010332fef`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10321/applied-commits.txt)

## 변경과 검토 범위

수식 캐시가 해시 적중 뒤 저장 키와 판별값을 대조하는 계약을 확인했습니다. 어울림 기준 비교는 기준 문단·글 시작·글 너비·줄 밴드에 대응합니다. 성능 범위는 미주 재생이며 원 PR 벤치 수치는 통합 후보에서 별도로 검증합니다.

## 검증

검사 항목은 `issue_10177_extent_resume_verdict`, `endnote_remeasure_work`입니다.

## Merge 후 contributor PR comment 계획

미주 시험지 4종의 페이지 수와 Native 페이지 구조가 같았습니다. 같은 Mac의 7회 교차 측정에서 미주 시험지 4종의 Native·fresh WASM 중앙값이 내려갔습니다.

## 조판 원칙 준수 검토

**비해당.** 수식 캐시의 해시 계산 및 미주 replay의 기준 비교 비용 변경입니다. 5개 문서의 페이지 소속과 실제 실행 시간을 별도로 검증했습니다.

## 미주 시험지 속도 대조

같은 Mac에서 초기 실행을 제외하고 고정 devel과 후보를 번갈아 각 7회 실행했습니다. 시험지 4종과 대조 문서의 전체 쪽수는 같았고 Native 페이지 구조 차이는 0쪽입니다. 시험지 4종의 후보 중앙값은 Native에서 약 4~6%, WASM에서 약 4~5% 감소했습니다. 대조 문서 WASM은 73.87ms에서 76.44ms였으며 두 측정의 범위가 겹칩니다.

[Native 반복 측정](../assets/integration_20261214_unassigned/10321/verification/endnote-performance-native.json) · [WASM 반복 측정](../assets/integration_20261214_unassigned/10321/verification/endnote-performance-wasm.json)
