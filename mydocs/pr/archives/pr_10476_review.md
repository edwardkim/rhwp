# PR #10476 리뷰 — fix(table): 새 표에 켠 「항상 같은 쪽에 놓기」가 HWP 저장본에 남게 수정

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10476](https://github.com/edwardkim/rhwp/pull/10476), @turbobit, devel, reviewer jangster77.
- 원 head `fdd172e7aa768084a82610bd48dede012860a523`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 없음.
- 원 커밋 → 누적 적용 커밋:
  - `fdd172e7aa768084a82610bd48dede012860a523` → `3defc2f2bd6c4dedaae1fcce0e55be5ed249805d`

## 변경과 검토 범위

새 표의 짧은 CTRL_HEADER에서 쪽 나눔 방지 필드를 사용할 때 표준 42바이트 구조로 확장한다.

## 검증 입력과 결과

fresh WASM의 createTable·createTableEx·pasteHtml에서 HWP 두 번 재저장 값이 base에서는 false, 후보에서는 true다. HWPX도 두 번 유지된다.

- 회귀 모듈 `new_table_keep_with_anchor_saved`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [기준 fresh WASM 실제 편집](../assets/integration-9685-open-prs/base-edit-validation.json) · [후보 fresh WASM 실제 편집](../assets/integration-9685-open-prs/candidate-edit-validation.json).

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
