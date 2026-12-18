# PR #10487 검토 — HWPX 바탕쪽 소속 및 Mac 표 삭제 단축키

## 최종 판정

**승인**

기준 `7f3e46a7a559e8cb905b667dbcd7a397cfc713a7`, code head `500f3f3b26ca297f1211f95273453718f6ce3802`.

- [#6907](https://github.com/edwardkim/rhwp/issues/6907). 소속 불명의 HWPX 바탕쪽을 구역에 임의 배정하지 않고 명시 참조의 소속을 보존한다. 두 개의 2쪽 독립 한컴 2024 Hancom PDF Print와 Native/fresh WASM 전 4쪽 raw 100.00%, WASM 두 번 재저장 후에도 양쪽 backend 전쪽 100.00%. 원래 잘못된 31.28~31.57% 경계가 복원됐다. [원인·실제 비교](../assets/issue6907/README.md), [인쇄 영수증](../assets/issue6907/print-receipt.json).
- [#7281](https://github.com/edwardkim/rhwp/issues/7281). Mac 표 줄·칸 삭제 메뉴를 `⌥+fn+Delete`로 표시하고 기존 입력 라우팅 및 다른 OS의 `Alt+Delete` 표시를 보존했다. 실제 Chrome에서 Mac 및 Windows/Linux 모드 메뉴와 forward-delete 대화상자를 확인했다. [실제 Studio 증거](../assets/issue7281-shortcut/README.md).
- [#7349](https://github.com/edwardkim/rhwp/issues/7349). 기존 병합의 미확인 WASM 라벨을 최신 devel에서 재확인했다. 14쪽 100.00%, 관련 7개 Python 검사 통과. [증거](../assets/issue7349-label-recheck/README.md).
- [#7204](https://github.com/edwardkim/rhwp/issues/7204). 원래 25쪽 표 하단 초과가 없다. 독립 한컴 2024 Print의 25쪽 Native 98.08% / WASM 98.11%. 다른 6개 쪽 오른쪽 경계의 기존 관측은 별도로 기재했다. [증거](../assets/issue7204-recheck/README.md).
- [#7205](https://github.com/edwardkim/rhwp/issues/7205). #9552로 이관된 거대 셀 지연 페이지네이션 3개 계약, 실제 HWP/HWPX 공개 WASM 페이지별 표 경계 API와 115쪽 이상 진단을 확인했다. [증거](../assets/issue7205-recheck/README.md).
- [#7208](https://github.com/edwardkim/rhwp/issues/7208). 같은 원본 5쪽 이상 신호 0, 독립 한컴 2020 Print와 Native 최저99.55/WASM99.54, 문제의 3쪽 하단 초과 미재현. [증거](../assets/issue7208-recheck/README.md).

최소 글꼴 전체 nextest 15,452 PASS, 0 FAIL, 46 skip. Native Skia 및 CI 지정 모듈 4,257 PASS, 0 FAIL, 12 ignored. Rust 필수 검사 30단계 및 보안 원본 명시 코퍼스 6 PASS. Studio 2,984 PASS, 0 FAIL, 2 skip, TypeScript와 Chrome 직접 검사 통과. 24종 보호문서 5,264쪽 공식 TSV SHA 전체 동일, 공개 웹폰트 공통 검사 8/8 통과. 편람 HWP/HWPX 양 backend 전쪽 포함. [검증 기록](../assets/issue6907/validation.json) · [보호문서](../assets/issue6907/protected/comparison.json) · [보고서](../../report/task_m100_6907_report.md).

## GitHub CI

Code head `500f3f3b26ca297f1211f95273453718f6ce3802`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/50185460591), [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50185460553), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50185460586), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50185460523), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50185460437), [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/50185460366), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50189448084) 성공. 최종 문서 커밋의 필수 검사와 병합 가능 상태를 확인한 뒤 병합한다.
