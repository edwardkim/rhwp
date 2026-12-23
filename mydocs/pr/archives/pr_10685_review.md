# PR #10685 통합 검토

- **승인**. 이번 25차의 접수 시점 리뷰어 미지정 원 PR 1건(#10683)을 최신 devel에 체리픽하고, 기존 열린 이슈의 재현 가능 여부를 검토해 #10678을 보정했다. #10680·#10681·#10663은 기여자가 착수한 상태로 제외했다.
- 원 PR #10683(holelung) **승인**, 제품 메인터너 보정 없음. [개별 검토](pr_10683_review.md). 원 head `44544c133a8550916639688691edb52fec992d90`, 체리픽 `7f025f164b`. 4종 실물 문서 선택 음영 갱신 4.6~8.7ms, npm 3,047 PASS/2 SKIP, 최종 fresh WASM Chrome E2E 355 assertion, 브라우저 수신 SHA 확인 6/6. 동일 base에서 재현된 기존 E2E 실패 2건은 개별 문서에 기록했다.
- #10678의 HWPX 글상자 최소 본문 폭 1,440 HU 적용 및 묶음 내부·클리핑 보정. 3개 독립 한컴 2020 Print 기준 문서의 Native·fresh WASM 전쪽 100.00%, 확대 판독 완료. [개별 이슈 분석 및 증적](../../tech/investigations/issue10678/issue10678.md). 여러 줄 글상자 높이 결함은 #10684로 등록했다.
- 보호문서 24종, 5,264쪽 직전 #10679 증거 재사용. 실제 로드 모델의 HWPX 글상자 189개 중 새 분기 대상 0개. [조사](../../tech/investigations/issue10678/protected-model-loaded-scan.json).
- 기준 `8bdfc50544ec5075b29e0affcd67a0e0a1e5e755`, 제품 코드 `9db4c74005d24fede29b315097a22b8e37b6d9d3`, 제출 코드 CI head `0813f0567a34df614237412908f303de0124112b`.
- 최소 글꼴 preflight 성공, 전체 nextest 15,911 PASS/43 SKIP, Native Skia 라이브러리 4,037 PASS/11 ignored 및 동일 CI 21개 모듈 220 PASS, fmt·Native/WASM32·workspace Clippy·workspace build·doc tests·suite 정책 성공. [최종 로컬 검증](../assets/issues-oldest-batch25-20261223/final-local-validation.json).
- AGENTS.md·CLAUDE.md의 Studio WASM 동기화 설명을 실제 Vite 및 wrapper 동작에 맞춰 수정했다.

코드 head `0813f0567a34df614237412908f303de0124112b`에서 [Check registered Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51236705887/job/158262950882) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/51236705779/job/158263119713) · [adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51236705806/job/158263363742) · [Analyze (javascript-typescript)](https://github.com/edwardkim/rhwp/actions/runs/51236706108/job/158263970866) · [prop roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51236706194/job/158263360910) · [Analyze (rust)](https://github.com/edwardkim/rhwp/actions/runs/51236706108/job/158263970786) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51236705886/job/158276460483) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51240870737) 성공. 성공 33개·생략 7개·neutral 1개·실패 0개. [코드 CI 기록](../assets/issues-oldest-batch25-20261223/code-ci.json).

## Merge 후 처리

#10683에 승인 사유와 최종 CI, 실제 성능·E2E 증거를 게시하고 원 PR을 종료한다. #10682의 선택 성능과 #10678의 HWPX 줄바꿈 해결을 관련 이슈에 근거와 함께 게시하고 종료한다. #10684를 열린 상태로 다음 배치에서 처리한다. 오늘할일 및 검토 기록 반영 뒤 devel 동기화, 전용 브랜치와 승인된 산출물 정리를 진행한다.
