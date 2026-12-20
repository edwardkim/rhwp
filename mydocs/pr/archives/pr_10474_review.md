# PR #10474 검토 — iOS 폴백 문자 입력 Undo/Redo

## 최종 판정

**승인**

- [#3415](https://github.com/edwardkim/rhwp/issues/3415)의 한국어 입력 이력 우회를 재현하고 확정한 문자열과 조합 중 문자를 분리해 순차 Undo/Redo를 복원했다.
- 기준 `24b460ac686e2a589c2578eca3c636b857eeba3b`, 검증한 code head `f73abc991c452066567108420e6421a130dd78ff`.
- 실제 iOS 26.4.1 Safari 시뮬레이터 한국어 키보드로 본문·머리말·꼬리말·각주 모두 입력 후 두 번 Undo와 두 번 Redo를 확인했다. 기준판에서는 본문·꼬리말·각주가 이력을 우회했으며 머리말은 Chromium 재생으로 확인했다.
- 실제 Chromium Studio/WASM 집중 검증 72 assertion 통과. HWP와 HWPX 각각 2회 저장·재열기, 네 문맥의 확정 문자열 교정, 이모지 뒤 scalar 위치, 머리말·꼬리말 끝 인라인 표 경계 검증을 완료했다.
- Studio 전체 npm test 2,982 PASS, 0 FAIL, 2 skip. TypeScript 및 production build 통과. 로컬 fresh WASM no-opt 빌드 완료. Rust 조판·렌더링 변경 범위가 없어 보호문서 비교는 해당하지 않는다.
- [실제 실행 증적](../assets/issue3415_ios_fallback/validation.json) · [원인 분석](../../working/task_m100_3415_stage1.md) · [결과 보고](../../report/task_m100_3415_report.md).

## Code head CI

[CI](https://github.com/edwardkim/rhwp/actions/runs/50086114175) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50086114049) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50086114130) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50086113846) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50086113700) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50086114260) · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50092485625) 성공. 초기 CI Impact Policy Controller는 startup_failure였으나 최종 필수 aggregate는 SUCCESS이며, 해당 head는 MERGEABLE / CLEAN으로 확인했다. Frontend package gates와 Canvas visual diff는 실제 실행됐다.

CI 변경이 없어 검토 기록을 같은 PR에 trailing commit으로 반영한다. trailing head 필수 체크와 병합을 확인한 뒤 #3415를 종료한다.
