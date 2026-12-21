# PR #10536 리뷰 — 기호·각주 표·괘선·메모·표 편집·클립보드 통합

## 최종 판정

**승인 4건, 메인터너 보정 후 수용 가능 2건.** 여섯 원 PR의 주장 범위와 통합 후 검증을 완료했습니다.

| 원 PR | 개선 범위 | 판정 | 개별 검토 |
|---|---|---|---|
| [#10519](https://github.com/edwardkim/rhwp/pull/10519) | 기호 슬롯 분류 및 실제 글꼴 프로그램 전진 | 승인 | [검토](pr_10519_review.md) |
| [#10523](https://github.com/edwardkim/rhwp/pull/10523) | 각주 표 첫 저장 프레임과 분할 | 메인터너 보정 후 수용 가능 | [검토](pr_10523_review.md) |
| [#10527](https://github.com/edwardkim/rhwp/pull/10527) | 구형 HWP 괘선 문자 해석 | 승인 | [검토](pr_10527_review.md) |
| [#10530](https://github.com/edwardkim/rhwp/pull/10530) | 메모 키 원본 주소 검증 | 승인 | [검토](pr_10530_review.md) |
| [#10532](https://github.com/edwardkim/rhwp/pull/10532) | 표 행 편집 후 즉시 재조판 및 저장 | 메인터너 보정 후 수용 가능 | [검토](pr_10532_review.md) |
| [#10533](https://github.com/edwardkim/rhwp/pull/10533) | 표 칸의 한글 클립보드 붙여넣기 | 승인 | [검토](pr_10533_review.md) |

## 실제 검증과 보정

- 기준 devel `c502cd8ed5dcdd1ab245555a6c0521add717dcc5`. [체리픽 원 head와 적용 SHA](../assets/integration_20261219_10519_10532/cherry-pick-map.json) · [통합 검증과 증적](../assets/integration_20261219_10519_10532/README.md).
- #10523의 연구진 명단 3쪽 한양견명조 추가 전진을 보정해 Native 86.12%→100.00%, WASM 99.94%를 확인했습니다. [원인](../assets/integration_20261219_10519_10532/pr10523/gyeonmyeongjo-tracking-cause.md) · [review](../assets/integration_20261219_10519_10532/pr10523/restriction_overseas_study/native/review_003.png) · [overlay](../assets/integration_20261219_10519_10532/pr10523/restriction_overseas_study/native/overlay_003.png). 원 head 동일 Mac WASM 518쪽에서 하락 0쪽·상승 9쪽. 동일 Linux Native 518쪽의 시설오염 12쪽에서 추가 진단 raw 0.01%p 하락을 확인했으며, 독립 Print 문자 원점 오차는 약 1.2px에서 0.3px 이내로 개선됐습니다. 원 PR 게시 Mac 값과 후보는 99.90%로 동일합니다. [직접 근거](../assets/integration_20261219_10519_10532/pr10523/en-dash-p12/README.md). 기존 별도 #10522의 차트·기타 차이와 #10527의 #10506·#10507·#10515는 계속 추적합니다.
- #10532는 Dot 검토에 따라 삽입 직후 2쪽을 명시적으로 단언하고 실제 편집·저장·재열기 1→2→2쪽을 검증했습니다. 실제 편집 사본 5종 두 backend 합계 12쪽은 독립 Print 기준 100.00%.
- #10533은 Studio 붙여넣기 경로 4개 파일만 변경했습니다. 기존 Rust/WASM·보호 렌더를 재사용하고 동일 WASM에서 실제 Chrome 수정 전 실패, 수정 후 성공 및 실행 취소를 확인했습니다. Studio 2,988 성공/2 생략, 타입·build·bindings 통과. [검증](../assets/integration_20261219_10519_10532/pr10533/validation.json).
- 최소 글꼴 전체 nextest 15,562건 성공, 43 생략. Native Skia lib 4,037건 및 21개 모듈 220건, fmt, native/WASM/workspace Clippy, workspace build, doc test 8건, Visual Sweep Python 계약 292건 통과. [로컬 검사](../assets/integration_20261219_10519_10532/local-validation.json).
- 보호문서 24종 Native/fresh WASM 5,264쪽 하락 0쪽, 상승 4건. 농업직업교육 보고서 239쪽 99.34→99.95%, 379쪽 99.70→100.00%의 보호값을 두 backend 모두 갱신했습니다. 기여자 공통 8조건 통과. [보호 검증](../assets/integration_20261219_10519_10532/protected-validation.json).
- 시각 기준은 데스크톱 한컴 2020/2024 Hancom PDF Print, 96 DPI, raw 실루엣(2px 이웃)입니다. Mac 로컬 WASM은 no-opt 대체 빌드로 검증했습니다. 일부 원본에서 기존과 동일한 CanvasKit 준비 실패/Canvas2D 전환이 있음을 실제 backend 기록에 남겼습니다. [실제 backend 대조](../assets/integration_20261219_10519_10532/studio/actual-backend-comparison.json).

## 정확한 코드 head CI와 후속 처리

코드 head `35968462c0b1d47c25d48a794bc49f7208e93f70`의 총 40개 상태 중 34개 성공, 6개 생략, 실패 0개입니다. [CI](https://github.com/edwardkim/rhwp/actions/runs/50471770244) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50471770182) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50471770210) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50471770218) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50471770234) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50471770190) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50474016583). [정확한 CI 상태](../assets/integration_20261219_10519_10532/code-ci-final.json). 최초 [정책 컨트롤러](https://github.com/edwardkim/rhwp/actions/runs/50471770082)는 Job이나 Check 생성 전 startup_failure로 종료되어 상세 로그가 없었습니다. 후속 workflow_run이 동일 head의 full 정책 판정 성공을 게시했습니다.

이 검토와 오늘할일을 문서-only trailing commit으로 추가하고 해당 head의 required check 및 fast-pass를 확인한 뒤 병합합니다. 원 PR 여섯 건에 실제 병합 SHA·개별 검토·주장 페이지 증적을 게시하고 종료합니다. #10520·#10524·#10479·#8853·#7943을 해결 범위에 따라 종료합니다. Refs 이슈는 기존 추적을 유지합니다.
