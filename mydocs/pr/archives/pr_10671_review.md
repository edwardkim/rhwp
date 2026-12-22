# PR #10671 리뷰 — 오래된 이슈 20차 개선 및 기여 PR 6건 통합 검토

## 최종 판정

**승인.** 개별 검토와 필요한 메인터너 보정, 실제 로컬 검증 및 코드 CI를 완료했다.

[PR #10671](https://github.com/edwardkim/rhwp/pull/10671), 통합 담당 jangster77, 검증 코드 head `e0ad4479da903dc4b66919b4acf0361c80f8230a`, 제출 head `2086d3572b54a6ded90f380335067a8723a92a9c`, base `975ee0837990ee5b2190595cb6d03f0f10ac6e51`. 원 커밋 30개를 PR 번호 순서로 적용한 뒤 메인터너 보정과 기록 커밋을 재배치했다. 추가 원 PR 두 건과 기존 후보의 충돌 시뮬레이션 및 실제 체리픽·리베이스 성공.

| 원 PR | 판정 | 개별 기록 |
|---|---|---|
| #10656 | 메인터너 보정 후 승인 | [리뷰](pr_10656_review.md) |
| #10659 | 메인터너 보정 후 승인 | [리뷰](pr_10659_review.md) |
| #10660 | 승인 | [리뷰](pr_10660_review.md) |
| #10662 | 승인 | [리뷰](pr_10662_review.md) |
| #10664 | 승인 | [리뷰](pr_10664_review.md) |
| #10665 | 승인 | [리뷰](pr_10665_review.md) |

## 오래된 이슈와 검증

- #7441 직접 제보 및 Page 중간 행 이월 세 입력 7쪽 Native/fresh WASM 100.00%. [분석](../assets/issues-oldest-batch20-20261222/7441/analysis.md). 원 제보 범위 완료, 첫 행의 별도 빈 띠 이월 경계는 추가 확인 필요.
- #7683 두 합성 입력 4쪽 양 backend 100.00%. [분석](../assets/issues-oldest-batch20-20261222/7683/analysis.md). 비공개 원본의 134px 잘림 직접 확인이 남아 있어 이슈 유지.
- #7639 162쪽 전부 양 backend 기존 픽셀 동일, 최저99.59%. Native 단독 초기 열기 4.37→2.23초, 다른 검사 병행 WASM 교대 계측 셀 편집 6.92→3.08초. [분석](../assets/issues-oldest-batch20-20261222/7639/analysis.md).
- #10639 완료 대상으로 명시, #8153은 일부 진단 도구 제공으로 전체 추적 이슈 유지.

[전체 로컬 검증 기록](../assets/issues-oldest-batch20-20261222/local-validation.json): full nextest 15,895건 통과, 집중 24건, Native Skia lib 4,037건·CI 동일 21개 모듈, Native/WASM Clippy, workspace build/all-targets Clippy, fmt, 정책 검사 모두 성공. 신규 PR #10664와 #10665 원본 19개 129쪽 Native 픽셀 차이 0 및 실제 편집·저장·재열기 Native/fresh WASM 각각 70단계 차이 0개. #10662 Native와 WASM 각각 20회 실제 왕복 및 원본 9쪽 유지. #10660 정상/진단 출력 다섯 파일 바이트 일치.

[보호문서 24종×2 backend 5,264쪽](../assets/issues-oldest-batch20-20261222/protected-validation.json): Native 공식 하락 0, WASM 공식 0.01%p 차이 1쪽은 최신 devel과 후보 PNG 동일하므로 환경별 리뷰 하한 하락 0. 공식 정본 유지. [sample10 그림 공급과 재사용](../assets/issues-oldest-batch20-20261222/sample10-supply/reuse-proof.json): 보완 후 1쪽99.96%, 비영향 762쪽 재사용, 전체 최저99.57%. 기존 `HappinessSansVF.ttf` 읽기를 막은 최소 글꼴 sandbox 오류와 `sample10` 연결 그림 공급 누락을 재발 방지 지침에 반영했다.

코드 head `2086d3572b54a6ded90f380335067a8723a92a9c`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51104701788) · [Canvas](https://github.com/edwardkim/rhwp/actions/runs/51104701732) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51104701629) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51104702239) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51104701653) · [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51104701571) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51111671504) 성공. 성공 34개·생략 7개·실패 0개. [CI 전체 목록](../assets/issues-oldest-batch20-20261222/source-ci.json). 기록 trailing head의 필수 검사와 병합 가능 상태를 확인 후 병합한다.
