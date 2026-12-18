# PR #10477 리뷰 — fix(hwpx): 형광펜이 있는 문단에서 필드 범위가 밀리고 늘어나지 않게 수정 (#9685)

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10477](https://github.com/edwardkim/rhwp/pull/10477), @turbobit, devel, reviewer jangster77.
- 원 head `b2e4b6361e001c5a6491e3292662d66edc3e3b4a`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 Closes #9685.
- 원 커밋 → 누적 적용 커밋:
  - `b2e4b6361e001c5a6491e3292662d66edc3e3b4a` → `91aaad362c099be46836a012b115d27748effaf1`

## 변경과 검토 범위

HWPX 필드 범위를 계산하는 순회에서 형광펜의 시작·종료 표지를 제외한다.

## 검증 입력과 결과

실제 공개 HWPX의 45자 링크를 HWP와 HWPX 각 세 번 재저장했다. 후보는 모두 0–45를 보존했고, base HWPX는 9–54→9–63→9–72→9–78로 늘었다.

- 회귀 모듈 `issue_9685_markpen_field_range`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [기준 fresh WASM 실제 편집](../assets/integration-9685-open-prs/base-edit-validation.json) · [후보 fresh WASM 실제 편집](../assets/integration-9685-open-prs/candidate-edit-validation.json).

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
