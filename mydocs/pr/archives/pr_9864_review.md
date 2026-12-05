# PR #9864 리뷰 — HWPX 구역 기본 탭 간격 저장

## 최종 판정

**승인.** HWPX에 기본 탭 간격을 저장할 때 두 XML 속성이 같은 간격을 나타내고, 재열기·재저장 후에도 유지됨을 확인했다. 병합 전에는 기록 커밋을 포함한 최종 head의 검사와 병합 가능 상태를 재확인한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR·작성자·base | [#9864](https://github.com/edwardkim/rhwp/pull/9864) · ArcSolver님(첫 기여) · `devel` |
| 원 head·검토 후보 | `9a56f347d3271656ed053c03d0c320df81f153fa` |
| 관련 이슈 | [#9862](https://github.com/edwardkim/rhwp/issues/9862), 병합 후 종료 확인 대상 |
| 지정 리뷰어·상태 | `jangster77` · Open · 코드 head의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47328286550/job/145049229795)와 Lint 성공 |

## 변경과 검토 범위

첫 구역과 뒤 구역의 HWPX `secPr` 저장에서 `tabStopVal`을 `tabStop / 2`로 쓴다. 홀수는 정수 나눗셈으로 처리한다. 구역 값이 0이면 템플릿 쌍 `8000/4000`을 유지한다. HWP5 저장 경로는 변경 범위 밖이다. 기록 커밋에는 이 리뷰와 오늘할일을 담았다.

## 검증 입력과 결과

| 제품 경로와 입력 | 확인 결과 |
| --- | --- |
| 기존 HWP5 80pt [회귀표본](../../../tests/fixtures/section_default_tab_spacing/tab-spacing-16000.hwp)을 CLI에서 HWPX로 저장 | 기준은 `tabStop=16000`, `tabStopVal=4000`. 후보는 `16000/8000`과 `tabStopUnit=HWPUNIT`. |
| 후보 저장본을 다시 열어 CLI로 재저장 | `16000/8000` 유지. 두 번의 `rhwp export-hwpx --verify`에서 IR 차이 없음. |
| [두 구역의 HWPX 표본](../../../samples/semanticist21-20261124-rework/b5-text.hwpx)에 `rhwp edit set-section-def` 적용 후 저장·재저장 | 첫 구역 `12000/6000`, 뒤 구역의 홀수 간격 `10001/5000` 유지. |
| macOS 집중 회귀 | `issue_9862_hwpx_section_tab_stop_val` 3건과 기존 `section_default_tab_spacing` 2건 통과. |

검증은 원 코드 SHA에서 수행했다. 원 코드 전체 회귀와 Lint는 같은 head의 GitHub Actions 결과를 확인했다.

## 시각 증적과 남은 차이

rhwp는 기존 `tabStop`을 읽어 탭 위치를 계산한다. 변경은 같은 간격을 나타내는 보조 저장 속성에 한정되므로 Visual Sweep·보호 문서 검사는 비해당이다. 데스크톱 한컴의 실제 열기 동작은 별도로 검증하지 않았다.

## Merge 후 contributor PR comment 계획

첫 기여에 감사를 전하고 병합 SHA, 최종 CI, CLI 저장·재저장 대조 결과와 집중 회귀를 연결한다. [관련 이슈](https://github.com/edwardkim/rhwp/issues/9862)의 종료 상태를 확인해 검증 결과를 남긴다.
