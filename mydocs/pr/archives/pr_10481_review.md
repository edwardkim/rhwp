# PR #10481 검토 — 같은 저장 줄의 인라인 표 배치 복원

## 최종 판정

**승인**

- [#6565](https://github.com/edwardkim/rhwp/issues/6565)의 첫 세 인라인 표가 같은 저장 줄에 속하는데 표별 높이가 따로 더해져 마지막 표가 다음 쪽으로 이월되는 문제를 합성 입력으로 재현했다. 실제 제보 원본은 미확보 상태이며 공개 재현 입력으로 결과를 확인했다.
- 기준 `aeab5b859e14029ab97ca4831d0ea242f253c485`, 최종 code head `f95d1e7e2808351cb114881139872c32e8ed9190`. 같은 저장 줄을 수용할 때 전체 폭과 줄 높이·점유 끝을 확인한다. 저장 줄을 제거한 대조 입력의 Native PNG는 기준 및 후보가 동일하다.
- 재저장 HWPX와 독립 데스크톱 한컴 2020 Hancom PDF Print 1쪽을 대조했다. Native/fresh WASM 양쪽에서 기준 2쪽을 1쪽으로 복원했다. 비교 가능 1쪽 10.98% → 100.00%. HWP 보조 대조도 동일하다. 네 표의 Print 경계 좌표 ±2px 고정 회귀와 독립 쪽수 원장 등록을 포함했다. 새 입력의 layout-anomaly는 기준·후보 모두 0건이다.
- 최소 글꼴 환경 전체 nextest 15,446 PASS, 0 FAIL, 46 skip. Native Skia 라이브러리 및 CI 모듈 21개 4,257 PASS, 0 FAIL, 12 ignored. Native/WASM Clippy, fmt, workspace build/Clippy, suite manifest 및 문서 링크 검사 통과.
- 보호문서 24종 Native/fresh WASM 총 5,264쪽의 공식 두 자리 표시값 및 정본 TSV의 SHA-256 동일. 기여자 공통 보호 8/8 통과. 편람 HWPX Native 383쪽 포함.
- [전쪽 TSV 및 원본·review·overlay](../assets/issue6565/README.md) · [검증 기록](../assets/issue6565/validation.json) · [보호문서 비교](../assets/issue6565/protected/comparison.json) · [결과 보고](../../report/task_m100_6565_report.md).

## GitHub CI

[CI](https://github.com/edwardkim/rhwp/actions/runs/50128735013), [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50128734861), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50134245319) 모두 성공. 최종 code head의 MERGEABLE / CLEAN 상태 확인.

CI 실행 정의를 수정하지 않았으므로 검토 기록 및 오늘할일을 같은 PR의 문서 trailing commit에 반영한다. 최종 head 검사를 확인한 뒤 병합하고 #6565를 종료한다.
