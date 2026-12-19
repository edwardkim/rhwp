# PR #10531 리뷰 — 오래된 열린 이슈 열 건 검토 및 직접 편집·개체 순서 보정

## 판정

**승인** — 원본에서 재현한 #7625, #7634, #7636을 수정했습니다. 현행 devel에서 기존 해결이 검증된 #7632, #7637을 함께 정리합니다. #7639, #7666, #7683, #7684, #7688은 기존 이슈를 유지합니다. [원인 및 건별 판정](../assets/issues-oldest-batch05-20261219/analysis.md).

## 원본 및 실제 동작

- #7625 — 데스크톱 한컴 2024 Hancom PDF Print 기준 2쪽 Native 96.30%→100.00%, fresh WASM 96.21%→100.00%. 양쪽 전쪽 100.00%. [Native raw](../assets/issues-oldest-batch05-20261219/issue7625/candidate/native/raw-002.png) · [review](../assets/issues-oldest-batch05-20261219/issue7625/candidate/native/review-002.png) · [overlay](../assets/issues-oldest-batch05-20261219/issue7625/candidate/native/overlay-002.png) · [WASM raw](../assets/issues-oldest-batch05-20261219/issue7625/candidate/wasm/raw-002.png) · [review](../assets/issues-oldest-batch05-20261219/issue7625/candidate/wasm/review-002.png) · [overlay](../assets/issues-oldest-batch05-20261219/issue7625/candidate/wasm/overlay-002.png). [실제 Studio 화면/인쇄 6개](../assets/issues-oldest-batch05-20261219/issue7625/studio/capture-summary.json)와 [실제 PDF 출력](../assets/issues-oldest-batch05-20261219/issue7625/actual-export/results.json).
- #7634 — 신고자가 제시한 중복 글자 모양 참조를 [기준 코드에서 재현](../assets/issues-oldest-batch05-20261219/reproduction/7634-base-probe.txt)했으며 새 경계 검사 3건 모두 통과했습니다.
- #7636 — 한컴 2020 재저장 원본에서 실제 쪽 나눔 해제와 [HWP/HWPX 각 두 차례 저장](../assets/issues-oldest-batch05-20261219/issue7636/7636-canonical-save.json)을 확인했습니다. 독립 한컴 2020 Hancom PDF Print 기준 Native/fresh WASM 각 100.00%. [HWP Native review](../assets/issues-oldest-batch05-20261219/issue7636/hwp/native/review-001.png) · [overlay](../assets/issues-oldest-batch05-20261219/issue7636/hwp/native/overlay-001.png) · [HWPX WASM review](../assets/issues-oldest-batch05-20261219/issue7636/hwpx/wasm/review-001.png) · [overlay](../assets/issues-oldest-batch05-20261219/issue7636/hwpx/wasm/overlay-001.png). 기존 합성 입력의 저장 줄 캐시로 인한 81.18%는 이전 경로와 후보의 같은 픽셀로 보존하고 정상 한컴 저장 원본을 별도 검증했습니다.
- #7632 — [기준](../assets/issues-oldest-batch05-20261219/reproduction/7632-base-repeat-save.txt)과 [후보](../assets/issues-oldest-batch05-20261219/reproduction/7632-candidate-repeat-save.txt)의 두 형식 반복 저장에서 48,000 HU 외곽 폭 보존.
- #7637 — [기준](../assets/issues-oldest-batch05-20261219/reproduction/7637-base-nested-api.txt)과 [후보](../assets/issues-oldest-batch05-20261219/reproduction/7637-candidate-nested-api.txt)의 실제 Studio 중첩 표 편집·저장 runner 성공.

## 회귀와 보호

- 최소 글꼴 전체 nextest 15,538건 실행, 15,537 통과/1 실패/43 생략. #1017 검사 도우미만 수정한 최종 집중 2건 통과. [독립 Print 비교](../assets/issues-oldest-batch05-20261219/issue1017/comparison.json)에서 기존과 후보의 워터마크 raw PNG가 동일함을 확인했습니다.
- Native Skia 라이브러리 4,037건, CI 통합 21모듈 220건 통과. Studio 2,988 통과/2 생략, TypeScript와 실제 backend 검증 통과.
- 보호문서 48조건 5,264쪽 모두 기존 TSV와 바이트 단위 일치, 하락 0. 기여자 공통 8조건 통과. [전체 검증](../assets/issues-oldest-batch05-20261219/validation.json) · [보호](../assets/issues-oldest-batch05-20261219/protected/validation.json) · [최소 글꼴](../assets/issues-oldest-batch05-20261219/minimal-font-isolation.json).
- fmt, Native/WASM/workspace Clippy, workspace build, doc test 8건, suite 및 unit-tier base 검사 통과.
- Mac 로컬 대체 WASM no-opt 빌드. 정확한 코드 head의 GitHub CI도 아래와 같이 완료했습니다.

## GitHub CI 및 후속처리

코드 head `a537dfb8fe137806b913d984e26f144ccdb9114d`, 기준 `0846847824ee07b2bf28b709d9ab077ff9a8ae99`. 총 40개 상태 중 34개 성공, 6개 생략, 실패 0개. [CI](https://github.com/edwardkim/rhwp/actions/runs/50449500861) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50449500853) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50449500842) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50449500886) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50449500867) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50449500831) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50451854136). 초기 정책 컨트롤러는 작업 생성 전 startup_failure로 끝났으며 후속 workflow_run에서 정확한 head에 요구 정책 판정 성공을 게시했습니다. [초기 실행](https://github.com/edwardkim/rhwp/actions/runs/50449500767). [정확한 CI 상태](../assets/issues-oldest-batch05-20261219/code-ci-final.json).

이 검토 및 오늘 작업을 문서-only trailing commit으로 반영하고 새 head의 CI와 병합 가능 상태를 확인합니다. 병합 후 #7625·#7632·#7634·#7636·#7637에 검증 증적과 종료 근거를 게시합니다.
