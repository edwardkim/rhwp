# PR #9890 통합 검토 — 문서 자원 저장과 중첩 표 편집

## 최종 판정

메인터너 보정 후 수용 가능 — 통합 범위의 로컬 검증과 코드 head CI 완료.

| 원 PR | 검토 판정 |
| --- | --- |
| [#9880](pr_9880_review.md) | 메인터너 보정 후 수용 가능 |
| [#9881](pr_9881_review.md) | 메인터너 보정 후 수용 가능 |
| [#9883](pr_9883_review.md) | 승인 |
| [#9885](pr_9885_review.md) | 승인 |
| [#9886](pr_9886_review.md) | 메인터너 보정 후 수용 가능 |

## 적용 순서와 기능 보존

- 기준 devel `66fe7df61fe5d8a78235577ca5cc6102c2281787`, 검증한 코드 `b454cc204a2313ddbf70f38b4df6a2c14e763137`. 먼저 원 PR을 적용하고 마지막에 XML 속성 검증과 바탕쪽 보정을 배치했습니다. [리베이스 충돌 해결](../assets/issue9878_storage_integration/integration-order.md)
- #9882는 기준 devel에 이미 병합돼 있습니다. 새 통합 후보에서 #9882가 추가한 회귀 10건이 모두 통과했습니다.
- 최소 글꼴 환경 전체 Rust 회귀 14,591건 통과, 45건 skip. Native Skia 및 fresh WASM·Studio 빌드, 실제 문서의 두 번 재저장, 실제 Chromium 키 입력도 확인했습니다. [검증 영수증](../assets/issue9878_storage_integration/validation.json)
- HWP 바탕쪽과 이전 릴리스 저장본, HWPX 차트 자원, 중첩 표 편집은 각각 [Native](../assets/issue9878_storage_integration/native-contracts.json), [HWPX 차트](../assets/issue9878_storage_integration/chart-storage.json), [Studio 증적](../assets/issue9878_storage_integration/studio-nested.png)에 기록했습니다.

## 원격 CI

- 코드 제출 head `cffc281d28079e3d85545ec5c23f669f2f2bb493`의 필수 CI가 통과했습니다. [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/47493028128)
- 성공 34건, 건너뜀 5건. 기록 커밋의 필수 CI를 별도로 확인한 뒤 병합합니다.
- #9884와 #9146·#8138을 해결했습니다. #9878의 원본 바탕쪽 순번 경계와 #8561의 배포용 HWPX 열기는 계속 추적합니다.
