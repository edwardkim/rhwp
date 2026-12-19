# PR #10543 리뷰 — 오래된 이슈 10건 및 원 PR 3건 통합 개선

## 검토 대상

- [통합 PR #10543](https://github.com/edwardkim/rhwp/pull/10543), 검토 코드 head `f8d8d0aa2b1d508dedd3fab73ba64424fbf79cba`, devel base `354bd4eb889f46c78d574b4e5dd66f397b1c3a03`.
- #7282, #7535, #7536, #7537, #7793, #7826, #7986, #7989, #7990, #8084의 최신 devel 재현과 보정. #7837·#7945·#8077은 이미 해결된 증상 확인 후 별도 종료했다. #7857·#7858 재현 근거 불확실, #7944 실질적인 의견 차이로 이 배치에서 제외했다.
- 원 PR [#10540](https://github.com/edwardkim/rhwp/pull/10540), [#10541](https://github.com/edwardkim/rhwp/pull/10541), [#10542](https://github.com/edwardkim/rhwp/pull/10542) 모두 검토 승인. 마지막 PR의 #9703 공개 재현 3종을 함께 종료 대상으로 확인했다.

## 개별 검토 및 시각 증적

[검토 전체 색인](../assets/issues-oldest-batch06-20261219/README.md) · [개별 이슈 10건](../assets/issues-oldest-batch06-20261219/issues/) · [#10540](pr_10540_review.md) · [#10541](pr_10541_review.md) · [#10542](pr_10542_review.md).

독립 데스크톱 한컴 2020·2024 Hancom PDF Print와 원본을 96dpi에서 비교했다. Native/fresh WASM 각각 18종 65쪽, 최저 98.16%/98.18%, 공식 표시값 98% 미만 0쪽. 새 편집 원본 2종 11쪽 모두 양쪽 100.00%. #7282 추가 표 문서의 1쪽 93.19→100.00%와 #7826의 실제 원본 9쪽 최저 Native 98.93%, WASM 98.94%를 독립적으로 확인했다.

[Native 원본](../assets/issues-oldest-batch06-20261219/claims-native.json) · [fresh WASM 원본](../assets/issues-oldest-batch06-20261219/claims-wasm.json) · [실제 편집](../assets/issues-oldest-batch06-20261219/edited-claims.json) · [승인된 글꼴 공급 조건](../assets/issues-oldest-batch06-20261219/wasm-font-supply-retry.json).

## 로컬 검증

- 최소 글꼴 release-test 전체 15,605건 통과, 실패 0건, 43 skipped.
- Native Skia 라이브러리·CI 통합 모듈 합계 4,257건, Rust fmt·Native/WASM/전체 workspace Clippy·workspace 빌드·suite manifest·unit tier·diff check 통과.
- 신규 독립 PDF 15건 쪽수 등록 일치, 코퍼스·보안 집중 91건 전부 통과. 신규/변경 sample 15개 실제 검사.
- Studio TypeScript 통과, Node 3,000건 통과(2 skipped). 실제 Chrome에서 F5 선택, Enter 서식 및 빈 누름틀 배치와 반복 재열기 확인. fresh WASM은 Mac 로컬 locked wrapper `--no-opt`로 산출하며 브라우저 제공 SHA-256을 확인했다.
- 보호문서 48조건 5,264쪽 하락 및 상승 0건. 공개 웹폰트 기여자 공통 8조건 통과. 기존 정본 값을 유지한다.

[최종 로컬 검증 기록](../assets/issues-oldest-batch06-20261219/local-validation.json) · [전쪽 보호 증적](../assets/issues-oldest-batch06-20261219/protected-validation.json) · [공통 기여자 검사](../assets/issues-oldest-batch06-20261219/contributor-gate.json).

## CI 및 최종 판정

**승인**. 코드 head의 40개 검사 상태에서 성공 34개, 생략 6개, 실패 0개를 확인했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/50517711188) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50517711050) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50517711066) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50517711187) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50517711115) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/50517711116) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50520470693). 초기 controller startup_failure 뒤 같은 코드 head의 최종 정책 상태가 SUCCESS로 게시됐다. [실행 기록](../assets/issues-oldest-batch06-20261219/code-ci.json).

## 병합 후 처리

원 3개 PR의 실제 검토 요약과 merge SHA 고정 review·overlay 증적을 GitHub에 표시하고 리뷰 요청 정리 후 종료한다. 대상 이슈 10건과 공개 재현이 충족된 #9703의 증거 댓글·close 검증, 최신 devel 동기화, 통합 임시 branch 및 검토 작업 산출물 정리를 수행한다.
