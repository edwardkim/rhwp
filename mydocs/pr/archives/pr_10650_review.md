# PR #10650 리뷰 — 오래된 이슈 17차 및 원 PR 4건 통합

## 최종 판정

**메인터너 보정 후 승인.** 공통 로컬 검증 및 동일 code head의 전체 CI를 완료했다. 문서 trailing 검사 뒤 병합한다.

## 검토 범위

- 통합 [#10650](https://github.com/edwardkim/rhwp/pull/10650), 최종 검증 기준 `02f7c52404c486d5f1e96bf14dac6257ca424ff4`, code head `a9fb3965bf5370032d2f4f4f4d0c15efe452e31f`. [개별 분석 및 증적](../assets/issues-oldest-batch17-20261222/README.md).
- 원 PR [#10637](pr_10637_review.md)·[#10638](pr_10638_review.md)은 메인터너 보정 후 승인, [#10640](pr_10640_review.md)·[#10641](pr_10641_review.md)은 승인이다. 원 head와 체리픽 SHA 및 [최종 리베이스 매핑](../assets/issues-oldest-batch17-20261222/final-rebase-validation.json)을 입증했다.
- 신규 개선 완료 #8123·#8678·#9662·#10180·#10191·#10432·#10515, 원 PR로 해결한 #10623. #9172는 메모만 수정하고 실제 한컴 꼬리말 대조 검증을 남겼다. #10179는 98% 미달 9쪽이 남아 분석만 포함한다. 신규 개선 10건을 채우지 못한 범위는 계속 검토한다. 기존 해결을 확인한 #7858·#8582·#9145는 별도 증거 댓글과 종료를 완료했다.

## 로컬 검증

- 최종 Native·fresh WASM 직접 비교 각각 134쪽 전부 98% 이상. #10641 신규 원본 26개 135쪽은 저장·재열기와 구조 보존 검증을 완료했으며 별도 바닥글 2쪽 Native 최저 99.65%, WASM 최저 99.66%, Native 기준·후보 PNG 동일.
- 보호문서 24종 5,264쪽. Native 공식값 하락 0쪽. WASM 농업직업교육 보고서 211쪽 99.85% 대비 99.84%는 동일 Mac 기준과 후보 64쪽 PNG·PDF raster·render tree 모두 동일한 기존 환경 차이로 확인했다. 공식값은 유지한다.
- 최소 글꼴 Mac 전체 nextest 15,829건 중 15,826건 성공, 세 실패의 원인은 테스트의 위임 분류와 신규 샘플의 기존 흰 글자 탐지·본문 넘침이었다. 제품 코드 변경 없이 정정하고 관련 35건을 재실행하여 전부 통과했다. 최종 head 전체 CI에서 확인했다.
- fmt·Native/WASM Clippy·workspace 빌드 및 Clippy, Native Skia 라이브러리 4,037건·21개 통합 모듈 220건, fresh WASM과 Studio 실제 브라우저, Ubuntu Qt 4환경 312건 및 Rust suite·unit tier 검사 통과.
- 리베이스 29개 patch가 동일하고 병합 시뮬레이션 tree가 일치한다. 최신 devel에 추가된 [#10648](https://github.com/edwardkim/rhwp/pull/10648)은 `.find-dialog-input` 전용 옛한글 웹폰트·고지·관련 테스트·기록 변경이며 통합 코드의 문서 조판·수식·편집 엔진/캐럿 변경과 직접 중첩하지 않는다. 코드 CI가 녹색인 head를 유지하고 문서 trailing만 반영한다.

## 코드 head GitHub Actions

`a9fb3965bf5370032d2f4f4f4d0c15efe452e31f`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/50974471569), [Canvas Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50974471330), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50974471467), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50974471415), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50974471289), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50974471326)가 성공했다. 초기 controller `pull_request_target`의 job 없는 startup_failure 뒤 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/50978945446)가 정확한 code head에 SUCCESS를 발행했다. 성공 34개·생략 7개·실패 및 대기 0개, CLEAN. [CI 전체 기록](../assets/issues-oldest-batch17-20261222/code-ci.json).

## 후속처리

`post_merge.md`를 따라 병합 SHA를 확인한 뒤 완료 이슈 8건 및 원 PR 4건에 개별 결과와 증적을 게시하고 종료한다. #9172·#10179는 개선·분석 범위를 댓글로 기록하고 열린 상태로 유지한다. 최종 devel, 리뷰 요청, 원격·로컬 검토 브랜치 및 산출물을 확인한다.
