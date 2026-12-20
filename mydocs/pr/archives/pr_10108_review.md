# PR #10108 검토 — 편집·Skia 검증과 sample10 인쇄 전진 보정 통합

## 최종 판정

**메인터너 보정 후 승인 및 병합 완료.**

[통합 PR #10108](https://github.com/edwardkim/rhwp/pull/10108)의 검토 기준은
`f9949ee9e0ca709ff0865fe134bbd28f0485552c`, 최종 CI head는
`f323bcd140eca37b616842c04b28352559271c13`, 병합 SHA는 `8d07c1283554280948fbc1a251ae6823e9f96159`다.

| 순서 | 원 PR | 검토 |
| --- | --- | --- |
| 1 | [#10094](https://github.com/edwardkim/rhwp/pull/10094) | [본문 중간 입력 — 메인터너 보정 후 승인](pr_10094_review.md) |
| 2 | [#10099](https://github.com/edwardkim/rhwp/pull/10099) | nextest 설치 액션 v2.90.14. 통합 후보에서 검증했고, devel에는 [원 PR의 선행 병합](pr_10099_review.md)으로 반영됐다. |
| 3 | [#10101](https://github.com/edwardkim/rhwp/pull/10101) | [Skia 텍스트 출처 검사 — 메인터너 보정 후 승인](pr_10101_review.md) |
| 4 | [#10103](https://github.com/edwardkim/rhwp/pull/10103) | [OCX 커서와 공개 필드 위치 — 승인](pr_10103_review.md) |

## 검증 결과

- 최소 글꼴 전체 Nextest 14,839개 통과, 실패 0개, 건너뜀 45개. Native Skia 라이브러리 4,035개 통과. [로컬 검증 영수증](../assets/integration_20261209_edit_sample10/local-validation.json)
- #10094의 편집본 26쪽에서 제출값보다 하락한 쪽은 0개다. 최저 점수는 Native 99.09%, fresh WASM 99.11%다. 8쪽의 JPEG 계조와 10쪽의 HCI Poppy 전진폭을 보정했다. #10101의 표지 ‘수행업체’ 원점을 보정한 뒤 Native 3쪽은 모두 100.00%, fresh WASM은 99.99%, 100.00%, 100.00%다. [쪽별 비교](../assets/integration_20261209_edit_sample10/claim-comparison.json)
- sample10 729쪽은 Native 97.56%에서 100.00%로 개선됐다. Native와 fresh WASM 각각 763쪽을 검사했고 두 경로의 최저값은 99.57%다. [보정 원인과 출력](../assets/integration_20261209_edit_sample10/sample10/cause.md)
- 보호문서 24종의 Native와 fresh WASM 5,264행에 기존 보호값 대비 하락이나 누락이 없었다. sample10 46행과 농업직업교육 보고서 WASM 211쪽의 상승값을 보호 기준에 반영했다. [보호 검증](../assets/integration_20261209_edit_sample10/protected/validation.json)
- Render Diff 사전 검사에서 CanvasKit 용량 오류 전파 조건을 반영하도록 계약 검사를 보정했다. `0e3c8b79bf`에서 Render Diff가 통과했다. 이후 Frontend package gates에서 회귀 테스트용 `RHWPHftOutlineAscii.otf`의 고지 누락을 확인했다. `f323bcd140`에서 저장소용 MIT 고지와 SHA-256을 등록했고, 패키지 재생성 후 글꼴 계약 8개가 모두 통과했다. [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48170920020) · [최종 CI](https://github.com/edwardkim/rhwp/actions/runs/48184331831)

## 후속 처리

CI 실행 정의가 통합 후보에 포함되어 옵션 2를 적용했다. 개별 검토 결론과 증적은 위 문서에 보존하고, 원 PR에는 이 병합 SHA에 고정한 증적을 게시한다.
