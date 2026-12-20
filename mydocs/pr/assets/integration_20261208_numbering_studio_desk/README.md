# 번호 정의·HWPX 재저장·Studio 및 Desk 통합 검증

- 제품 검증 머리 `1a2e633f4ce4b53568c6d742359a492894d451a8`
- 비교 기준 `f84501f32706473f7cdf9535fe9783792d3d1039`
- 원 PR #10063 · #10068 · #10070 · #10080 · #10083 · #10088

[원 PR별 체리픽 이력](cherry-picks.json) · [리베이스 뒤 검증](rebase-validation.json)

| 검증 | 결과 |
| --- | --- |
| 최소 글꼴 macOS 전체 nextest | 14,814건 통과 · 45건 건너뜀 |
| 최소 글꼴 macOS Native Skia | 라이브러리와 CI 통합 모듈 21개 합계 4,251건 통과 |
| Rust 서식·suite 정책·Clippy | Native·WASM32·workspace 검사 통과 |
| Studio·Desk | Studio 단위 2,865건과 Chromium AI 3종, Desk 단위 2건과 Chromium 문서 전환 통과 |
| 최신 devel 리베이스 뒤 집중 검사 | Rust 24건과 frontend 9건 통과 |
| 보호문서 | 24종 48조건·5,264쪽 중 일치 5,263쪽, 높은 값 1쪽, 하락 0쪽 |

[전체 회귀](full-nextest.json) · [Native Skia](native-skia.json) · [보호문서 비교표](protected-pages.tsv) · [보호문서 실행 영수증](protection.json)

농업직업교육 보고서 WASM 211쪽은 전쪽 실행에서 99.85%였다. 같은 WASM과 공급 글꼴로 211쪽을 단독 출력한 결과는 99.84%였으며 기존 수용 PNG와 바이트 단위로 일치했다. 공식 하한 99.84%를 유지한다.
[211쪽 재검증](protected-agri-211-observation.json)

## 원 PR별 기록

- [PR #10063](../../archives/pr_10063_review.md)
- [PR #10068](../../archives/pr_10068_review.md)
- [PR #10070](../../archives/pr_10070_review.md)
- [PR #10080](../../archives/pr_10080_review.md)
- [PR #10083](../../archives/pr_10083_review.md)
- [PR #10088](../../archives/pr_10088_review.md)
