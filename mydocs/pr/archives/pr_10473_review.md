# PR #10473 검토 — 그림 자르기 창과 한컴 2024 혼용 글줄

## 최종 판정

**승인**

- [#10470](pr_10470_review.md)·[#10472](pr_10472_review.md) 두 원 PR 모두 승인했습니다. 원 기여 커밋 5개의 번호순 체리픽을 확인했습니다. 충돌이나 추가 제품 코드 보정은 없습니다.
- 기준 `f06c703b0a8085b3ed5cd7ebf84b884f74160a7f`, 검증 제품 코드 `7e4e5514cfa2d55f781b5d593f5096e9b5ceb552`, 검토 문서 포함 정확한 제출 head `557d1c8d81a87934ce9da6e320fc67b3b5015160`.
- 최소 글꼴 전체 nextest 15,444건 성공, 0건 실패, 46건 skipped. Native Skia 라이브러리 등 4,037건과 지정 통합 모듈 220건 성공. Rust fmt, Native/wasm Clippy, workspace build/Clippy 성공.
- 직접 재현 Native/fresh WASM 168쪽 모두 98% 이상, 동일 조건 devel 대비 하락 0쪽. #10472 원 head와 통합판의 동일 조건 Native·WASM 각 80쪽 픽셀 모두 일치. 보호 48 데이터셋 5,264쪽 하락·누락·상승 0쪽. 기여자 공통 8개 실행 공식 표시값 모두 100.00%.
- [개별 검토와 전쪽 증적](../assets/integration_20261217_10470_10472/README.md) · [공통 검사 상세](../assets/integration_20261217_10470_10472/validation.json) · [보호문서](../assets/integration_20261217_10470_10472/protected-validation.json).

## 제출 head CI

[Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50068147173) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50068147254) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50068147066) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50068147123) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50068147098) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50068146968) 모두 성공. 초기 advisory Controller는 [startup_failure](https://github.com/edwardkim/rhwp/actions/runs/50068146447)였고, 최종 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50074672719)는 SUCCESS입니다. 제출 head의 필수 검사 및 mergeability(`MERGEABLE / CLEAN`)를 확인했습니다.

[실행 기록](../assets/integration_20261217_10470_10472/code-ci-runs.json) · [체크 기록](../assets/integration_20261217_10470_10472/code-ci-checks.json).

CI 실행·재사용 정책 변경이 없어 동일 PR에 검토 문서와 오늘할일을 trailing commit으로 반영합니다. trailing head CI와 병합을 확인한 뒤 개별 검토의 게시 계획에 따라 #10287 및 원 PR 두 건의 증적 게시·종료를 수행합니다.
