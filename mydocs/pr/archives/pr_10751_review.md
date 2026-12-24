# PR #10751 통합 리뷰 — HWP5 출처 HWPX 좁은 셀의 저장 줄 상자 보존

## 최종 판정

**승인.** 원 PR [#10746](https://github.com/edwardkim/rhwp/pull/10746)의 최종 head `c57f9e42ec2b188f828ac5cdc2f27c191d243711`를 최신 devel `adede3b2e72041c49a80a5094a4b6f90fd89b4f8` 위에 6개 원 커밋으로 적용했다. 제품 코드 메인터너 보정이 필요하지 않았다. [개별 리뷰](pr_10746_review.md).

실측 코드 `a53627cd4df6f5032aef6902eb339f7225908a0b`. 제출 code head `d59c9a94e9ec7bd85932c76be7c427cd12a607b8`의 CI 성공 34개, skip 7개, 실패 0개, merge 상태 CLEAN. [CI](https://github.com/edwardkim/rhwp/actions/runs/51484619116) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51484618787) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51484618828) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51484618869) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51484618805) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/51484618719) · [최종 정책](https://github.com/edwardkim/rhwp/actions/runs/51490597379). [검사 영수증](../assets/issues-oldest-batch30-20261224/code-ci.json).

## 검증

- 한컴 2020 Print와 두 형식의 입력 4종을 직접 대조했다. Native Skia·fresh WASM Canvas2D 각각 8쪽 전부 100.00%. 원 PR보다 하락한 쪽 0개. 기록일지 HWPX Native 98.48 → 100.00%, WASM 98.51 → 100.00%; 보험 HWPX 양쪽 99.88 → 100.00%. [전쪽 비교](../assets/issues-oldest-batch30-20261224/claim-page-comparison.json).
- 실제 Native/WASM의 U+FF5E 글꼴 선택을 점검했다. 원 PR의 TrueType 프로그램 `H2MJSM.TTF`로 공급 조건을 맞추고 새 출력이 100.00%인 것을 확인했다. [글리프·메트릭 분석](../assets/issues-oldest-batch30-20261224/hour-tilde-font-analysis.json).
- Native 및 fresh WASM 보호문서 48개 실행(5,264쪽) 정본 유지, 하락·상승·누락 0쪽. [전체 TSV와 검증](../assets/issues-oldest-batch30-20261224/protected-validation.json).
- 최소 글꼴 Mac 전체 nextest 15,958건 통과, 43 skip. Ubuntu Native Skia 279건, Visual Sweep 도구 292건, focused 2건, fmt·Native/WASM Clippy·workspace build/all-targets Clippy·suite/tier 검사를 모두 통과했다. [로컬 검증](../assets/issues-oldest-batch30-20261224/local-validation.json).
- 원본의 기존 보험 3쪽 본문 하단 초과 baseline을 같은 devel과 후보에서 확인했다. 새 표본만 등록했으며 기존 허용치와 보호 정본은 그대로 유지했다. [기존 초과 진단](../assets/issues-oldest-batch30-20261224/insurance-existing-overflow.json).
- 열린 이슈 75건 재검토. 정확한 원본·남은 결함 검증과 기여자 작업 경계가 있는 사례의 목록은 [접수 기록](../assets/issues-oldest-batch30-20261224/old-issues-review.md)에 정리했다.

## 후속 처리

문서-only trailing head의 CI와 실제 fast pass를 확인하고 병합한다. 원 PR에 최종 판정·전쪽 증적을 담아 Comment 리뷰를 제출하고 reviewer 요청을 정리한 후 종료한다. 기여자의 외부 문서 이슈는 edwardkim/rhwp의 동일 번호 이슈 종료 대상으로 지정하지 않는다. 이후 upstream/devel 동기화와 해당 PR 전용 branch 및 검증 산출물을 정리한다.
