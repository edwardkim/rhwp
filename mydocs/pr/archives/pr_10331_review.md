# PR #10331 리뷰 — 조판·편집·CI 개선 원 PR 16건 통합

## 최종 판정

**승인 — 로컬 검증과 정확한 code head의 CI를 확인하고 병합했습니다.**

[통합 PR #10331](https://github.com/edwardkim/rhwp/pull/10331)의 code head는 `d4ce36aea05b2f6290e3e381dc1c254abf5ce983`, devel 병합 커밋은 `edd4b3a3fa313b072bc893a4bf6c58dd09747cef`입니다.
CI 실행 정의 변경이 있어 검토와 오늘할일의 확정 기록은 옵션 2로 반영합니다.

## 원 PR과 메인터너 보정

[#10273](https://github.com/edwardkim/rhwp/pull/10273) · [#10274](https://github.com/edwardkim/rhwp/pull/10274) · [#10275](https://github.com/edwardkim/rhwp/pull/10275) · [#10276](https://github.com/edwardkim/rhwp/pull/10276) · [#10280](https://github.com/edwardkim/rhwp/pull/10280) · [#10281](https://github.com/edwardkim/rhwp/pull/10281) · [#10282](https://github.com/edwardkim/rhwp/pull/10282) · [#10283](https://github.com/edwardkim/rhwp/pull/10283) · [#10290](https://github.com/edwardkim/rhwp/pull/10290) · [#10291](https://github.com/edwardkim/rhwp/pull/10291) · [#10294](https://github.com/edwardkim/rhwp/pull/10294) · [#10295](https://github.com/edwardkim/rhwp/pull/10295) · [#10296](https://github.com/edwardkim/rhwp/pull/10296) · [#10321](https://github.com/edwardkim/rhwp/pull/10321) · [#10322](https://github.com/edwardkim/rhwp/pull/10322) · [#10324](https://github.com/edwardkim/rhwp/pull/10324)

#10281과 #10294의 체리픽 충돌을 해결했습니다. #10296의 용역설계서에서 원본 기호 폭과 글꼴 슬롯을,
#10324의 공개 원본에서 표 사이의 저장 전진을 보정했습니다.
[원 PR별 검토](../assets/integration_20261214_unassigned/README.md) · [동일 조건 원 head 재출력](../assets/integration_20261214_unassigned/author-paired-audit.json).

## 검증

| 외부 검증 | 결과 | 로그 |
| --- | --- | --- |
| Print receipt index | success | [실행](https://github.com/edwardkim/rhwp/actions/runs/49292635377) |
| Adapter inter-diff | success | [실행](https://github.com/edwardkim/rhwp/actions/runs/49292635402) |
| Proptest roundtrip | success | [실행](https://github.com/edwardkim/rhwp/actions/runs/49292635471) |
| CodeQL | success | [실행](https://github.com/edwardkim/rhwp/actions/runs/49292635485) |
| CI | success | [실행](https://github.com/edwardkim/rhwp/actions/runs/49292635430) |
| Render Diff | success | [실행](https://github.com/edwardkim/rhwp/actions/runs/49292635431) |

검토 문서 420쪽은 Native·fresh WASM 각 210쪽입니다. 각 경로의 최저는 98.34%와 98.31%이고,
고정 devel 대비 하락은 0쪽입니다. 원 PR head와 동일한 조건으로 다시 출력한 268쪽은 원 head와 픽셀이 모두 일치했습니다.

보호 문서 5,264쪽 중 농업직업교육 보고서 WASM 211쪽에는 고정 devel과 출력 PNG가 일치한
이 Mac의 99.84% 리뷰 하한을 적용했습니다. [보호 대조 기록](../assets/integration_20261214_unassigned/protection/README.md).

최소 글꼴 회귀 15,156건, Native Skia 전용 회귀 219건과 보안 표본 검사 6건을 통과했습니다.
[로컬 검증 기록](../assets/integration_20261214_unassigned/local-validation.json) · [고정 devel 전쪽 대조](../assets/integration_20261214_unassigned/devel-comparison.json).

## 병합 후 기록

- nextest 소요 시간 자료는 [게시 실행](https://github.com/edwardkim/rhwp/actions/runs/49299579773)에서 `unchanged`를 확인했습니다. 메타데이터 커밋은 `bdaa6567399c85c1fcd7a1f8decbfaa2b20fdaa8`입니다. 최초 실행의 게시 직후 ref 확인은 실패했습니다. 원격 메타데이터에서 bdaa6567399c85c1fcd7a1f8decbfaa2b20fdaa8를 확인했고 같은 병합 SHA로 게시 검사를 다시 실행했습니다.
- 종료 대상은 위 원 PR 16건과 [#10206](https://github.com/edwardkim/rhwp/issues/10206) · [#10242](https://github.com/edwardkim/rhwp/issues/10242) · [#10266](https://github.com/edwardkim/rhwp/issues/10266) · [#10288](https://github.com/edwardkim/rhwp/issues/10288) · [#10289](https://github.com/edwardkim/rhwp/issues/10289) · [#10292](https://github.com/edwardkim/rhwp/issues/10292) · [#9748](https://github.com/edwardkim/rhwp/issues/9748)입니다. 후속 기록 병합 및 devel 동기화 뒤 검증 증적을 게시하고 종료 상태를 확인합니다.
- [#9911](https://github.com/edwardkim/rhwp/issues/9911)과 [#10177](https://github.com/edwardkim/rhwp/issues/10177)의 상위 작업은 계속 추적합니다.
