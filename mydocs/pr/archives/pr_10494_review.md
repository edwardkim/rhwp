# PR #10494 리뷰 — fix(edit): 셀 높이·너비를 같게 — 이미 거의 같은 칸은 그대로 두고 경로판을 더함 (#9767)

## 최종 판정

**메인터너 보정 후 수용 가능 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10494](https://github.com/edwardkim/rhwp/pull/10494), @anthem82, devel, reviewer jangster77.
- 원 head `7ac480fb14ab8bbc7fa8b80c11f6d20cd7d3574b`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 Refs #9767, 원 PR이 다룬 부분만 검토.
- 원 커밋 → 누적 적용 커밋:
  - `2f0165c62bd116136c5bc06cd38e01b9063bdc2c` → `5febaad6b561cd91afa40dde457295daf83ab540`
  - `7ac480fb14ab8bbc7fa8b80c11f6d20cd7d3574b` → `4c89d2459008a1c4d085376bf90f8073e6799114`

## 변경과 검토 범위

셀 균등화의 50HU 경계를 확인하고 깊이 경로판 API를 제공한다.

## 검증 입력과 결과

fresh WASM에서 merged 및 45/50HU의 네 반례는 changed=false와 HWPX 바이트 동일, 54/56/59HU의 세 건은 changed=true. base는 모두 저장 바이트가 달랐다.

- 회귀 모듈 `issue_9767_equalize_cell_sizes`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [기준 fresh WASM 실제 편집](../assets/integration-9685-open-prs/base-edit-validation.json) · [후보 fresh WASM 실제 편집](../assets/integration-9685-open-prs/candidate-edit-validation.json).

## 추가 메인터너 검토

- 공개 Rust 메서드 `Table::equalize_cell_block`의 기존 튜플 반환형과 내부 변경 여부 판정을 분리했다.
- s13·s14의 표 전체 너비 41,954HU와 HWP/HWPX 반복 저장을 보존하는 기대값을 복원했다. [보정 원인 및 범위](../assets/integration-9685-open-prs/equalize-rust-api-compatibility.md). 집중 10건 및 기존 7건 통과.

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
