# PR #10483 검토 — 그림 변환 Undo/Redo의 저장 본문 줄 복원

## 최종 판정

**승인**

- [#6806](https://github.com/edwardkim/rhwp/issues/6806)의 그림 크기 변경 Undo 경로가 개체 속성만 복원하고 그 그림이 배제하던 본문 저장 줄과 출처를 복원하지 않는 결함을 수정했다. 기준 `dfeeabd7293d58cc6b7c875d07f491460cd6b177`, code head `1beafb99382411bc9704e27e341b10e7e748024c`.
- 실제 교육 통합 HWP 4쪽의 한컴 2024 Hancom PDF Print 대비 후보 원본과 Undo 후 HWP/HWPX 재저장 Native 99.47%, fresh WASM 99.48%. 기준 원본 수치와 동일하다. 직접 브라우저 Undo 후 HWPX 대조 픽셀 차이 156개 → 0개. Studio의 7개 원본 및 재저장 대조 모두 픽셀 차이 0개. 그림 다섯 개 동시 변환은 HWP/HWPX 양쪽 Undo/Redo의 저장 SHA-256이 같다.
- 그림 변환 이후 별도 본문 편집이 남은 저널 확정·교환의 반례도 포함했다. 기존 코드가 212자 문단에 이전 한 줄을 덮던 경계를 교환 전 거절하며 출력 SHA-256을 그대로 보존한다. 뒤 편집을 먼저 취소하면 그림 Undo가 정상 작동한다.
- 최소 글꼴 환경 전체 nextest 15,448 PASS, 0 FAIL, 46 skip. Native Skia 라이브러리 및 21개 CI 모듈 4,257 PASS, 0 FAIL, 12 ignored. Studio 전체 2,984 PASS, 0 FAIL, 2 skip 및 실제 무효 형상 E2E 통과. Native/WASM Clippy, fmt, workspace, suite manifest, 문서 링크 등 최종 검증 통과.
- 이번 변경은 편집 중 저널의 캡처/교환 및 저장 줄 복원 경로다. 정상 원본 출력의 Native 및 WASM PNG 모두 기준과 바이트가 동일하다. 이전 전체 보호 5,264쪽 결과 및 편람은 정상 원본 조판 경로의 변경이 없어 재실행 대상에서 제외했다. 실제 입력의 저장 후 재열기와 직접 backend 검증을 수행했다.
- [측정 기록, raw/review/overlay](../assets/issue6806_body_row_undo/README.md) · [최종 검증](../assets/issue6806_body_row_undo/validation.json) · [본문 소유 반례](../assets/issue6806_body_row_undo/stale-owner-validation.json) · [보고서](../../report/task_m100_6806_report.md).

## GitHub CI

[CI](https://github.com/edwardkim/rhwp/actions/runs/50147543453), [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50147543256), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50147542952), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50147542841), [adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50147543826), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50153079011) 모두 성공. 최종 code head가 MERGEABLE / CLEAN 상태임을 확인했다.

CI 실행 정의와 판정 정책 변경이 없어 검토 문서와 오늘할일을 원 PR의 문서 trailing commit으로 반영한다. 최종 head의 검사 완료 후 병합하고 #6806을 종료한다.
