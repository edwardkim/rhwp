# PR #10464 검토 — 기여 PR 10건 통합

## 최종 판정

**메인터너 보정 후 승인**

- 원 기여 10건 중 승인 8건, 메인터너 보정 후 수용 가능 2건. [개별 검토 및 증적](../assets/integration_20261217_10442_10453/README.md).
- 검증한 코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`. 검증 증적을 반영한 Full CI 정확한 head `2fb294ff823651f9c861a93b35964e8f095bb22e`.
- [전체 회귀 및 Native Skia](../assets/integration_20261217_10442_10453/validation.json), [fresh WASM·Native 빌드](../assets/integration_20261217_10442_10453/final-tools-receipt.json), [원 head 동일성](../assets/integration_20261217_10442_10453/source-identity.json), [보호문서 전쪽 비교](../assets/integration_20261217_10442_10453/protected-validation.json).
- 최소 글꼴 환경 15,437건 통과, 실패 0건, 조건부 제외 46건. Native Skia 4,257건 통과, 실패 0건, 조건부 제외 12건. 638개의 주장 문서 시각 행에서 같은 조건 기준판 대비 하락 0행. 보호문서 5,264행에서 하락·누락 0행, 상승 12행을 정본에 반영했다.

## 코드 head CI

[Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50014776781) · [CI](https://github.com/edwardkim/rhwp/actions/runs/50014776744) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50014776570) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50014776571) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50014776590) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50014776472) 성공. GitHub의 해당 head 필수 검사 및 실행된 체크는 모두 성공 또는 정책상 skip이다.

- Advisory [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/50014772752) `startup_failure` 상태도 확인했다. Required check 및 실제 Full CI와 구분했다. 최신 head의 [CI Impact Policy 최종 상태](https://github.com/edwardkim/rhwp/actions/runs/50020078397)는 SUCCESS다.


CI를 변경하지 않은 통합으로, 최초 CI의 보호 정본 해시 참조 누락을 보정한 뒤 Visual Sweep Python 288개를 검증하고 최신 Full CI를 확인했다. CI 실행·재사용 정책 변경이 없어 이 문서와 오늘할일을 같은 branch의 trailing commit으로 반영한다. trailing head required checks와 병합 상태를 확인한 뒤 병합 및 원 PR·관련 이슈 후속 처리를 진행한다.
